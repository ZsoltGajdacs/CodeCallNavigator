//! Actix Web route handlers and macro-generated registered services.
use super::{FunctionName, Handler, arguments, function, http_method, literal, module_path};
use ra_ap_hir::{Adt, AsAssocItem, AssocItemContainer, Function, Semantics, Struct, Trait};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, ast};

pub(super) fn factory_body(expr: ast::Expr) -> Option<ast::Expr> {
    match expr {
        ast::Expr::ClosureExpr(factory) => factory.body(),
        _ => None,
    }
}

pub(in crate::extract) fn attribute_handlers(
    sem: &Semantics<'_, RootDatabase>,
    functions: &[Function],
) -> Vec<Function> {
    functions
        .iter()
        .filter_map(|&candidate| {
            actix_factory(sem, candidate)?;
            sem.source(candidate)?.value.body()
        })
        .flat_map(|body| {
            body.statements()
                .filter_map(|stmt| {
                    let ast::Stmt::Item(ast::Item::Fn(function)) = stmt else {
                        return None;
                    };
                    sem.to_def(&function)
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub(super) fn actix_handlers(
    sem: &Semantics<'_, RootDatabase>,
    expression: Option<ast::Expr>,
) -> Vec<Handler> {
    let Some(ast::Expr::MethodCallExpr(to)) = expression else {
        return Vec::new();
    };
    let Some(bound) = sem.resolve_method_call(&to) else {
        return Vec::new();
    };
    let name = FunctionName::new(sem.db, bound);
    if (
        name.module.as_str(),
        name.receiver.as_deref(),
        name.name.as_str(),
    ) != ("actix_web::route", Some("Route"), "to")
    {
        return Vec::new();
    }
    let target = arguments(&to).next().and_then(|expr| function(sem, &expr));
    let method = match to.receiver() {
        Some(ast::Expr::CallExpr(call)) => call
            .expr()
            .and_then(|expr| function(sem, &expr))
            .and_then(|bound| {
                let maker = FunctionName::new(sem.db, bound);
                (maker.module == "actix_web::web" && maker.receiver.is_none())
                    .then(|| http_method(&maker.name))
                    .flatten()
            }),
        _ => None,
    };
    vec![Handler {
        target,
        methods: method.into_iter().map(str::to_owned).collect(),
        restriction: method
            .is_none()
            .then_some("rust.unsupported-actix-route-method"),
    }]
}

pub(super) fn scope_path(
    sem: &Semantics<'_, RootDatabase>,
    mut expr: Option<ast::Expr>,
) -> Option<String> {
    while let Some(ast::Expr::MethodCallExpr(call)) = expr {
        let name = FunctionName::new(sem.db, sem.resolve_method_call(&call)?);
        if name.module != "actix_web::scope" || name.receiver.as_deref() != Some("Scope") {
            return None;
        }
        expr = call.receiver();
    }
    let Some(ast::Expr::CallExpr(call)) = expr else {
        return None;
    };
    let name = FunctionName::new(sem.db, function(sem, &call.expr()?)?);
    if (
        name.module.as_str(),
        name.receiver.as_deref(),
        name.name.as_str(),
    ) != ("actix_web::web", None, "scope")
    {
        return None;
    }
    arguments(&call).next().and_then(literal)
}

pub(super) fn actix_factory(
    sem: &Semantics<'_, RootDatabase>,
    candidate: Function,
) -> Option<Struct> {
    let db = sem.db;
    let AssocItemContainer::Impl(implementation) = candidate.as_assoc_item(db)?.container(db)
    else {
        return None;
    };
    let trait_ = implementation.trait_(db)?;
    if !is_service_factory(db, trait_) || FunctionName::new(db, candidate).name != "register" {
        return None;
    }
    sem.source(candidate)?.file_id.macro_file()?;
    match implementation.self_ty(db).as_adt()? {
        Adt::Struct(struct_) => Some(struct_),
        _ => None,
    }
}

fn is_service_factory(db: &RootDatabase, trait_: Trait) -> bool {
    let module = trait_.module(db);
    let edition = module.krate(db).edition(db);
    module_path(db, module) == "actix_web::service"
        && trait_.name(db).display(db, edition).to_string() == "HttpServiceFactory"
}

pub(super) fn attribute_routes(
    sem: &Semantics<'_, RootDatabase>,
    register: &ast::Fn,
) -> Vec<(Option<String>, Handler)> {
    let Some(body) = register.body() else {
        return Vec::new();
    };
    body.statements()
        .filter_map(|statement| {
            let ast::Stmt::LetStmt(binding) = statement else {
                return None;
            };
            attribute_route(sem, binding.initializer()?)
        })
        .collect()
}

fn attribute_route(
    sem: &Semantics<'_, RootDatabase>,
    expr: ast::Expr,
) -> Option<(Option<String>, Handler)> {
    let ast::Expr::MethodCallExpr(to) = expr else {
        return None;
    };
    let name = FunctionName::new(sem.db, sem.resolve_method_call(&to)?);
    if !is_resource(&name) || name.name != "to" {
        return None;
    }
    let target = arguments(&to).next().and_then(|expr| function(sem, &expr));
    let mut handler = Handler {
        target,
        methods: Vec::new(),
        restriction: None,
    };
    let mut current = to.receiver();
    while let Some(ast::Expr::MethodCallExpr(call)) = current {
        apply_resource_option(sem, &call, &mut handler)?;
        current = call.receiver();
    }
    if handler.methods.len() != 1 {
        handler.methods.clear();
        handler.restriction = Some("rust.unsupported-actix-method-composition");
    }
    let resource = ast::CallExpr::cast(current?.syntax().clone())?;
    let name = FunctionName::new(sem.db, function(sem, &resource.expr()?)?);
    if !is_resource(&name) || name.name != "new" {
        return None;
    }
    let path = arguments(&resource).next().and_then(literal);
    Some((path, handler))
}

fn apply_resource_option(
    sem: &Semantics<'_, RootDatabase>,
    call: &ast::MethodCallExpr,
    handler: &mut Handler,
) -> Option<()> {
    let name = FunctionName::new(sem.db, sem.resolve_method_call(call)?);
    if !is_resource(&name) {
        return None;
    }
    match name.name.as_str() {
        "guard" => match arguments(call)
            .next()
            .and_then(|expr| method_guard(sem, expr))
        {
            Some(method) => handler.methods.push(method.to_owned()),
            None => handler.restriction = Some("rust.unsupported-actix-route-guard"),
        },
        "name" => {}
        _ => handler.restriction = Some("rust.unsupported-actix-route-option"),
    }
    Some(())
}

fn is_resource(name: &FunctionName) -> bool {
    name.module == "actix_web::resource" && name.receiver.as_deref() == Some("Resource")
}

fn method_guard(sem: &Semantics<'_, RootDatabase>, expression: ast::Expr) -> Option<&'static str> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    let name = FunctionName::new(sem.db, function(sem, &call.expr()?)?);
    if name.module != "actix_web::guard" || name.receiver.is_some() {
        return None;
    }
    http_method(&name.name.to_ascii_lowercase())
}
