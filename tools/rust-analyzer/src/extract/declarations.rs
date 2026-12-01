//! Compiler-attributed Rust declarations, type dependencies, and operations.
use super::{Extraction, Symbol, line_of, module_path, qualified_type};
use crate::workspace::{Owner, local_path, target_key};
use codecallnavigator_core::{
    architecture::{
        ArchitectureFacts, FACTS_VERSION, FileFacts, MethodDeclaration, TypeDeclaration,
    },
    model::{Edge, Node, Visibility},
};
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItemContainer, Crate, Field, HasVisibility, Impl, Module, ModuleDef,
    Semantics, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_project_model::TargetKind;
use ra_ap_syntax::{AstNode, ast};
use ra_ap_vfs::Vfs;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub(super) fn target_scope(owner: &Owner) -> String {
    format!("{}/{}", owner.package, target_key(owner))
}

pub(super) fn extract(
    source: &Extraction<'_, '_>,
    owners: &HashMap<Crate, &Owner>,
    symbols: &[Symbol],
    edges: &[Edge],
) -> (ArchitectureFacts, Vec<Node>) {
    let declarations = Declarations {
        sem: source.sem,
        vfs: source.vfs,
        owners,
        build: source.build,
    };
    let mut facts = Files::default();
    for (&krate, &owner) in owners {
        declarations.collect_crate(krate, owner, &mut facts);
    }
    let called = confirmed_callees(edges, symbols);
    for (index, symbol) in symbols.iter().enumerate() {
        declarations.collect_method(symbol, called.get(&index), &mut facts);
        facts.remove_redundant_marker(&symbol.node);
    }
    let markers = std::mem::take(&mut facts.markers);
    (facts.finish(), markers.into_values().collect())
}

struct Declarations<'a, 'db> {
    sem: &'a Semantics<'db, RootDatabase>,
    vfs: &'a Vfs,
    owners: &'a HashMap<Crate, &'a Owner>,
    build: &'a str,
}

impl<'db> Declarations<'_, 'db> {
    fn collect_crate(&self, krate: Crate, owner: &Owner, facts: &mut Files) {
        let db = self.sem.db;
        for module in krate.modules(db) {
            self.collect_type(module.into(), owner, facts);
            for definition in module.declarations(db) {
                if matches!(definition, ModuleDef::Adt(_) | ModuleDef::Trait(_)) {
                    self.collect_type(definition, owner, facts);
                }
            }
        }
        for implementation in Impl::all_in_crate(db, krate) {
            let Some(adt) = implementation.self_ty(db).as_adt() else {
                continue;
            };
            let Some(trait_name) = implementation
                .trait_(db)
                .and_then(|trait_| self.key(trait_.into()))
            else {
                continue;
            };
            if let Some(key) = self.key(adt.into()) {
                facts
                    .implementations
                    .entry(key)
                    .or_default()
                    .insert(trait_name);
            }
        }
    }

    fn collect_type(&self, definition: ModuleDef, owner: &Owner, facts: &mut Files) {
        let Some((node, kind, exported)) = self.declaration_node(definition, owner) else {
            return;
        };
        if !node.is_test && !node.is_generated {
            let declaration = facts.declaration(&node);
            declaration.kind = Some(kind.into());
            declaration.visibility = node.visibility;
            declaration.exported = Some(exported);
            declaration.referenced_types = self.referenced_types(definition);
        }
        facts
            .markers
            .insert((node.project.clone(), node.container.clone()), node);
    }

    fn declaration_node(
        &self,
        definition: ModuleDef,
        owner: &Owner,
    ) -> Option<(Node, &'static str, bool)> {
        let db = self.sem.db;
        let (source, kind, module) = match definition {
            ModuleDef::Module(module) => (
                Some(self.sem.module_definition_node(module)),
                "other",
                module,
            ),
            ModuleDef::Adt(adt) => (
                self.sem
                    .source(adt)
                    .map(|source| source.map(|node| node.syntax().clone())),
                "class",
                adt.module(db),
            ),
            ModuleDef::Trait(trait_) => (
                self.sem
                    .source(trait_)
                    .map(|source| source.map(|node| node.syntax().clone())),
                "interface",
                trait_.module(db),
            ),
            _ => return None,
        };
        let source = source?;
        let range = self.sem.original_range_opt(&source.value)?;
        let file_id = range.file_id.file_id(db);
        let file = local_path(self.vfs, file_id)?.to_str()?;
        let container = self.key(definition)?;
        let namespace = module_path(db, module);
        let label = definition.name(db).map_or_else(
            || namespace.clone(),
            |name| name.display(db, module.krate(db).edition(db)).to_string(),
        );
        let exported = definition.visibility(db).is_public() && self.public_module(module);
        let visibility = if exported {
            Visibility::Public
        } else {
            Visibility::Internal
        };
        let node = Node {
            id: serde_json::json!([self.build, owner.package, container, "declaration"])
                .to_string(),
            project: owner.package.clone(),
            build: self.build.into(),
            language: "rust".into(),
            kind: if kind == "other" {
                "module".into()
            } else {
                "type".into()
            },
            label,
            container,
            namespace,
            file: file.into(),
            line: line_of(db, file_id, usize::from(range.range.start())),
            visibility: Some(visibility),
            container_visibility: Some(visibility),
            is_test: matches!(owner.kind, TargetKind::Test | TargetKind::Bench),
            is_generated: source.file_id.macro_file().is_some(),
            ..Node::default()
        };
        Some((node, kind, exported))
    }

    fn collect_method(
        &self,
        symbol: &Symbol,
        callees: Option<&BTreeSet<(&str, &str)>>,
        facts: &mut Files,
    ) {
        if symbol.node.is_test || symbol.node.is_generated {
            return;
        }
        let declaration = facts.declaration(&symbol.node);
        // The method body may belong to a separate impl file. The authored type
        // in its own file supplies declaration visibility and type relationships.
        let mut method = self.method_signature(symbol);
        let calls = callees.into_iter().flatten();
        method.called_symbols = calls.clone().map(|(id, _)| (*id).to_owned()).collect();
        let called_types = calls
            .map(|(_, ty)| (*ty).to_owned())
            .collect::<BTreeSet<_>>();
        method.called_types = called_types.into_iter().collect();
        declaration.methods.push(method);
        declaration.kind.get_or_insert_with(|| {
            match symbol
                .function
                .as_assoc_item(self.sem.db)
                .map(|item| item.container(self.sem.db))
            {
                Some(AssocItemContainer::Trait(_)) => "interface",
                Some(AssocItemContainer::Impl(_)) => "class",
                None => "other",
            }
            .into()
        });
    }

    fn method_signature(&self, symbol: &Symbol) -> MethodDeclaration {
        let db = self.sem.db;
        let function = symbol.function;
        let params = function.params_without_self(db);
        let returned = function.ret_type(db);
        let parameter_types = params
            .iter()
            .filter_map(|param| self.nominal(&param.ty()))
            .collect();
        let mut referenced = BTreeSet::new();
        for param in params {
            self.type_dependencies(&param.ty(), &mut referenced);
        }
        self.type_dependencies(&returned, &mut referenced);
        let types = symbol
            .source
            .body()
            .into_iter()
            .flat_map(|body| body.syntax().descendants())
            .filter_map(ast::Type::cast)
            .filter_map(|ty| self.sem.resolve_type(&ty));
        for ty in types {
            self.type_dependencies(&ty, &mut referenced);
        }
        MethodDeclaration {
            name: symbol.node.label.clone(),
            symbol: Some(symbol.node.id.clone()),
            parameter_types,
            return_type: self.nominal(&returned),
            referenced_types: referenced.into_iter().collect(),
            ..MethodDeclaration::default()
        }
    }

    fn referenced_types(&self, definition: ModuleDef) -> Vec<String> {
        let db = self.sem.db;
        let fields: Vec<Field> = match definition {
            ModuleDef::Adt(Adt::Struct(item)) => item.fields(db),
            ModuleDef::Adt(Adt::Union(item)) => item.fields(db),
            ModuleDef::Adt(Adt::Enum(item)) => item
                .variants(db)
                .into_iter()
                .flat_map(|variant| variant.fields(db))
                .collect(),
            ModuleDef::Trait(item) => {
                return item
                    .direct_supertraits(db)
                    .into_iter()
                    .filter_map(|item| self.key(item.into()))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
            }
            _ => Vec::new(),
        };
        let mut referenced = BTreeSet::new();
        for field in fields {
            self.type_dependencies(&field.ty(db), &mut referenced);
        }
        referenced.into_iter().collect()
    }

    fn nominal(&self, ty: &Type<'_>) -> Option<String> {
        let ty = ty.strip_references();
        let definition = ty
            .as_adt()
            .map(ModuleDef::Adt)
            .or_else(|| ty.as_dyn_trait().map(ModuleDef::Trait))?;
        self.key(definition)
    }

    fn type_dependencies(&self, ty: &Type<'db>, names: &mut BTreeSet<String>) {
        ty.walk(self.sem.db, |part| {
            if let Some(name) = self.nominal(&part) {
                names.insert(name);
            }
        });
    }

    fn key(&self, definition: ModuleDef) -> Option<String> {
        let db = self.sem.db;
        let (krate, qualified) = if let ModuleDef::Module(module) = definition {
            (module.krate(db), module_path(db, module))
        } else {
            (
                definition.module(db)?.krate(db),
                qualified_type(db, definition)?,
            )
        };
        let owner = self.owners.get(&krate)?;
        Some(format!("{}::{qualified}", target_scope(owner)))
    }

    fn public_module(&self, module: Module) -> bool {
        let db = self.sem.db;
        module
            .path_to_root(db)
            .iter()
            .all(|module| module.is_crate_root(db) || module.visibility(db).is_public())
    }
}

#[derive(Default)]
struct Files {
    files: BTreeMap<(String, String), File>,
    implementations: BTreeMap<String, BTreeSet<String>>,
    markers: BTreeMap<(String, String), Node>,
}

struct File {
    facts: FileFacts,
    declarations: BTreeMap<String, TypeDeclaration>,
}

impl Files {
    fn remove_redundant_marker(&mut self, node: &Node) {
        if node.body_unavailable || node.is_generated {
            return;
        }
        let key = (node.project.clone(), node.container.clone());
        if !node.is_test || self.markers.get(&key).is_some_and(|marker| marker.is_test) {
            self.markers.remove(&key);
        }
    }

    fn declaration(&mut self, node: &Node) -> &mut TypeDeclaration {
        let file = self
            .files
            .entry((node.project.clone(), node.file.clone()))
            .or_insert_with(|| File {
                facts: FileFacts {
                    build: node.build.clone(),
                    project: node.project.clone(),
                    file: node.file.clone(),
                    language: node.language.clone(),
                    is_test: node.is_test,
                    ..FileFacts::default()
                },
                declarations: BTreeMap::new(),
            });
        file.facts.is_test &= node.is_test;
        if !file.facts.namespaces.contains(&node.namespace) {
            file.facts.namespaces.push(node.namespace.clone());
        }
        file.declarations
            .entry(node.container.clone())
            .or_insert_with(|| TypeDeclaration {
                name: node.container.clone(),
                ..TypeDeclaration::default()
            })
    }

    fn finish(self) -> ArchitectureFacts {
        let files = self
            .files
            .into_values()
            .map(|mut file| {
                file.facts.namespaces.sort();
                file.facts.type_declarations = file
                    .declarations
                    .into_values()
                    .map(|mut declaration| {
                        if let Some(traits) = self.implementations.get(&declaration.name) {
                            declaration.implemented_types = traits.iter().cloned().collect();
                        }
                        declaration
                    })
                    .collect();
                file.facts
            })
            .collect();
        ArchitectureFacts {
            version: FACTS_VERSION,
            files,
        }
    }
}

fn confirmed_callees<'a>(
    edges: &[Edge],
    symbols: &'a [Symbol],
) -> HashMap<usize, BTreeSet<(&'a str, &'a str)>> {
    let mut calls = HashMap::<_, BTreeSet<_>>::new();
    for edge in edges {
        if edge.kind == "call" && edge.certainty == "direct" {
            let callee = &symbols[edge.to as usize].node;
            calls
                .entry(edge.from as usize)
                .or_default()
                .insert((callee.id.as_str(), callee.container.as_str()));
        }
    }
    calls
}
