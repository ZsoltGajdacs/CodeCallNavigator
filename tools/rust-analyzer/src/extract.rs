//! Normalize HIR declarations before resolving body calls against the same identities.
mod body;
mod declarations;
mod framework;
mod test_overlay;
pub(super) use test_overlay::merge as supplement_tests;

use crate::workspace::{Owner, ResultData, local_path};
use anyhow::{Context, Result, ensure};
use codecallnavigator_core::{
    flow::{ExecutionTiming, FlowInventory, FunctionFlowIR, INVENTORY_VERSION, SourceSpan},
    model::{Edge, EntryPoints, GraphData, Node, Visibility},
};
use ra_ap_hir::{
    AsAssocItem, AssocItem, AssocItemContainer, Crate, Function, HasVisibility, Impl, Module,
    ModuleDef, Semantics,
};
use ra_ap_ide_db::{RootDatabase, base_db::SourceDatabase};
use ra_ap_project_model::TargetKind;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use ra_ap_vfs::{FileId, Vfs, VfsPath};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
};

const PROVENANCE: &str = "rust-analyzer.hir.v1";

struct Symbol {
    function: Function,
    node: Node,
    source: ast::Fn,
    file: FileId,
    span: SourceSpan,
    application_start: bool,
}

struct SymbolContainer {
    display_container: String,
    impl_key: String,
}

pub(super) fn graph(
    db: &RootDatabase,
    vfs: &Vfs,
    manifest: &Path,
    owners: &HashMap<PathBuf, Vec<Owner>>,
) -> Result<ResultData> {
    // Rust-analyzer's trait solver uses the attached database while lowering bodies.
    ra_ap_hir::attach_db(db, || extract_graph(db, vfs, manifest, owners))
}

fn extract_graph(
    db: &RootDatabase,
    vfs: &Vfs,
    manifest: &Path,
    owners: &HashMap<PathBuf, Vec<Owner>>,
) -> Result<ResultData> {
    let sem = Semantics::new(db);
    let build = manifest
        .to_str()
        .context("Cargo manifest path must be UTF-8")?;
    let extraction = Extraction {
        sem: &sem,
        vfs,
        build,
    };
    let crates = owned_crates(db, vfs, owners);
    let symbols = extraction.collect_symbols(&crates);
    ensure!(
        symbols
            .windows(2)
            .all(|pair| pair[0].node.id != pair[1].node.id),
        "Duplicate Rust semantic symbol identity"
    );
    let (edges, flows) = extract_bodies(&sem, &symbols);
    let (mut architecture, markers) = declarations::extract(&extraction, &crates, &symbols, &edges);
    for facts in &mut architecture.files {
        if let Some((file, _)) = vfs.file_id(&VfsPath::new_real_path(facts.file.clone())) {
            facts.content = db.file_text(file).text(db).to_string();
        }
    }
    let boundaries = framework::inventory(&sem, &symbols);
    let entries = EntryPoints {
        application_starts: symbols
            .iter()
            .filter(|symbol| symbol.application_start)
            .map(|symbol| symbol.node.id.clone())
            .collect(),
        ..EntryPoints::default()
    };
    let files: BTreeMap<_, _> = symbols
        .iter()
        .map(|symbol| (symbol.node.file.clone(), symbol.file))
        .collect();
    let source_hashes = files
        .into_iter()
        .map(|(path, file)| (path, file_hash(db, file)))
        .collect();
    let graph = GraphData {
        boundaries: Some(boundaries),
        nodes: symbols
            .into_iter()
            .map(|symbol| symbol.node)
            .chain(markers)
            .collect(),
        edges,
        entry_points: Some(entries),
        architecture: Some(architecture),
        flow_inventory: Some(FlowInventory {
            version: INVENTORY_VERSION,
            functions: flows,
        }),
        ..GraphData::default()
    };
    graph.validate()?;
    Ok(ResultData::new(graph, source_hashes))
}

fn owned_crates<'a>(
    db: &RootDatabase,
    vfs: &Vfs,
    owners: &'a HashMap<PathBuf, Vec<Owner>>,
) -> HashMap<Crate, &'a Owner> {
    Crate::all(db)
        .into_iter()
        .filter_map(|krate| {
            let candidates = owners.get(local_path(vfs, krate.root_file(db))?)?;
            let display = krate.display_name(db).map(|name| name.to_string());
            let owner = candidates
                .iter()
                .find(|owner| display.as_deref() == Some(&owner.target.replace('-', "_")))
                .or_else(|| (candidates.len() == 1).then(|| &candidates[0]))?;
            Some((krate, owner))
        })
        .collect()
}

struct Extraction<'a, 'db> {
    sem: &'a Semantics<'db, RootDatabase>,
    vfs: &'a Vfs,
    build: &'a str,
}

fn extract_bodies(
    sem: &Semantics<'_, RootDatabase>,
    symbols: &[Symbol],
) -> (Vec<Edge>, Vec<FunctionFlowIR>) {
    let bindings = body::Bindings::new(sem.db, symbols);
    let mut edges = Vec::new();
    let mut flows = Vec::new();
    for (index, symbol) in symbols.iter().enumerate() {
        let Some(block) = symbol.source.body() else {
            continue;
        };
        let mut extractor = body::Body::new(sem, symbol, symbols, &bindings);
        let body = extractor.block(block);
        edges.extend(extractor.edges(index));
        let node = &symbol.node;
        flows.push(FunctionFlowIR {
            execution: if symbol.function.is_async(sem.db) {
                ExecutionTiming::Unknown
            } else {
                ExecutionTiming::Synchronous
            },
            symbol: node.id.clone(),
            file: node.file.clone(),
            build: node.build.clone(),
            project: node.project.clone(),
            language: node.language.clone(),
            span: symbol.span,
            body,
            diagnostics: extractor.diagnostics,
        });
    }
    (edges, flows)
}

pub(super) fn publish_routes(graph: &mut GraphData) {
    let Some(inventory) = &graph.boundaries else {
        return;
    };
    graph
        .entry_points
        .get_or_insert_with(EntryPoints::default)
        .framework_entries = inventory
        .routes
        .iter()
        .filter_map(|route| route.symbol.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    graph
        .diagnostics
        .extend(route_diagnostics(&inventory.routes));
}

fn route_diagnostics(routes: &[codecallnavigator_core::boundary::RouteFact]) -> Vec<String> {
    routes
        .iter()
        .filter(|route| {
            route.path.is_none() || route.symbol.is_none() || !route.restrictions.is_empty()
        })
        .map(|route| {
            let reason = if route.restrictions.is_empty() {
                "unresolved route or handler".to_owned()
            } else {
                route.restrictions.join(", ")
            };
            format!(
                "Rust {} route at {}:{}: {reason}",
                route.framework, route.site.file, route.site.line
            )
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn file_hash(db: &RootDatabase, file: FileId) -> String {
    let content = db.file_text(file).text(db);
    blake3::hash(content.as_bytes()).to_hex().to_string()
}

pub(super) fn observe_sources(
    db: &RootDatabase,
    vfs: &Vfs,
    roots: &BTreeSet<PathBuf>,
    result: &mut ResultData,
) {
    let mut hashes: BTreeMap<_, _> = std::mem::take(&mut result.source_hashes)
        .into_iter()
        .collect();
    for (file, _) in vfs.iter() {
        let Some(path) = local_path(vfs, file) else {
            continue;
        };
        if !roots.iter().any(|root| path.starts_with(root)) {
            continue;
        }
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        if let Some(parent) = path.parent() {
            result.watch_dirs.insert(parent.to_path_buf());
        }
        let Some(path) = path.to_str() else { continue };
        hashes
            .entry(path.to_owned())
            .or_insert_with(|| file_hash(db, file));
    }
    result.source_hashes = hashes.into_iter().collect();
}

fn functions(db: &RootDatabase, krate: Crate) -> Vec<Function> {
    let mut items = Vec::new();
    for module in krate.modules(db) {
        for declaration in module.declarations(db) {
            match declaration {
                ModuleDef::Function(function) => items.push(function),
                ModuleDef::Trait(trait_) => {
                    items.extend(trait_.items(db).into_iter().filter_map(as_function))
                }
                _ => {}
            }
        }
    }
    for implementation in Impl::all_in_crate(db, krate) {
        items.extend(implementation.items(db).into_iter().filter_map(as_function));
    }
    items
}

fn as_function(item: AssocItem) -> Option<Function> {
    match item {
        AssocItem::Function(function) => Some(function),
        _ => None,
    }
}

impl Extraction<'_, '_> {
    fn collect_symbols(&self, crates: &HashMap<Crate, &Owner>) -> Vec<Symbol> {
        let mut symbols = Vec::new();
        let mut seen = HashSet::new();
        for (&krate, &owner) in crates {
            let mut functions = functions(self.sem.db, krate);
            functions.extend(framework::attribute_handlers(self.sem, &functions));
            symbols.extend(
                functions
                    .into_iter()
                    .filter(|function| seen.insert(*function))
                    .filter_map(|function| self.symbol(owner, function)),
            );
        }
        symbols.sort_by(|a, b| a.node.id.cmp(&b.node.id));
        symbols
    }

    fn symbol(&self, owner: &Owner, function: Function) -> Option<Symbol> {
        let sem = self.sem;
        let db = sem.db;
        let source = sem.source(function)?;
        let range = sem.original_range(source.value.syntax());
        let file_id = range.file_id.file_id(db);
        let file = local_path(self.vfs, file_id)?.to_str()?.to_owned();
        let span = span(range.range);
        let line = line_of(db, file_id, span.start);
        let module = function.module(db);
        let krate = module.krate(db);
        let target = declarations::target_scope(owner);
        let namespace = module_path(db, module);
        let qualifier = format!("{target}::{namespace}");
        let SymbolContainer {
            display_container,
            impl_key,
        } = self.symbol_container(function, &target, &qualifier)?;
        let label = function.name(db).display(db, krate.edition(db)).to_string();
        let build = self.build;
        let id = serde_json::json!([
            build,
            owner.package,
            qualifier,
            display_container,
            impl_key,
            label
        ])
        .to_string();
        let visibility = function
            .visibility(db)
            .is_public()
            .then_some(Visibility::Public)
            .or(Some(Visibility::Internal));
        let application_start =
            label == "main" && module == krate.root_module(db) && owner.kind == TargetKind::Bin;
        let node = Node {
            id,
            project: owner.package.clone(),
            build: build.into(),
            language: "rust".into(),
            kind: "method".into(),
            label,
            signature: source
                .value
                .param_list()
                .map_or_else(String::new, |params| params.syntax().text().to_string()),
            visibility,
            container_visibility: None,
            namespace,
            container: display_container,
            file,
            line,
            is_test: function.is_test(db)
                || matches!(owner.kind, TargetKind::Test | TargetKind::Bench),
            is_generated: source.file_id.macro_file().is_some()
                && sem.original_ast_node(source.value.clone()).is_none(),
            body_unavailable: source.value.body().is_none(),
        };
        Some(Symbol {
            function,
            node,
            source: source.value,
            file: file_id,
            span,
            application_start,
        })
    }

    fn symbol_container(
        &self,
        function: Function,
        target: &str,
        qualifier: &str,
    ) -> Option<SymbolContainer> {
        let db = self.sem.db;
        let assoc = function.as_assoc_item(db).map(|item| item.container(db));
        Some(match assoc {
            Some(AssocItemContainer::Impl(implementation)) => {
                self.impl_container(implementation, target)
            }
            Some(AssocItemContainer::Trait(trait_)) => SymbolContainer {
                display_container: format!(
                    "{target}::{}",
                    qualified_type(db, ModuleDef::Trait(trait_))?
                ),
                impl_key: String::new(),
            },
            None => SymbolContainer {
                display_container: qualifier.to_owned(),
                impl_key: String::new(),
            },
        })
    }

    fn impl_container(&self, implementation: Impl, target: &str) -> SymbolContainer {
        let db = self.sem.db;
        let source = self.sem.source(implementation).map(|item| item.value);
        let source_type = source.as_ref().and_then(ast::Impl::self_ty);
        let display_type = type_name(db, &implementation.self_ty(db)).unwrap_or_else(|| {
            source_type
                .as_ref()
                .map_or_else(|| "<impl>".into(), |ty| ty.syntax().text().to_string())
        });
        let trait_name = implementation
            .trait_(db)
            .and_then(|item| qualified_type(db, ModuleDef::Trait(item)))
            .unwrap_or_default();
        let trait_type = source.as_ref().and_then(ast::Impl::trait_);
        SymbolContainer {
            display_container: format!("{target}::{display_type}"),
            impl_key: impl_key(&trait_name, trait_type.as_ref(), source_type.as_ref()),
        }
    }
}

fn impl_key(
    trait_name: &str,
    trait_type: Option<&ast::Type>,
    self_type: Option<&ast::Type>,
) -> String {
    let arguments = trait_type
        .and_then(ast::Type::generic_arg_list)
        .map(|arguments| normalized_tokens(arguments.syntax()))
        .unwrap_or_default();
    let receiver = self_type
        .map(|ty| normalized_tokens(ty.syntax()))
        .unwrap_or_default();
    format!("{trait_name}{arguments} for {receiver}")
}

fn normalized_tokens(syntax: &SyntaxNode) -> String {
    syntax
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

fn module_path(db: &RootDatabase, module: Module) -> String {
    let krate = module.krate(db);
    let mut path = module
        .path_to_root(db)
        .into_iter()
        .filter_map(|part| part.name(db))
        .map(|name| name.display(db, krate.edition(db)).to_string())
        .collect::<Vec<_>>();
    path.reverse();
    path.insert(
        0,
        krate
            .display_name(db)
            .map_or_else(|| "crate".into(), |name| name.to_string()),
    );
    path.join("::")
}

fn qualified_type(db: &RootDatabase, definition: ModuleDef) -> Option<String> {
    let module = definition.module(db)?;
    let name = definition.name(db)?;
    Some(format!(
        "{}::{}",
        module_path(db, module),
        name.display(db, module.krate(db).edition(db))
    ))
}

fn type_name(db: &RootDatabase, ty: &ra_ap_hir::Type<'_>) -> Option<String> {
    qualified_type(
        db,
        match ty.as_reference() {
            Some((inner, _)) => inner.as_adt()?,
            None => ty.as_adt()?,
        }
        .into(),
    )
}

fn span(range: ra_ap_syntax::TextRange) -> SourceSpan {
    SourceSpan {
        start: usize::from(range.start()),
        end: usize::from(range.end()),
    }
}

fn line_of(db: &RootDatabase, file: FileId, offset: usize) -> u32 {
    let Ok(offset) = u32::try_from(offset) else {
        return 1;
    };
    ra_ap_ide_db::line_index(db, file)
        .try_line_col(offset.into())
        .map_or(1, |site| site.line + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ra_ap_syntax::{Edition, SourceFile};

    fn key(trait_name: &str, source: &str) -> String {
        let source = SourceFile::parse(source, Edition::CURRENT).ok().unwrap();
        let implementation = source
            .syntax()
            .children()
            .find_map(ast::Impl::cast)
            .unwrap();
        impl_key(
            trait_name,
            implementation.trait_().as_ref(),
            implementation.self_ty().as_ref(),
        )
    }

    #[test]
    fn impl_keys_encode_trait_arguments_and_ignore_trivia() {
        let name = "example::Convert";
        let original = key(name, "impl Convert<Vec<Input>, 1> for Wrapper<Output> {}");
        assert_eq!(
            original,
            key(
                name,
                "impl Convert < Vec< /* comment */ Input >, 1 > for Wrapper < Output > {}"
            )
        );
        assert_ne!(
            original,
            key(name, "impl Convert<Vec<Other>, 1> for Wrapper<Output> {}")
        );
        assert_ne!(
            original,
            key(name, "impl Convert<Vec<Input>, 2> for Wrapper<Output> {}")
        );
    }

    #[test]
    fn impl_keys_keep_the_legacy_shape_without_trait_arguments() {
        assert_eq!(
            key("example::Convert", "impl Convert for Wrapper<Output> {}"),
            "example::Convert for Wrapper < Output >"
        );
        assert_eq!(
            key("", "impl Wrapper<Output> {}"),
            " for Wrapper < Output >"
        );
    }
}
