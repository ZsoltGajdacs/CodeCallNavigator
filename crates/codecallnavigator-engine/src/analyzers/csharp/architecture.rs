//! Roslyn-owned file facts; graph inclusion and architecture classification remain separate.
use super::{SourceOwners, source};
use crate::{
    architecture::{
        ArchitectureFacts, EffectSite, FileFacts, MethodDeclaration, MethodEffect, TypeDeclaration,
    },
    discovery::BuildTarget,
    model::Visibility,
};
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AtlasFileFacts {
    assembly: String,
    file: String,
    content: String,
    #[serde(default)]
    source_code_page: Option<u32>,
    namespaces: Vec<String>,
    names: Vec<String>,
    kinds: Vec<String>,
    annotations: Vec<String>,
    method_annotations: Vec<String>,
    base_types: Vec<String>,
    annotated_interfaces: Vec<String>,
    #[serde(default)]
    type_declarations: Vec<AtlasTypeDeclaration>,
    is_interface: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AtlasTypeDeclaration {
    name: String,
    implemented_types: Vec<String>,
    referenced_types: Vec<String>,
    kind: String,
    visibility: Option<Visibility>,
    methods: Vec<AtlasMethodDeclaration>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AtlasMethodDeclaration {
    name: String,
    symbol: String,
    parameter_types: Vec<String>,
    return_type: Option<String>,
    referenced_types: Vec<String>,
    called_types: Vec<String>,
    called_symbols: Vec<String>,
    #[serde(default)]
    effect: Option<AtlasMethodEffect>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AtlasMethodEffect {
    known_effects: Vec<EffectSite>,
    unknowns: Vec<EffectSite>,
    project_symbols: Vec<String>,
    submitted_symbols: Vec<String>,
}

impl From<AtlasMethodEffect> for MethodEffect {
    fn from(facts: AtlasMethodEffect) -> Self {
        Self {
            known_effects: facts.known_effects,
            unknowns: facts.unknowns,
            project_symbols: facts.project_symbols,
            submitted_symbols: facts.submitted_symbols,
        }
    }
}

impl From<AtlasMethodDeclaration> for MethodDeclaration {
    fn from(facts: AtlasMethodDeclaration) -> Self {
        Self {
            name: facts.name,
            symbol: Some(facts.symbol),
            parameter_types: facts.parameter_types,
            return_type: facts.return_type,
            referenced_types: facts.referenced_types,
            called_types: facts.called_types,
            called_symbols: facts.called_symbols,
            effect: facts.effect.map(MethodEffect::from),
        }
    }
}

impl From<AtlasTypeDeclaration> for TypeDeclaration {
    fn from(facts: AtlasTypeDeclaration) -> Self {
        Self {
            name: facts.name,
            implemented_types: facts.implemented_types,
            referenced_types: facts.referenced_types,
            kind: Some(facts.kind),
            visibility: facts.visibility,
            methods: facts
                .methods
                .into_iter()
                .map(MethodDeclaration::from)
                .collect(),
            exported: None,
        }
    }
}

pub(super) struct Context<'a> {
    pub build: &'a BuildTarget,
    pub root: &'a Path,
    pub owners: &'a SourceOwners,
    pub snapshots: &'a mut source::Snapshots,
}

pub(super) fn normalize(
    files: Option<Vec<AtlasFileFacts>>,
    context: Context<'_>,
) -> Result<Option<ArchitectureFacts>> {
    let Some(files) = files else {
        return Ok(None);
    };
    let mut facts = Vec::new();
    for file in files {
        ensure!(
            file.source_code_page.is_none_or(|page| page > 0),
            "C# source facts contain an invalid compiler code page"
        );
        let path = source::path(context.root, &file.file);
        let Some(owner) = context
            .owners
            .get(&path)
            .and_then(|owners| owners.get(&file.assembly))
        else {
            continue;
        };
        facts.push(FileFacts {
            build: context.build.path.to_string_lossy().into_owned(),
            project: owner.project.clone(),
            file: path.to_string_lossy().into_owned(),
            language: "csharp".into(),
            namespaces: file.namespaces,
            names: file.names,
            kinds: file.kinds,
            annotations: file.annotations,
            method_annotations: file.method_annotations,
            base_types: file.base_types,
            annotated_interfaces: file.annotated_interfaces,
            package_annotations: Vec::new(),
            application_module_open: None,
            type_declarations: file
                .type_declarations
                .into_iter()
                .map(TypeDeclaration::from)
                .collect(),
            is_interface: file.is_interface,
            content: context.snapshots.content(
                source::CompilerContext {
                    file: &path,
                    assembly: &file.assembly,
                    code_page: file.source_code_page,
                },
                &file.content,
            )?,
            is_test: owner.is_test,
        });
    }
    facts.sort_by(|a, b| (&a.project, &a.file).cmp(&(&b.project, &b.file)));
    facts.dedup();
    Ok(Some(ArchitectureFacts {
        version: 1,
        files: facts,
    }))
}
