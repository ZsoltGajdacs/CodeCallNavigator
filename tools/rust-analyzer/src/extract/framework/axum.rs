//! Bound Axum method routers.
use super::{FunctionName, Handler, arguments, function, http_method};
use ra_ap_hir::Semantics;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast;

pub(super) fn handlers(
    sem: &Semantics<'_, RootDatabase>,
    mut expression: Option<ast::Expr>,
) -> Vec<Handler> {
    let mut found = Vec::new();
    while let Some(current) = expression {
        let Some(link) = method_link(sem, current) else {
            found.push(Handler::unsupported());
            break;
        };
        found.extend(link.handler(sem));
        expression = link.receiver;
    }
    found
}

struct MethodLink {
    name: String,
    argument: Option<ast::Expr>,
    receiver: Option<ast::Expr>,
}

fn method_link(sem: &Semantics<'_, RootDatabase>, expr: ast::Expr) -> Option<MethodLink> {
    let (function, argument, receiver) = match expr {
        ast::Expr::MethodCallExpr(call) => (
            sem.resolve_method_call(&call)?,
            arguments(&call).next(),
            call.receiver(),
        ),
        ast::Expr::CallExpr(call) => (function(sem, &call.expr()?)?, arguments(&call).next(), None),
        _ => return None,
    };
    let name = FunctionName::new(sem.db, function);
    let accepted = name.module == "axum::routing::method_routing"
        && matches!(name.receiver.as_deref(), None | Some("MethodRouter"));
    accepted.then_some(MethodLink {
        name: name.name,
        argument,
        receiver,
    })
}

impl MethodLink {
    fn handler(&self, sem: &Semantics<'_, RootDatabase>) -> Option<Handler> {
        if matches!(self.name.as_str(), "new" | "with_state") {
            return None;
        }
        let Some(method) = http_method(&self.name) else {
            return Some(Handler::unsupported());
        };
        let methods = match method {
            "GET" => vec!["GET".into(), "HEAD".into()],
            other => vec![other.into()],
        };
        Some(Handler {
            target: self.argument.as_ref().and_then(|arg| function(sem, arg)),
            methods,
            restriction: None,
        })
    }
}
