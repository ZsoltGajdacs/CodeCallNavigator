use super::{ConnectionKind, Group, MemberRole, Style, evidence::Evidence};
use crate::search::ClassIdentity;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(super) struct Placement {
    pub owner: Vec<String>,
    pub label: String,
    pub role: Option<&'static str>,
}

pub(super) type Placements = BTreeMap<ClassIdentity, Placement>;

pub(super) fn collect(style: Style, facts: &Evidence, placements: &Placements) -> Vec<Group> {
    let mut groups = BTreeMap::new();
    let mut entries = BTreeSet::new();
    for link in facts
        .connections
        .keys()
        .filter(|link| link.kind == ConnectionKind::Call)
    {
        let Some(target) = placements.get(&link.to) else {
            continue;
        };
        if placements
            .get(&link.from)
            .is_none_or(|source| source.owner != target.owner)
        {
            entries.insert(&link.to);
        }
    }
    for (class, placement) in placements {
        let group = groups.entry(&placement.owner).or_insert_with(|| Group {
            id: serde_json::to_string(&(style, &placement.owner)).expect("serializable group key"),
            label: placement.label.clone(),
            members: Vec::new(),
            entries: Vec::new(),
            roles: Vec::new(),
        });
        group.members.push(class.clone());
        if let Some(role) = placement.role {
            group.roles.push(MemberRole {
                class: class.clone(),
                role: role.into(),
            });
        }
        if facts.classes[class].entry || entries.contains(class) {
            group.entries.push(class.clone());
        }
    }
    groups.into_values().collect()
}
