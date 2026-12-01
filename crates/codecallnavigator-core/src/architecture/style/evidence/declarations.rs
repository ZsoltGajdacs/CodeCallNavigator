use super::{
    ClassFacts, ConnectionKind, Evidence, Link, ResolvedMethod, namespace_path, package_path,
    simple_name,
};
use crate::{
    architecture::{FileFacts, TypeDeclaration},
    search::ClassIdentity,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct TypeIndex<'a> {
    owners: BTreeMap<&'a str, BTreeSet<&'a ClassIdentity>>,
    unavailable: BTreeSet<&'a str>,
}

pub(super) type OwnedFiles<'a> = BTreeMap<(&'a str, &'a str, &'a str), BTreeSet<ClassIdentity>>;
type AttributedType<'a> = (&'a FileFacts, ClassIdentity, &'a TypeDeclaration);

impl Evidence {
    pub(super) fn collect_declarations(
        &mut self,
        files: &[FileFacts],
        owners: &OwnedFiles<'_>,
        collect_methods: bool,
    ) {
        let mut attributed = Vec::new();
        let mut missing_languages = BTreeSet::new();
        let mut index = TypeIndex::default();
        for file in files.iter().filter(|file| !file.is_test) {
            let scope = (file.build.as_str(), file.project.as_str());
            let classes = owners.get(&(scope.0, scope.1, file.file.as_str()));
            let matches = self.attribute_file(file, classes);
            // A call-graph container without declarations has only partial type evidence.
            let expected_count = file
                .type_declarations
                .len()
                .max(usize::from(classes.is_some()));
            if matches.len() != expected_count {
                missing_languages.insert(&file.language);
                index.record_unavailable(file, &matches);
            }
            attributed.extend(matches);
        }
        self.gaps
            .extend(missing_languages.into_iter().map(|language| {
            format!(
                "Qualified declaration or type dependency evidence is incomplete for {language}."
            )
        }));
        for (_, owner, declaration) in &attributed {
            index
                .owners
                .entry(normalized_type(&declaration.name))
                .or_default()
                .insert(owner);
        }
        self.connect_declarations(&attributed, &index, collect_methods);
    }

    fn connect_declarations(
        &mut self,
        declarations: &[AttributedType<'_>],
        index: &TypeIndex<'_>,
        with_methods: bool,
    ) {
        let mut unresolved = false;
        for declaration in declarations {
            unresolved |= self.connect_types(index, declaration);
        }
        if unresolved {
            self.gaps.push(
                "Some declared dependencies have ambiguous or unrepresented type targets.".into(),
            );
        }
        if with_methods {
            for declaration in declarations {
                self.collect_methods(index, declaration);
            }
        }
    }

    fn attribute_file<'a>(
        &mut self,
        file: &'a FileFacts,
        classes: Option<&BTreeSet<ClassIdentity>>,
    ) -> Vec<AttributedType<'a>> {
        let attributed: Vec<_> = file
            .type_declarations
            .iter()
            .filter_map(|declaration| {
                let class = declaration_owner(file, classes, declaration)?;
                let metadata = self
                    .classes
                    .entry(class.clone())
                    .or_insert_with(|| ClassFacts::for_declaration(file, declaration));
                metadata.interface |= declaration.kind.as_deref() == Some("interface");
                metadata.declaration_visibility =
                    metadata.declaration_visibility.or(declaration.visibility);
                metadata.exported = metadata.exported.or(declaration.exported);
                Some((file, class, declaration))
            })
            .collect();
        let only_class = match attributed.as_slice() {
            [(_, class, _)] if file.type_declarations.len() == 1 => Some(class),
            [] if file.names.len() == 1 => classes
                .and_then(|classes| unique(classes.iter()))
                .filter(|class| class.container == file.names[0]),
            _ => None,
        };
        if let Some(class) = only_class {
            let metadata = self.classes.get_mut(class).expect("indexed declaration");
            metadata.interface |= file.is_interface;
            metadata.annotations.extend(
                file.annotations
                    .iter()
                    .map(|name| simple_name(name).to_ascii_lowercase()),
            );
        }
        attributed
    }

    fn connect_types(&mut self, index: &TypeIndex<'_>, declaration: &AttributedType<'_>) -> bool {
        let (file, owner, declaration) = declaration;
        let kinds = [
            (
                ConnectionKind::Implementation,
                &declaration.implemented_types,
            ),
            (
                ConnectionKind::TypeDependency,
                &declaration.referenced_types,
            ),
        ];
        let targets = kinds
            .into_iter()
            .flat_map(|(kind, targets)| targets.iter().map(move |target| (kind, target)));
        let mut unresolved = false;
        for (kind, target) in targets {
            match index.resolve(target) {
                Some(Ok(to)) if owner != to => {
                    let link = Link {
                        from: owner.clone(),
                        to: to.clone(),
                        kind,
                    };
                    self.connect_declaration(link, &file.language);
                }
                Some(Err(())) => unresolved = true,
                _ => {}
            }
        }
        unresolved
    }

    fn collect_methods(&mut self, index: &TypeIndex<'_>, declaration: &AttributedType<'_>) {
        let (file, owner, declaration) = declaration;
        if declaration.methods.is_empty() {
            return;
        }
        let resolve = |name: &str| index.resolve(name).and_then(Result::ok).cloned();
        let resolve_all =
            |names: &[String]| names.iter().filter_map(|name| resolve(name)).collect();
        let methods = declaration.methods.iter().map(|method| ResolvedMethod {
            name: method.name.clone(),
            symbol: method.symbol.clone(),
            referenced_types: resolve_all(&method.referenced_types),
            called_types: resolve_all(&method.called_types),
            parameter_types: resolve_all(&method.parameter_types),
            parameter_signature: method
                .symbol
                .as_deref()
                .and_then(|symbol| parameter_signature(&file.language, symbol)),
            return_type: method.return_type.as_deref().and_then(resolve),
            called_symbols: method.called_symbols.clone(),
            effect: method.effect.clone(),
        });
        self.methods
            .entry((owner.clone(), file.file.clone()))
            .or_default()
            .extend(methods);
    }

    fn connect_declaration(&mut self, link: Link, language: &str) {
        if link.kind == ConnectionKind::Implementation {
            self.classes
                .get_mut(&link.to)
                .expect("indexed declaration")
                .interface = true;
        }
        let attribution = self.connections.entry(link).or_default();
        attribution
            .provenance
            .insert(format!("{language} compiler declaration"));
    }
}

impl ClassFacts {
    fn for_declaration(file: &FileFacts, declaration: &TypeDeclaration) -> Self {
        let (namespace, name) = if let Some([path, name]) = typescript_key(&declaration.name) {
            (
                path.rsplit_once('/')
                    .map_or("", |(directory, _)| directory)
                    .to_owned(),
                name,
            )
        } else {
            let namespace = match file.namespaces.as_slice() {
                [namespace] => namespace.as_str(),
                _ => declaration
                    .name
                    .rsplit_once('.')
                    .map_or("", |(namespace, _)| namespace),
            };
            (namespace.to_owned(), declaration.name.clone())
        };
        Self {
            name: simple_name(&name).to_ascii_lowercase(),
            path: package_path(&namespace),
            namespace: namespace_path(&namespace),
            ..Self::default()
        }
    }
}

fn parameter_signature(language: &str, symbol: &str) -> Option<String> {
    if !matches!(language, "java" | "csharp") {
        return None;
    }
    let (_, signature) = symbol.split_once('(')?;
    let (parameters, suffix) = signature.rsplit_once(')')?;
    let complete = match language {
        "java" => suffix.starts_with('|'),
        "csharp" => suffix.is_empty(),
        _ => false,
    };
    complete.then(|| parameters.to_owned())
}

pub(in crate::architecture::style) fn declaration_owner(
    file: &FileFacts,
    classes: Option<&BTreeSet<ClassIdentity>>,
    declaration: &TypeDeclaration,
) -> Option<ClassIdentity> {
    let qualified = normalized_type(&declaration.name);
    let known = classes.and_then(|classes| {
        unique(
            classes
                .iter()
                .filter(|class| normalized_type(&class.container) == qualified),
        )
    });
    let container = match file.language.as_str() {
        "typescript" if file.type_declarations.len() == 1 => {
            if let Some(class) = classes.and_then(|classes| unique(classes.iter())) {
                return Some(class.clone());
            }
            let [path, _] = typescript_key(qualified)?;
            path
        }
        "java" | "csharp" | "rust" if !qualified.is_empty() => qualified.to_owned(),
        _ => return None,
    };
    Some(known.cloned().unwrap_or_else(|| ClassIdentity {
        build: file.build.clone(),
        project: file.project.clone(),
        container,
    }))
}

fn typescript_key(name: &str) -> Option<[String; 2]> {
    serde_json::from_str(name).ok()
}

impl<'a> TypeIndex<'a> {
    fn record_unavailable(&mut self, file: &'a FileFacts, matches: &[AttributedType<'a>]) {
        let available: BTreeSet<_> = matches
            .iter()
            .map(|(_, _, declaration)| declaration.name.as_str())
            .collect();
        self.unavailable.extend(
            file.type_declarations
                .iter()
                .filter(|declaration| !available.contains(declaration.name.as_str()))
                .map(|declaration| normalized_type(&declaration.name)),
        );
    }

    /// A serialized compiler name without target build/project identifies a
    /// type only when exactly one analyzed declaration can own that name.
    fn resolve(&self, name: &str) -> Option<Result<&'a ClassIdentity, ()>> {
        let name = normalized_type(name);
        if self.unavailable.contains(name) {
            return Some(Err(()));
        }
        let candidates = self.owners.get(name)?;
        Some(unique(candidates.iter().copied()).ok_or(()))
    }
}

fn unique<T>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let first = values.next()?;
    values.next().is_none().then_some(first)
}

fn normalized_type(name: &str) -> &str {
    name.strip_prefix("global::").unwrap_or(name)
}
