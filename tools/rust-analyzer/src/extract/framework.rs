//! Framework registrations and requests attributed by HIR bindings.
mod actix;
mod axum;
mod http_client;

use self::actix::{actix_factory, actix_handlers, attribute_routes, factory_body, scope_path};
use super::{Symbol, line_of, module_path, span};
pub(super) use actix::attribute_handlers;
use codecallnavigator_core::{
    boundary::{BoundaryInventory, RouteFact},
    model::SourceSite,
};
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItemContainer, CallableKind, Function, ModuleDef, PathResolution,
    Semantics, Struct,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use std::collections::HashMap;

const AXUM: &str = "axum";
const ACTIX: &str = "actix_web";
const BUILD_LIMIT: u32 = 1024;

pub(super) fn inventory(
    sem: &Semantics<'_, RootDatabase>,
    symbols: &[Symbol],
) -> BoundaryInventory {
    let identities = symbols.iter().map(|item| (item.function, item)).collect();
    let factories = symbols
        .iter()
        .filter_map(|item| Some((actix_factory(sem, item.function)?, item)))
        .collect();
    let bindings = Bindings {
        sem,
        identities,
        factories,
    };
    let mut inventory = BoundaryInventory {
        version: 1,
        ..BoundaryInventory::default()
    };
    let mut starts = HashMap::<String, usize>::new();
    for symbol in symbols.iter().filter(|symbol| !symbol.node.is_test) {
        let count = bindings.collect(symbol, &mut inventory);
        if count != 0 {
            *starts.entry(application(symbol)).or_default() += count;
        }
    }
    for route in inventory.routes.iter_mut().filter(|route| {
        starts
            .get(&route.application)
            .is_some_and(|count| *count > 1)
    }) {
        route
            .restrictions
            .push("rust.multiple-server-starts-in-target".into());
    }
    inventory
}

fn belongs_to(symbol: &Symbol, node: &SyntaxNode) -> bool {
    node.ancestors().find_map(ast::Fn::cast).as_ref() == Some(&symbol.source)
}

struct Bindings<'a, 'db> {
    sem: &'a Semantics<'db, RootDatabase>,
    identities: HashMap<Function, &'a Symbol>,
    factories: HashMap<Struct, &'a Symbol>,
}

impl<'a> Bindings<'a, '_> {
    fn collect(&self, symbol: &'a Symbol, inventory: &mut BoundaryInventory) -> usize {
        let Some(body) = symbol.source.body() else {
            return 0;
        };
        let mut starts = 0;
        for node in body
            .syntax()
            .descendants()
            .filter(|node| {
                ast::CallExpr::can_cast(node.kind()) || ast::MethodCallExpr::can_cast(node.kind())
            })
            .filter(|node| belongs_to(symbol, node))
        {
            let started = ast::CallExpr::cast(node.clone())
                .is_some_and(|call| self.start_server(symbol, &call, &mut inventory.routes));
            starts += usize::from(started);
            inventory
                .uses
                .extend(http_client::request(self.sem, symbol, &node));
        }
        starts
    }

    fn start_server(
        &self,
        origin: &'a Symbol,
        call: &ast::CallExpr,
        routes: &mut Vec<RouteFact>,
    ) -> bool {
        let Some(function) = call.expr().and_then(|expr| function(self.sem, &expr)) else {
            return false;
        };
        if !matches!(function.name(self.sem.db).as_str(), "serve" | "new") {
            return false;
        }
        let name = FunctionName::new(self.sem.db, function);
        let (framework, input) = match (
            name.module.as_str(),
            name.receiver.as_deref(),
            name.name.as_str(),
        ) {
            ("axum::serve", None, "serve") => (AXUM, arguments(call).nth(1)),
            ("actix_web::server", Some("HttpServer"), "new") => {
                (ACTIX, arguments(call).next().and_then(factory_body))
            }
            _ => return false,
        };
        let mut app = Application {
            bindings: self,
            framework,
            label: application(origin),
            origin,
            routes,
            remaining: BUILD_LIMIT,
        };
        app.builder(origin.at(call.syntax()), input, Some(""));
        true
    }
}

struct FunctionName {
    module: String,
    receiver: Option<String>,
    name: String,
}

impl FunctionName {
    fn new(db: &RootDatabase, function: Function) -> Self {
        let module = function.module(db);
        let edition = module.krate(db).edition(db);
        let receiver = match function.as_assoc_item(db).map(|item| item.container(db)) {
            Some(AssocItemContainer::Impl(implementation)) => implementation
                .self_ty(db)
                .as_adt()
                .map(|adt| adt.name(db).display(db, edition).to_string()),
            _ => None,
        };
        Self {
            module: module_path(db, module),
            receiver,
            name: function.name(db).display(db, edition).to_string(),
        }
    }
}

struct Application<'a, 'db, 'routes> {
    bindings: &'a Bindings<'a, 'db>,
    framework: &'static str,
    label: String,
    origin: &'a Symbol,
    routes: &'routes mut Vec<RouteFact>,
    remaining: u32,
}

#[derive(Clone, Copy)]
struct Registration<'source, 'syntax> {
    symbol: &'source Symbol,
    node: &'syntax SyntaxNode,
}

impl Symbol {
    fn at<'source, 'syntax>(
        &'source self,
        node: &'syntax SyntaxNode,
    ) -> Registration<'source, 'syntax> {
        Registration { symbol: self, node }
    }
}

impl<'a> Application<'a, '_, '_> {
    fn builder(
        &mut self,
        location: Registration<'a, '_>,
        expression: Option<ast::Expr>,
        prefix: Option<&str>,
    ) {
        if self.remaining == 0 {
            self.blocker(location, "rust.route-tree-budget-exhausted");
            return;
        }
        self.remaining -= 1;
        let Some(expression) = expression else {
            self.blocker(location, "rust.unresolved-router");
            return;
        };
        let source = location.symbol;
        match expression {
            ast::Expr::MethodCallExpr(call) => self.builder_method(source, call, prefix),
            ast::Expr::CallExpr(call) => self.builder_call(source, call, prefix),
            ast::Expr::PathExpr(path) => self.builder_path(source, path, prefix),
            ast::Expr::BlockExpr(block) => {
                self.builder(source.at(block.syntax()), builder_result(&block), prefix)
            }
            ast::Expr::ParenExpr(expr) => {
                self.builder(source.at(expr.syntax()), expr.expr(), prefix)
            }
            other => self.blocker(source.at(other.syntax()), "rust.unresolved-router"),
        }
    }

    fn builder_method(
        &mut self,
        source: &'a Symbol,
        call: ast::MethodCallExpr,
        prefix: Option<&str>,
    ) {
        let sem = self.bindings.sem;
        let location = source.at(call.syntax());
        let Some(bound) = sem.resolve_method_call(&call) else {
            self.blocker(location, "rust.unresolved-router-method");
            return;
        };
        let name = FunctionName::new(sem.db, bound);
        let scope = (name.module == "actix_web::scope"
            && name.receiver.as_deref() == Some("Scope"))
        .then(|| scoped_path(prefix, scope_path(sem, call.receiver()), true));
        let owner = scope.as_ref().map_or(prefix, |path| path.as_deref());
        let mut args = arguments(&call);
        match (
            name.module.as_str(),
            name.receiver.as_deref(),
            name.name.as_str(),
        ) {
            ("axum::routing", Some("Router"), "route")
            | ("actix_web::app" | "actix_web::scope", Some("App" | "Scope"), "route") => {
                let path = scoped_path(owner, args.next().and_then(literal), false);
                self.handlers(location, path, args.next());
            }
            ("axum::routing", Some("Router"), "nest") => {
                let path = scoped_path(prefix, args.next().and_then(literal), true);
                self.builder(location, args.next(), path.as_deref());
            }
            ("axum::routing", Some("Router"), "merge") => {
                self.builder(location, args.next(), prefix)
            }
            ("actix_web::app" | "actix_web::scope", Some("App" | "Scope"), "service") => {
                self.builder(location, args.next(), owner);
            }
            (
                "axum::routing",
                Some("Router"),
                "with_state" | "into_make_service" | "into_make_service_with_connect_info",
            )
            | ("actix_web::app" | "actix_web::scope", Some("App" | "Scope"), "app_data") => {}
            _ => self.blocker(location, "rust.unsupported-router-method"),
        }
        self.builder(location, call.receiver(), prefix);
    }

    fn handlers(
        &mut self,
        location: Registration<'_, '_>,
        path: Option<String>,
        handler: Option<ast::Expr>,
    ) {
        let mut extractions = match self.framework {
            AXUM => axum::handlers(self.bindings.sem, handler),
            ACTIX => actix_handlers(self.bindings.sem, handler),
            _ => Vec::new(),
        };
        if extractions.is_empty() {
            extractions.push(Handler::unsupported());
        }
        for item in extractions {
            self.route(location, path.clone(), item);
        }
    }

    fn register_factory(
        &mut self,
        location: Registration<'_, '_>,
        prefix: Option<&str>,
        factory: Struct,
    ) {
        let Some(item) = self.bindings.factories.get(&factory) else {
            self.blocker(location, "rust.unresolved-actix-service");
            return;
        };
        let routes = attribute_routes(self.bindings.sem, &item.source);
        if routes.is_empty() {
            self.blocker(location, "rust.unsupported-actix-service");
        }
        for (path, handler) in routes {
            self.route(location, scoped_path(prefix, path, false), handler);
        }
    }

    fn builder_call(&mut self, source: &'a Symbol, call: ast::CallExpr, prefix: Option<&str>) {
        let sem = self.bindings.sem;
        let Some(bound) = call.expr().and_then(|expr| function(sem, &expr)) else {
            self.blocker(source.at(call.syntax()), "rust.unresolved-router-call");
            return;
        };
        let name = FunctionName::new(sem.db, bound);
        if matches!(
            (
                name.module.as_str(),
                name.receiver.as_deref(),
                name.name.as_str()
            ),
            ("axum::routing", Some("Router"), "new" | "default")
                | ("actix_web::app", Some("App"), "new")
                | ("actix_web::web", None, "scope")
        ) {
            return;
        }
        if let Some(helper) = self.bindings.identities.get(&bound).copied()
            && arguments(&call).next().is_none()
        {
            let tail = helper.source.body().and_then(|body| builder_result(&body));
            self.builder(helper.at(helper.source.syntax()), tail, prefix);
        } else {
            self.blocker(source.at(call.syntax()), "rust.unsupported-router-call");
        }
    }

    fn builder_path(&mut self, source: &'a Symbol, expr: ast::PathExpr, prefix: Option<&str>) {
        let sem = self.bindings.sem;
        let location = source.at(expr.syntax());
        let resolution = expr.path().and_then(|path| sem.resolve_path(&path));
        match resolution {
            Some(PathResolution::Local(local))
                if !local.is_mut(sem.db) && !local.is_ref(sem.db) =>
            {
                let init = local
                    .primary_source(sem.db)
                    .into_ident_pat()
                    .and_then(|pat| pat.syntax().parent().and_then(ast::LetStmt::cast))
                    .and_then(|binding| binding.initializer());
                self.builder(location, init, prefix);
            }
            Some(PathResolution::Def(ModuleDef::Adt(Adt::Struct(factory))))
                if self.framework == ACTIX =>
            {
                self.register_factory(location, prefix, factory);
            }
            _ => self.blocker(location, "rust.unresolved-router-binding"),
        }
    }

    fn blocker(&mut self, location: Registration<'_, '_>, restriction: &'static str) {
        let mut handler = Handler::unsupported();
        handler.restriction = Some(restriction);
        self.route(location, None, handler);
    }

    fn route(&mut self, location: Registration<'_, '_>, path: Option<String>, handler: Handler) {
        let symbol = handler
            .target
            .and_then(|handler| self.bindings.identities.get(&handler))
            .map(|item| item.node.id.clone());
        let mut restrictions = handler
            .restriction
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if path.is_none() {
            restrictions.push("rust.unresolved-route-path".into());
        }
        if symbol.is_none() {
            restrictions.push("rust.unresolved-route-handler".into());
        }
        self.routes.push(RouteFact {
            symbol,
            build: self.origin.node.build.clone(),
            application: self.label.clone(),
            framework: self.framework.into(),
            kind: "http".into(),
            path,
            methods: handler.methods,
            site: site(self.bindings.sem, location.symbol, location.node),
            restrictions,
            order: Some(0),
        });
    }
}

fn builder_result(block: &ast::BlockExpr) -> Option<ast::Expr> {
    if block
        .syntax()
        .descendants()
        .any(|node| ast::ReturnExpr::can_cast(node.kind()))
    {
        return None;
    }
    block.tail_expr()
}

fn function(sem: &Semantics<'_, RootDatabase>, expr: &ast::Expr) -> Option<Function> {
    match sem.resolve_expr_as_callable(expr)?.kind() {
        CallableKind::Function(function) => Some(function),
        _ => None,
    }
}

fn arguments(call: &impl HasArgList) -> impl Iterator<Item = ast::Expr> {
    call.arg_list().into_iter().flat_map(|args| args.args())
}

fn application(symbol: &Symbol) -> String {
    let target = symbol.node.container.split("::").next().unwrap_or_default();
    format!("{}::{target}", symbol.node.project)
}

fn literal(expr: ast::Expr) -> Option<String> {
    let ast::Expr::Literal(expr) = expr else {
        return None;
    };
    let ast::LiteralKind::String(value) = expr.kind() else {
        return None;
    };
    value.value().ok().map(|value| value.into_owned())
}

fn site(sem: &Semantics<'_, RootDatabase>, symbol: &Symbol, node: &SyntaxNode) -> SourceSite {
    let range = sem.original_range(node);
    let source = if range.file_id.file_id(sem.db) == symbol.file {
        span(range.range)
    } else {
        symbol.span
    };
    SourceSite {
        line: line_of(sem.db, symbol.file, source.start),
        file: symbol.node.file.clone(),
        column: None,
        span: Some(source),
    }
}

fn scoped_path(prefix: Option<&str>, path: Option<String>, scope: bool) -> Option<String> {
    let prefix = prefix?;
    let path = path?;
    if !path.starts_with('/') || path.contains("//") {
        return None;
    }
    if scope && path.ends_with('/') {
        return None;
    }
    if !prefix.is_empty() && path == "/" {
        return None; // The nested root's trailing-slash semantics differ by framework.
    }
    Some(format!("{prefix}{path}"))
}

fn http_method(method: &str) -> Option<&'static str> {
    Some(match method {
        "get" => "GET",
        "head" => "HEAD",
        "post" => "POST",
        "put" => "PUT",
        "patch" => "PATCH",
        "delete" => "DELETE",
        "options" => "OPTIONS",
        "trace" => "TRACE",
        "connect" => "CONNECT",
        _ => return None,
    })
}

struct Handler {
    target: Option<Function>,
    methods: Vec<String>,
    restriction: Option<&'static str>,
}

impl Handler {
    fn unsupported() -> Self {
        Self {
            target: None,
            methods: Vec::new(),
            restriction: Some("rust.unsupported-route-handler"),
        }
    }
}
