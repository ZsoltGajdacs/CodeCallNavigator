//! Literal reqwest calls with HIR-bound request methods and exact flow spans.
use super::{
    FunctionName, Symbol, application, arguments, function, http_method, line_of, literal, span,
};
use codecallnavigator_core::{boundary::BoundaryUse, model::SourceSite};
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};

pub(super) fn request(
    sem: &Semantics<'_, RootDatabase>,
    symbol: &Symbol,
    node: &SyntaxNode,
) -> Option<BoundaryUse> {
    let (method, path) = request_target(sem, node)?;
    let range = sem.original_range_opt(node)?;
    if range.file_id.file_id(sem.db) != symbol.file {
        return None;
    }
    let call_span = span(range.range);
    if call_span.start < symbol.span.start || call_span.end > symbol.span.end {
        return None;
    }
    Some(BoundaryUse {
        symbol: symbol.node.id.clone(),
        build: symbol.node.build.clone(),
        application: application(symbol),
        kind: "http".into(),
        path,
        method: Some(method.into()),
        site: SourceSite {
            file: symbol.node.file.clone(),
            line: line_of(sem.db, symbol.file, call_span.start),
            column: None,
            span: Some(call_span),
        },
        rule: "rust.reqwest.literal".into(),
        flow: true,
    })
}

fn request_target(
    sem: &Semantics<'_, RootDatabase>,
    node: &SyntaxNode,
) -> Option<(&'static str, String)> {
    if let Some(call) = ast::CallExpr::cast(node.clone()) {
        let function = function(sem, &call.expr()?)?;
        if function.name(sem.db).as_str() != "get" {
            return None;
        }
        let name = FunctionName::new(sem.db, function);
        return match (
            name.module.as_str(),
            name.receiver.as_deref(),
            name.name.as_str(),
        ) {
            ("reqwest" | "reqwest::blocking", None, "get") => {
                Some(("GET", literal(arguments(&call).next()?)?))
            }
            _ => None,
        };
    }
    builder_target(sem, ast::MethodCallExpr::cast(node.clone())?)
}

fn builder_target(
    sem: &Semantics<'_, RootDatabase>,
    send: ast::MethodCallExpr,
) -> Option<(&'static str, String)> {
    let function = sem.resolve_method_call(&send)?;
    if function.name(sem.db).as_str() != "send" {
        return None;
    }
    let bound = FunctionName::new(sem.db, function);
    if !bound.from_reqwest("RequestBuilder") {
        return None;
    }
    let ast::Expr::MethodCallExpr(builder) = send.receiver()? else {
        return None;
    };
    let bound = FunctionName::new(sem.db, sem.resolve_method_call(&builder)?);
    if !bound.from_reqwest("Client") {
        return None;
    }
    Some((
        http_method(&bound.name)?,
        literal(arguments(&builder).next()?)?,
    ))
}

impl FunctionName {
    fn from_reqwest(&self, receiver: &str) -> bool {
        self.module.starts_with("reqwest::") && self.receiver.as_deref() == Some(receiver)
    }
}
