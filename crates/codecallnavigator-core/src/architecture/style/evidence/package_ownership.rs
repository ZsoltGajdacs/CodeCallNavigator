use super::{ClassFacts, Evidence, namespace_path};
use crate::{architecture::FileFacts, model::Visibility, search::ClassIdentity};
use std::collections::{BTreeMap, BTreeSet};

impl Evidence {
    pub(super) fn collect_package_annotations(&mut self, files: &[FileFacts]) {
        let packages = PackageAnnotations::collect(files);
        for (identity, metadata) in &mut self.classes {
            packages.apply(identity, metadata);
        }
    }
}

#[derive(Default)]
struct PackageAnnotations<'a> {
    modules: BTreeMap<(&'a str, &'a str, Vec<String>), BTreeSet<bool>>,
    interfaces: BTreeSet<(&'a str, &'a str, Vec<String>)>,
}

impl<'a> PackageAnnotations<'a> {
    fn collect(files: &'a [FileFacts]) -> Self {
        let mut annotations = Self::default();
        for file in files.iter().filter(|file| !file.is_test) {
            let [namespace] = file.namespaces.as_slice() else {
                continue;
            };
            for annotation in &file.package_annotations {
                match annotation.as_str() {
                    "org.springframework.modulith.ApplicationModule" => {
                        annotations
                            .modules
                            .entry(package_key(file, namespace))
                            .or_default()
                            .extend(file.application_module_open);
                    }
                    "org.springframework.modulith.NamedInterface" => {
                        annotations.interfaces.insert(package_key(file, namespace));
                    }
                    _ => {}
                }
            }
        }
        annotations
    }

    fn apply(&self, class: &ClassIdentity, metadata: &mut ClassFacts) {
        let scope = (class.build.as_str(), class.project.as_str());
        metadata.named_interface =
            self.interfaces
                .contains(&(scope.0, scope.1, metadata.namespace.clone()));
        for length in (1..=metadata.namespace.len()).rev() {
            let prefix = metadata.namespace[..length].to_vec();
            if let Some(modes) = self.modules.get(&(scope.0, scope.1, prefix.clone())) {
                metadata.module_open =
                    (modes.len() == 1).then(|| *modes.first().expect("one mode"));
                metadata.exposed_module_api = metadata.declaration_visibility
                    == Some(Visibility::Public)
                    && (metadata.named_interface || metadata.namespace == prefix);
                metadata.module = Some(prefix);
                break;
            }
        }
    }
}

fn package_key<'a>(file: &'a FileFacts, namespace: &str) -> (&'a str, &'a str, Vec<String>) {
    (&file.build, &file.project, namespace_path(namespace))
}
