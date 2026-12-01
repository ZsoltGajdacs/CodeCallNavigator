//! Resolve one presentation level for a focused neighborhood before traversal.
use super::{
    FocusTarget, GroupKind,
    groups::{self, Group},
};
use codecallnavigator::{graph::GraphIndex, model::Node};

#[derive(Clone, Copy)]
pub(super) enum PresentationLevel {
    Project,
    Class,
    Method,
}

impl PresentationLevel {
    fn of(group: &Group) -> Self {
        match group.kind {
            GroupKind::Project => Self::Project,
            GroupKind::Class => Self::Class,
        }
    }

    pub(super) fn representative(self, node: &Node) -> Option<Group> {
        let kind = match self {
            Self::Method => return None,
            Self::Project => GroupKind::Project,
            Self::Class => GroupKind::Class,
        };
        groups::groups(node)
            .into_iter()
            .find(|group| group.kind == kind)
    }

    fn children(self) -> Self {
        match self {
            Self::Project => Self::Class,
            Self::Class | Self::Method => Self::Method,
        }
    }
}

pub(super) struct FocusProjection {
    pub level: PresentationLevel,
    pub members: Vec<u32>,
}

impl FocusProjection {
    pub(super) fn resolve(graph: &GraphIndex, nodes: &[u32], target: &FocusTarget) -> Option<Self> {
        if let FocusTarget::FileClasses(path) = target {
            let members: Vec<_> = nodes
                .iter()
                .copied()
                .filter(|&index| {
                    crate::source_path::identity(&graph.data.nodes[index as usize].file) == *path
                })
                .collect();
            return (!members.is_empty()).then_some(Self {
                level: PresentationLevel::Class,
                members,
            });
        }
        if let FocusTarget::Method(identity) = target {
            let member = nodes
                .iter()
                .copied()
                .find(|&index| graph.data.nodes[index as usize].id == *identity)?;
            return Some(Self {
                level: PresentationLevel::Method,
                members: vec![member],
            });
        }
        let (FocusTarget::Group(key)
        | FocusTarget::GroupChildren(key)
        | FocusTarget::ClassMethods(key)) = target
        else {
            unreachable!("method focus resolved above")
        };
        let matches: Vec<_> = nodes
            .iter()
            .filter_map(|&index| {
                groups::find(&graph.data.nodes[index as usize], key).map(|group| (index, group))
            })
            .collect();
        let mut level = PresentationLevel::of(&matches.first()?.1);
        let members: Vec<_> = matches.into_iter().map(|(index, _)| index).collect();
        match target {
            FocusTarget::ClassMethods(_) => level = PresentationLevel::Method,
            FocusTarget::GroupChildren(_) => level = level.children(),
            _ => {}
        }
        Some(Self { level, members })
    }
}
