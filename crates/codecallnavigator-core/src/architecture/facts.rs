//! Compiler-owned file facts; derived layer assignments never enter analyzer graphs.
use crate::model::Visibility;
use serde::{Deserialize, Serialize};

pub const FACTS_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectureFacts {
    pub version: u32,
    pub files: Vec<FileFacts>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileFacts {
    pub build: String,
    pub project: String,
    pub file: String,
    pub language: String,
    pub namespaces: Vec<String>,
    pub names: Vec<String>,
    pub kinds: Vec<String>,
    pub annotations: Vec<String>,
    pub method_annotations: Vec<String>,
    pub base_types: Vec<String>,
    pub annotated_interfaces: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub package_annotations: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_module_open: Option<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub type_declarations: Vec<TypeDeclaration>,
    pub is_interface: bool,
    pub content: String,
    pub is_test: bool,
}

/// Positive, compiler-attributed evidence for a declaration in the owning file.
/// Targets are compiler names, resolved within the analyzed graph by consumers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeDeclaration {
    pub name: String,
    pub implemented_types: Vec<String>,
    pub referenced_types: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility: Option<Visibility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exported: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<MethodDeclaration>,
}

/// Source dependencies are attributed to the declared operation before runtime dispatch.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MethodDeclaration {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parameter_types: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_type: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub referenced_types: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub called_types: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub called_symbols: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<MethodEffect>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MethodEffect {
    pub known_effects: Vec<EffectSite>,
    pub unknowns: Vec<EffectSite>,
    pub project_symbols: Vec<String>,
    pub submitted_symbols: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectSite {
    pub reason: String,
    pub line: u32,
    pub column: u32,
}

pub fn file_key(build: &str, project: &str, file: &str) -> String {
    serde_json::to_string(&[build, project, file]).expect("string arrays serialize")
}
