//! Source-ordered control flow with HIR-bound call targets.
use super::{PROVENANCE, Symbol, span};
use codecallnavigator_core::{
    flow::{
        CallSite, CallTarget, ExecutionTiming, Expression, InvocationDispatch, InvocationFacts,
        Statement, StatementKind, SwitchCase,
    },
    model::Edge,
};
use ra_ap_hir::{
    AsAssocItem, AssocItemContainer, CallableKind, Function, ModuleDef, PathResolution, Semantics,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasLoopBody},
};
use std::{
    collections::{BTreeMap, HashMap},
    convert::Infallible,
    ops::ControlFlow,
};

pub(super) struct Bindings {
    identities: HashMap<Function, usize>,
    implementations: HashMap<Function, Vec<usize>>,
}

impl Bindings {
    pub(super) fn new(db: &RootDatabase, symbols: &[Symbol]) -> Self {
        let identities = symbols
            .iter()
            .enumerate()
            .map(|(index, symbol)| (symbol.function, index))
            .collect();
        let mut implementations = HashMap::<_, Vec<_>>::new();
        for (index, symbol) in symbols.iter().enumerate() {
            if let Some(trait_method) = implemented_method(db, symbol.function) {
                implementations.entry(trait_method).or_default().push(index);
            }
        }
        Self {
            identities,
            implementations,
        }
    }
}

fn implemented_method(db: &RootDatabase, function: Function) -> Option<Function> {
    let AssocItemContainer::Impl(implementation) = function.as_assoc_item(db)?.container(db) else {
        return None;
    };
    let trait_ = implementation.trait_(db)?;
    let name = function.name(db);
    trait_
        .items(db)
        .into_iter()
        .filter_map(super::as_function)
        .find(|item| item.name(db) == name)
}

pub(super) struct Body<'a, 'db> {
    sem: &'a Semantics<'db, RootDatabase>,
    symbol: &'a Symbol,
    symbols: &'a [Symbol],
    bindings: &'a Bindings,
    deferred: bool,
    links: BTreeMap<(usize, &'static str, &'static str), u32>,
    pub(super) diagnostics: Vec<String>,
}

impl<'a, 'db> Body<'a, 'db> {
    pub(super) fn new(
        sem: &'a Semantics<'db, RootDatabase>,
        symbol: &'a Symbol,
        symbols: &'a [Symbol],
        bindings: &'a Bindings,
    ) -> Self {
        Self {
            sem,
            symbol,
            symbols,
            bindings,
            deferred: false,
            links: BTreeMap::new(),
            diagnostics: Vec::new(),
        }
    }

    pub(super) fn edges(&self, from: usize) -> impl Iterator<Item = Edge> + '_ {
        self.links
            .iter()
            .map(move |(&(to, kind, certainty), &count)| Edge {
                from: from as u32,
                to: to as u32,
                kind: kind.into(),
                certainty: certainty.into(),
                count,
                provenance: PROVENANCE.into(),
                evidence: vec![],
            })
    }

    pub(super) fn block(&mut self, block: ast::BlockExpr) -> Vec<Statement> {
        let mut statements = Vec::new();
        for statement in block.statements() {
            if !self.active(statement.syntax()) {
                continue;
            }
            match statement {
                ast::Stmt::ExprStmt(item) => {
                    statements.extend(item.expr().map(|expr| self.statement(expr)))
                }
                ast::Stmt::LetStmt(item) => {
                    let span = self.source_span(item.syntax());
                    let kind = if let Some(initializer) = item.initializer() {
                        StatementKind::Evaluate {
                            value: self.expression_value(
                                initializer.syntax(),
                                item.syntax().text().to_string(),
                                span,
                            ),
                        }
                    } else {
                        StatementKind::Action {
                            text: item.syntax().text().to_string(),
                            calls: vec![],
                        }
                    };
                    statements.push(Statement { span, kind });
                }
                ast::Stmt::Item(_) => {}
            }
        }
        statements.extend(block.tail_expr().map(|expr| self.statement(expr)));
        statements
    }

    fn statement(&mut self, expression: ast::Expr) -> Statement {
        let location = self.source_span(expression.syntax());
        let kind = match expression {
            ast::Expr::BlockExpr(block) => {
                let deferred = block.async_token().is_some();
                let body = if deferred {
                    self.with_deferred(|body| body.block(block))
                } else {
                    self.block(block)
                };
                if deferred {
                    StatementKind::Region {
                        label: "async".into(),
                        deferred,
                        body,
                    }
                } else {
                    StatementKind::Block { label: None, body }
                }
            }
            ast::Expr::IfExpr(item) => self.conditional(item),
            ast::Expr::WhileExpr(item) => self.loop_statement(&item, item.condition(), true),
            ast::Expr::ForExpr(item) => self.loop_statement(&item, item.iterable(), true),
            ast::Expr::LoopExpr(item) => self.loop_statement(&item, None, false),
            ast::Expr::MatchExpr(item) => self.match_statement(item),
            ast::Expr::ReturnExpr(item) => StatementKind::Return {
                value: item.expr().map(|expr| self.value(Some(expr))),
            },
            ast::Expr::BreakExpr(item) => {
                let label = item
                    .lifetime()
                    .map(|label| label.syntax().text().to_string());
                let exit = StatementKind::Break { label };
                if let Some(value) = item.expr() {
                    let value = self.statement(value);
                    StatementKind::Block {
                        label: None,
                        body: vec![
                            value,
                            Statement {
                                span: location,
                                kind: exit,
                            },
                        ],
                    }
                } else {
                    exit
                }
            }
            ast::Expr::ContinueExpr(item) => StatementKind::Continue {
                label: item
                    .lifetime()
                    .map(|label| label.syntax().text().to_string()),
            },
            other => StatementKind::Evaluate {
                value: self.value(Some(other)),
            },
        };
        Statement {
            span: location,
            kind,
        }
    }

    fn conditional(&mut self, item: ast::IfExpr) -> StatementKind {
        let condition = self.value(item.condition());
        let then_branch = item
            .then_branch()
            .map(|branch| self.block(branch))
            .unwrap_or_default();
        let else_branch = match item.else_branch() {
            Some(ast::ElseBranch::Block(branch)) => self.block(branch),
            Some(ast::ElseBranch::IfExpr(branch)) => vec![self.statement(branch.into())],
            None => Vec::new(),
        };
        StatementKind::If {
            condition,
            then_branch,
            else_branch,
        }
    }

    fn loop_statement(
        &mut self,
        item: &impl HasLoopBody,
        condition: Option<ast::Expr>,
        test_first: bool,
    ) -> StatementKind {
        StatementKind::Loop {
            label: item.label().map(|label| label.syntax().text().to_string()),
            condition: condition.map(|expr| self.value(Some(expr))),
            body: item
                .loop_body()
                .map(|block| self.block(block))
                .unwrap_or_default(),
            update: vec![],
            test_first,
        }
    }

    fn match_statement(&mut self, item: ast::MatchExpr) -> StatementKind {
        let subject = self.value(item.expr());
        let cases = item
            .match_arm_list()
            .into_iter()
            .flat_map(|list| list.arms())
            .map(|arm| self.match_arm(arm))
            .collect();
        StatementKind::Switch {
            label: None,
            subject,
            cases,
        }
    }

    fn match_arm(&mut self, arm: ast::MatchArm) -> SwitchCase {
        let pattern = arm
            .pat()
            .map(|pat| pat.syntax().text().to_string())
            .unwrap_or_default();
        let test = arm
            .guard()
            .and_then(|guard| guard.condition())
            .map(|expr| self.value(Some(expr)));
        SwitchCase {
            is_default: pattern == "_" && test.is_none(),
            labels: vec![pattern],
            test,
            span: self.source_span(arm.syntax()),
            body: arm
                .expr()
                .map(|expr| vec![self.statement(expr)])
                .unwrap_or_default(),
            ..SwitchCase::default()
        }
    }

    fn value(&mut self, expression: Option<ast::Expr>) -> Expression {
        let Some(expression) = expression else {
            return Expression::Value {
                text: String::new(),
                span: Default::default(),
                calls: vec![],
                regions: vec![],
            };
        };
        let syntax = expression.syntax();
        self.expression_value(syntax, syntax.text().to_string(), self.source_span(syntax))
    }

    fn expression_value(
        &mut self,
        syntax: &SyntaxNode,
        text: String,
        span: codecallnavigator_core::flow::SourceSpan,
    ) -> Expression {
        let (calls, regions) = self.collect_expression(syntax);
        Expression::Value {
            text,
            span,
            calls,
            regions,
        }
    }

    fn closure(&mut self, closure: ast::ClosureExpr) -> Option<Statement> {
        let span = self.source_span(closure.syntax());
        let expression = closure.body()?;
        let body = self.with_deferred(|extractor| extractor.statement(expression));
        Some(Statement {
            span,
            kind: StatementKind::Region {
                label: if closure.async_token().is_some() {
                    "async closure".into()
                } else {
                    "closure".into()
                },
                deferred: true,
                body: vec![body],
            },
        })
    }

    fn with_deferred<T>(&mut self, run: impl FnOnce(&mut Self) -> T) -> T {
        let previous = std::mem::replace(&mut self.deferred, true);
        let result = run(self);
        self.deferred = previous;
        result
    }

    fn active(&self, node: &SyntaxNode) -> bool {
        let Some(item) = ast::AnyHasAttrs::cast(node.clone()) else {
            return true;
        };
        let db = self.sem.db;
        let krate = self.symbol.function.module(db).krate(db);
        ra_ap_hir_expand::attrs::collect_item_tree_attrs::<Infallible>(
            &item,
            || krate.cfg(db),
            |_, _| ControlFlow::Continue(()),
        )
        .is_none()
    }

    fn collect_expression(&mut self, item: &SyntaxNode) -> (Vec<CallSite>, Vec<Statement>) {
        let mut collected = CollectedExpression::default();
        self.visit(item, 0, &mut collected);
        (collected.calls, collected.regions)
    }

    fn visit(&mut self, item: &SyntaxNode, depth: u32, collected: &mut CollectedExpression) {
        let mut traversal = item.preorder();
        while let Some(event) = traversal.next() {
            match event {
                ra_ap_syntax::WalkEvent::Enter(node) if self.skip_children(&node, collected) => {
                    traversal.skip_subtree();
                }
                ra_ap_syntax::WalkEvent::Leave(node) if self.active(&node) => {
                    self.record_expression(node, depth, collected);
                }
                _ => {}
            }
        }
    }

    fn skip_children(&mut self, node: &SyntaxNode, collected: &mut CollectedExpression) -> bool {
        if ast::Item::can_cast(node.kind()) || !self.active(node) {
            return true;
        }
        let Some(closure) = ast::ClosureExpr::cast(node.clone()) else {
            return false;
        };
        collected.regions.extend(self.closure(closure));
        true
    }

    fn record_expression(
        &mut self,
        node: SyntaxNode,
        depth: u32,
        collected: &mut CollectedExpression,
    ) {
        if let Some(call) = self.call(&node) {
            collected.calls.push(call);
        } else if let Some(path) = ast::PathExpr::cast(node.clone()) {
            self.reference(path);
        } else if let Some(call) = ast::MacroCall::cast(node) {
            self.macro_calls(&call, depth, collected);
        }
    }

    fn macro_calls(
        &mut self,
        call: &ast::MacroCall,
        depth: u32,
        collected: &mut CollectedExpression,
    ) {
        const MAX_EXPANSION_DEPTH: u32 = 16;
        if depth == MAX_EXPANSION_DEPTH {
            self.diagnostics
                .push("Rust flow exceeded the macro expansion depth limit".into());
        } else if let Some(expanded) = self.sem.expand_macro_call(call) {
            self.visit(&expanded.value, depth + 1, collected);
        }
    }

    fn reference(&mut self, path: ast::PathExpr) {
        let is_callee = path
            .syntax()
            .parent()
            .and_then(ast::CallExpr::cast)
            .and_then(|call| call.expr())
            .is_some_and(|expr| expr.syntax() == path.syntax());
        if is_callee {
            return;
        }
        let Some(PathResolution::Def(ModuleDef::Function(function))) =
            path.path().and_then(|path| self.sem.resolve_path(&path))
        else {
            return;
        };
        if let Some(&index) = self.bindings.identities.get(&function) {
            *self
                .links
                .entry((index, "reference", "reference"))
                .or_default() += 1;
        }
    }

    fn call(&mut self, node: &SyntaxNode) -> Option<CallSite> {
        let function = self.resolve_call(node)?;
        let target = function.and_then(|function| self.bindings.identities.get(&function).copied());
        let dispatch = self.dispatch(function);
        let timing = self.timing(node, function);
        let mut targets: Vec<_> = target
            .map(|index| {
                let certainty = if dispatch == InvocationDispatch::Virtual {
                    "dispatch"
                } else {
                    "direct"
                };
                self.record_call(index, certainty, timing)
            })
            .into_iter()
            .collect();
        if dispatch == InvocationDispatch::Virtual
            && let Some(candidates) =
                function.and_then(|function| self.bindings.implementations.get(&function))
        {
            targets.extend(
                candidates
                    .iter()
                    .map(|&index| self.record_call(index, "possible", timing)),
            );
        }
        Some(CallSite {
            invocation: InvocationFacts {
                timing,
                dispatch,
                isolated_ordered: false,
            },
            span: self.source_span(node),
            label: node.text().to_string(),
            targets,
            diagnostic: self.call_diagnostic(function, target, dispatch),
        })
    }

    fn resolve_call(&self, node: &SyntaxNode) -> Option<Option<Function>> {
        if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
            return Some(self.sem.resolve_method_call(&method));
        }
        let call = ast::CallExpr::cast(node.clone())?;
        Some(
            call.expr()
                .and_then(|callee| self.sem.resolve_expr_as_callable(&callee))
                .and_then(|callable| match callable.kind() {
                    CallableKind::Function(function) => Some(function),
                    _ => None,
                }),
        )
    }

    fn dispatch(&self, function: Option<Function>) -> InvocationDispatch {
        let Some(function) = function else {
            return InvocationDispatch::Unknown;
        };
        let db = self.sem.db;
        match function.as_assoc_item(db).map(|item| item.container(db)) {
            Some(AssocItemContainer::Trait(_)) => InvocationDispatch::Virtual,
            _ => InvocationDispatch::Direct,
        }
    }

    fn record_call(
        &mut self,
        index: usize,
        certainty: &'static str,
        timing: ExecutionTiming,
    ) -> CallTarget {
        let (kind, certainty) = if self.deferred || timing == ExecutionTiming::Deferred {
            ("callback", "reference")
        } else {
            ("call", certainty)
        };
        *self.links.entry((index, kind, certainty)).or_default() += 1;
        CallTarget {
            symbol: self.symbols[index].node.id.clone(),
            certainty: certainty.into(),
            provenance: PROVENANCE.into(),
            ..CallTarget::default()
        }
    }

    fn timing(&self, node: &SyntaxNode, function: Option<Function>) -> ExecutionTiming {
        let Some(function) = function else {
            return ExecutionTiming::Unknown;
        };
        if !function.is_async(self.sem.db) {
            return ExecutionTiming::Synchronous;
        }
        if node
            .parent()
            .is_some_and(|parent| ast::AwaitExpr::can_cast(parent.kind()))
        {
            ExecutionTiming::Unknown
        } else {
            ExecutionTiming::Deferred
        }
    }

    fn call_diagnostic(
        &self,
        function: Option<Function>,
        target: Option<usize>,
        dispatch: InvocationDispatch,
    ) -> Option<String> {
        match function {
            None => Some("Rust call target could not be resolved to a function".into()),
            Some(function) if function.extern_block(self.sem.db).is_some() => {
                Some("Native FFI target has no Rust body".into())
            }
            Some(_) if target.is_none() => {
                Some("Resolved call target is outside the selected Cargo analysis".into())
            }
            Some(_) if dispatch == InvocationDispatch::Virtual => {
                Some("Trait call binds to a declaration; runtime implementation can vary".into())
            }
            _ => None,
        }
    }

    fn source_span(&self, node: &SyntaxNode) -> codecallnavigator_core::flow::SourceSpan {
        let range = self.sem.original_range(node);
        if range.file_id.file_id(self.sem.db) == self.symbol.file {
            let location = span(range.range);
            if location.start >= self.symbol.span.start && location.end <= self.symbol.span.end {
                return location;
            }
        }
        self.symbol.span
    }
}

#[derive(Default)]
struct CollectedExpression {
    calls: Vec<CallSite>,
    regions: Vec<Statement>,
}
