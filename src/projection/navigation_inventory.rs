//! Presentation identities prepared with a snapshot, keeping adoption off graph scans.
use super::{FocusTarget, groups};
use codecallnavigator::graph::GraphIndex;
use std::collections::HashSet;

pub(crate) struct NavigationInventory {
    files: HashSet<String>,
    groups: HashSet<String>,
}

impl NavigationInventory {
    pub fn new(graph: &GraphIndex) -> Self {
        let mut inventory = Self {
            files: HashSet::new(),
            groups: HashSet::new(),
        };
        for node in &graph.data.nodes {
            inventory
                .files
                .insert(crate::source_path::identity(&node.file));
            inventory
                .groups
                .extend(groups::groups(node).into_iter().map(|group| group.key));
        }
        inventory
    }

    pub fn group(&self, key: &str) -> bool {
        self.groups.contains(key)
    }

    pub fn focus(&self, graph: &GraphIndex, target: &FocusTarget) -> bool {
        match target {
            FocusTarget::Method(identity) => graph.node_index(identity).is_some(),
            FocusTarget::FileClasses(path) => self.files.contains(path),
            FocusTarget::Group(key)
            | FocusTarget::GroupChildren(key)
            | FocusTarget::ClassMethods(key) => self.group(key),
        }
    }
}
