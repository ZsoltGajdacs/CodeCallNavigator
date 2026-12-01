//! Validated source declaration inventory, independent of graph inclusion policy.
#[cfg(test)]
use super::JavaInput;
use super::{
    lambda_correlation::{LambdaCorrelations, PendingCorrelations},
    lambda_names::SourceLambda,
    metadata::{method_key, unescape},
    tables::tsv_rows,
};
use crate::architecture::{MethodDeclaration, TypeDeclaration};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
    sync::Arc,
};

const FRAMEWORK_QUALIFIED_HTTP: u32 = 10;
const TYPE_DECLARATIONS: u32 = 11;
const METHOD_DECLARATIONS: u32 = 12;
pub(super) const VERSION: u32 = 13;

pub(super) type Inventories = HashMap<usize, Arc<SourceInventory>>;

#[derive(Default)]
pub(super) struct SourceInventory {
    pub generation: u32,
    declarations: HashSet<String>,
    lambdas: HashMap<String, Vec<SourceLambda>>,
    pub architecture: Vec<crate::architecture::FileFacts>,
    pub has_architecture: bool,
    pub has_flow: bool,
    pub has_framework: bool,
    pub has_http: bool,
    pub has_portable_lambdas: bool,
    pub has_lambda_correlations: bool,
    pub lambda_correlations: LambdaCorrelations,
    pub http_routes: Vec<super::http::SourceRoute>,
    pub http_diagnostics: Vec<String>,
    pub flows: Vec<super::flow_inventory::SourceFlow>,
    pub framework: Vec<super::framework::SourcePair>,
    pub framework_diagnostics: Vec<String>,
    pub framework_listeners: Vec<String>,
}

impl SourceInventory {
    pub fn read_current(path: &Path) -> Result<Self> {
        let inventory = Self::read(path)?;
        ensure!(
            inventory.generation == VERSION,
            "Java source inventory lacks attributed type declarations capability kind_v{VERSION}; rebuild the matching Java adapter"
        );
        Ok(inventory)
    }

    pub fn read(path: &Path) -> Result<Self> {
        let mut inventory = Self::default();
        let mut correlations = PendingCorrelations::default();
        let mut declarations = TypeDeclarations::default();
        let mut packages = Vec::new();
        let mut rows = tsv_rows(path)?;
        let mut header = rows.next().transpose()?;
        inventory.capabilities(&mut header);
        validate_header(header.as_deref())?;
        for row in rows {
            let row = row?;
            ensure!(row.len() == 9, "Malformed Java source inventory");
            let fields: Vec<_> = row.iter().map(|field| unescape(field)).collect();
            match fields[0].as_str() {
                "method" => {
                    inventory
                        .declarations
                        .insert(method_key(&fields[1], &fields[2]));
                }
                "flow" => {
                    inventory.flows.push(serde_json::from_str(&fields[3])?);
                }
                "lambda-binding" => correlations.binding(&fields[3])?,
                "lambda-correlation" => correlations.correlation(&fields[3])?,
                "http-route" => inventory.http_routes.push(super::http::SourceRoute::read(
                    &fields[3],
                    inventory.generation >= FRAMEWORK_QUALIFIED_HTTP,
                )?),
                "http-diagnostic" if inventory.generation >= FRAMEWORK_QUALIFIED_HTTP => inventory
                    .http_diagnostics
                    .push(serde_json::from_str(&fields[3])?),
                "framework" => inventory.framework.push(serde_json::from_str(&fields[3])?),
                "framework-listener" => inventory.framework_listeners.push(fields[3].clone()),
                "framework-diagnostic" => inventory.framework_diagnostics.push(fields[3].clone()),
                "architecture" => {
                    inventory.architecture.push(architecture_row(&fields)?);
                }
                "architecture-type" if inventory.generation >= TYPE_DECLARATIONS => {
                    declarations.add(&fields)?
                }
                "architecture-method" if inventory.generation >= METHOD_DECLARATIONS => {
                    declarations.add_method(&fields)?
                }
                "architecture-package" if inventory.generation >= TYPE_DECLARATIONS => {
                    packages.push(architecture_package(&fields)?);
                }
                "lambda" => {
                    inventory
                        .lambdas
                        .entry(fields[1].clone())
                        .or_default()
                        .push(SourceLambda::parse(&fields)?);
                }
                _ => anyhow::bail!("Unknown Java source inventory kind"),
            }
        }
        merge_packages(&mut inventory.architecture, packages)?;
        declarations.attach(&mut inventory.architecture)?;
        inventory.lambda_correlations =
            correlations.validate(&inventory.flows, inventory.has_lambda_correlations)?;
        Ok(inventory)
    }

    fn capabilities(&mut self, header: &mut Option<Vec<String>>) {
        let generation = header
            .as_ref()
            .and_then(|fields| fields.first())
            .map(|field| inventory_generation(field))
            .unwrap_or(0);
        self.generation = generation;
        self.has_lambda_correlations = generation >= 8;
        self.has_portable_lambdas = generation >= 7;
        self.has_http = generation >= 6;
        self.has_framework = generation >= 5;
        self.has_flow = generation >= 4;
        self.has_architecture = generation >= 3;
        if self.has_architecture {
            header.as_mut().unwrap()[0] = "kind_v2".into();
        }
    }

    pub fn declares(&self, signature: &str, return_type: &str) -> bool {
        self.declarations
            .contains(&method_key(signature, return_type))
    }

    pub fn lambda_label(&self, method: &super::metadata::MethodMetadata) -> String {
        let name = super::lambda_names::method_name(&method.signature);
        if method.flags & 0x1000 == 0 || !name.starts_with("lambda$") {
            return name.into();
        }
        self.lambdas
            .get(&method.class.name)
            .and_then(|sources| {
                super::lambda_names::resolve(sources, method.start_line, method.end_line)
            })
            .unwrap_or_else(|| super::lambda_names::fallback(name))
    }

    pub fn has_lambda(&self, class: &str, line: u32) -> bool {
        self.lambdas.get(class).is_some_and(|ranges| {
            ranges
                .iter()
                .any(|source| line == 0 || source.contains(line, line))
        })
    }
}

#[cfg(test)]
pub(super) fn inventories(output: &Path, inputs: &[JavaInput]) -> Result<Inventories> {
    inputs
        .iter()
        .enumerate()
        .filter(|(_, input)| input.source_set.is_some())
        .map(|(index, _)| {
            Ok((
                index + 1,
                Arc::new(SourceInventory::read(
                    &output.join(format!("source-{}.tsv", index + 1)),
                )?),
            ))
        })
        .collect()
}

#[derive(Default)]
struct TypeDeclarations(BTreeMap<String, BTreeMap<String, TypeDeclaration>>);

fn validate_header(header: Option<&[String]>) -> Result<()> {
    const FIELDS: &[&str] = &[
        "kind_v2",
        "signature",
        "return_type",
        "start_line",
        "end_line",
        "start_column",
        "end_column",
        "context",
        "assigned_name",
    ];
    ensure!(
        header.is_some_and(|row| row.iter().map(String::as_str).eq(FIELDS.iter().copied())),
        "Unsupported Java source inventory format; rebuild the Java adapter"
    );
    Ok(())
}

impl TypeDeclarations {
    fn add(&mut self, fields: &[String]) -> Result<()> {
        let entry = TypeDeclaration {
            name: fields[2].clone(),
            implemented_types: architecture_values(&fields[3]),
            referenced_types: architecture_values(&fields[4]),
            kind: (!fields[5].is_empty()).then(|| fields[5].clone()),
            visibility: (!fields[6].is_empty())
                .then(|| serde_json::from_value(serde_json::Value::String(fields[6].clone())))
                .transpose()?,
            ..TypeDeclaration::default()
        };
        ensure!(
            !entry.name.is_empty(),
            "Missing Java architecture type identity"
        );
        let previous = self
            .0
            .entry(fields[1].clone())
            .or_default()
            .insert(entry.name.clone(), entry);
        ensure!(
            previous.is_none(),
            "Duplicate Java architecture type identity"
        );
        Ok(())
    }

    fn add_method(&mut self, fields: &[String]) -> Result<()> {
        let owner = self
            .0
            .get_mut(&fields[1])
            .and_then(|types| types.get_mut(&fields[2]))
            .context("Java architecture method has no owning declaration")?;
        owner
            .methods
            .push(serde_json::from_str::<MethodDeclaration>(&fields[3])?);
        Ok(())
    }

    fn attach(mut self, files: &mut [crate::architecture::FileFacts]) -> Result<()> {
        for facts in files {
            if let Some(types) = self.0.remove(&facts.file) {
                facts.type_declarations = types.into_values().collect();
            }
        }
        ensure!(
            self.0.is_empty(),
            "Java type facts lack an owning source inventory"
        );
        Ok(())
    }
}

fn architecture_values(value: &str) -> Vec<String> {
    value
        .split(',')
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn architecture_row(fields: &[String]) -> Result<crate::architecture::FileFacts> {
    let list = |index: usize| architecture_values(&fields[index]);
    let file = &fields[1];
    ensure!(
        Path::new(file).is_absolute(),
        "Java architecture source path is not absolute"
    );
    let kinds = list(4);
    Ok(crate::architecture::FileFacts {
        file: file.clone(),
        language: "java".into(),
        namespaces: list(2),
        names: list(3),
        is_interface: kinds.iter().any(|kind| kind == "interface"),
        kinds,
        annotations: list(5),
        method_annotations: list(6),
        base_types: list(7),
        annotated_interfaces: list(8),
        content: std::fs::read_to_string(file)?,
        ..Default::default()
    })
}

fn architecture_package(fields: &[String]) -> Result<crate::architecture::FileFacts> {
    let file = &fields[1];
    ensure!(
        Path::new(file).is_absolute(),
        "Java package source path is not absolute"
    );
    ensure!(
        !fields[2].is_empty(),
        "Missing Java architecture package identity"
    );
    Ok(crate::architecture::FileFacts {
        file: file.clone(),
        language: "java".into(),
        namespaces: vec![fields[2].clone()],
        package_annotations: architecture_values(&fields[3]),
        application_module_open: (!fields[4].is_empty())
            .then(|| fields[4].parse())
            .transpose()?,
        content: std::fs::read_to_string(file)?,
        ..Default::default()
    })
}

fn merge_packages(
    architecture: &mut Vec<crate::architecture::FileFacts>,
    packages: Vec<crate::architecture::FileFacts>,
) -> Result<()> {
    use std::collections::btree_map::Entry::{Occupied, Vacant};
    let mut by_file: BTreeMap<_, _> = architecture
        .drain(..)
        .map(|facts| (facts.file.clone(), facts))
        .collect();
    for package in packages {
        match by_file.entry(package.file.clone()) {
            Occupied(mut entry) => {
                let file = entry.get_mut();
                ensure!(
                    file.namespaces == package.namespaces,
                    "Conflicting Java package ownership"
                );
                file.package_annotations = package.package_annotations;
                file.application_module_open = package.application_module_open;
            }
            Vacant(entry) => {
                entry.insert(package);
            }
        }
    }
    architecture.extend(by_file.into_values());
    Ok(())
}

// Recognize only advertised formats; unknown future headers must not inherit capabilities.
fn inventory_generation(field: &str) -> u32 {
    match field {
        "kind_v2" => 2,
        "kind_v3" => 3,
        "kind_v4" => 4,
        "kind_v5" => 5,
        "kind_v6" => 6,
        "kind_v7" => 7,
        "kind_v8" => 8,
        "kind_v9" => 9,
        "kind_v10" => FRAMEWORK_QUALIFIED_HTTP,
        "kind_v11" => TYPE_DECLARATIONS,
        "kind_v12" => METHOD_DECLARATIONS,
        "kind_v13" => VERSION,
        _ => 0,
    }
}

#[cfg(test)]
mod capability_tests {
    use super::SourceInventory;
    #[test]
    fn legacy_inventory_is_readable_but_cannot_satisfy_current_runtime() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("source.tsv");
        let suffix = "\tsignature\treturn_type\tstart_line\tend_line\tstart_column\tend_column\tcontext\tassigned_name\n";
        for version in ["kind_v2", "kind_v3", "kind_v4", "kind_v5", "kind_v6"] {
            std::fs::write(&path, format!("{version}{suffix}")).unwrap();
            assert!(!SourceInventory::read(&path).unwrap().has_portable_lambdas);
            assert!(
                SourceInventory::read_current(&path)
                    .err()
                    .unwrap()
                    .to_string()
                    .contains("rebuild the matching Java adapter")
            );
        }
        std::fs::write(&path, format!("kind_v7{suffix}")).unwrap();
        assert!(SourceInventory::read(&path).unwrap().has_portable_lambdas);
        assert!(SourceInventory::read_current(&path).is_err());
        std::fs::write(&path, format!("kind_v8{suffix}")).unwrap();
        assert!(
            SourceInventory::read(&path)
                .unwrap()
                .has_lambda_correlations
        );
        assert!(SourceInventory::read_current(&path).is_err());
        std::fs::write(&path, format!("kind_v9{suffix}")).unwrap();
        assert!(SourceInventory::read(&path).unwrap().has_http);
        assert!(SourceInventory::read_current(&path).is_err());
        std::fs::write(&path, format!("kind_v10{suffix}")).unwrap();
        assert!(SourceInventory::read(&path).unwrap().has_http);
        assert!(SourceInventory::read_current(&path).is_err());
        std::fs::write(&path, format!("kind_v11{suffix}")).unwrap();
        assert!(SourceInventory::read(&path).unwrap().has_architecture);
        assert!(SourceInventory::read_current(&path).is_err());
        std::fs::write(&path, format!("kind_v12{suffix}")).unwrap();
        assert!(SourceInventory::read_current(&path).is_err());
        std::fs::write(&path, format!("kind_v13{suffix}")).unwrap();
        let current = SourceInventory::read_current(&path).unwrap();
        assert!(current.has_http && current.has_flow && current.has_architecture);
        assert!(
            current.has_framework
                && current.has_portable_lambdas
                && current.has_lambda_correlations
        );
        std::fs::write(&path, format!("kind_v14{suffix}")).unwrap();
        assert!(SourceInventory::read(&path).is_err());
        assert!(SourceInventory::read_current(&path).is_err());
    }
}
