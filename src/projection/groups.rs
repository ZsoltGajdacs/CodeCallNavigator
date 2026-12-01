//! Stable grouping identities, independent of aggregation and geometry.
use super::GroupKind;
use codecallnavigator::{model::Node, search::ClassIdentity};
use std::path::{Path, PathBuf};

pub(super) struct Group {
    pub key: String,
    pub label: String,
    pub kind: GroupKind,
}

impl Group {
    fn new(parts: &[&str], label: String, kind: GroupKind) -> Self {
        Self {
            key: key(parts),
            label,
            kind,
        }
    }
}

fn key(parts: &[&str]) -> String {
    serde_json::to_string(parts).expect("string arrays serialize")
}

pub(crate) fn class_key(identity: &ClassIdentity) -> String {
    key(&[
        "class",
        &identity.build,
        &identity.project,
        &identity.container,
    ])
}

pub(super) fn relative_file(node: &Node) -> PathBuf {
    let build = Path::new(&node.build);
    let file_target = build
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "sln" | "slnx" | "csproj" | "json"
            )
        });
    let root = if file_target && !node.language.eq_ignore_ascii_case("java") {
        build.parent().unwrap_or(build)
    } else {
        build
    };
    let file = Path::new(&node.file);
    file.strip_prefix(root).unwrap_or(file).to_path_buf()
}

pub(super) fn groups(node: &Node) -> [Group; 2] {
    [
        Group::new(
            &["project", &node.build, &node.project],
            node.project.clone(),
            GroupKind::Project,
        ),
        Group {
            key: class_key(&ClassIdentity::from_node(node)),
            label: node.container.clone(),
            kind: GroupKind::Class,
        },
    ]
}

pub(super) fn find(node: &Node, key: &str) -> Option<Group> {
    groups(node).into_iter().find(|group| group.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_class_identity_preserves_saved_group_keys() {
        let identity = ClassIdentity {
            build: "build/\"a\"".into(),
            project: "project".into(),
            container: "app.Outer$Inner".into(),
        };
        assert_eq!(
            class_key(&identity),
            serde_json::to_string(&["class", "build/\"a\"", "project", "app.Outer$Inner"]).unwrap()
        );
    }
}
