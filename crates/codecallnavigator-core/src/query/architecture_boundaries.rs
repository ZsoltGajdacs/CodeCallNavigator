//! Generation-owned architecture results and bounded inspection.
use super::{Error, Result, operations::encode};
use crate::architecture::style::{Connection, Group, Report};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

pub const MAX_ARCHITECTURE_DETAIL: usize = 200;
const OVERVIEW_EVIDENCE: usize = 50;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ArchitectureBoundarySelection {
    Overview,
    Detail {
        group: String,
        offset: usize,
        limit: usize,
    },
    Evidence {
        offset: usize,
        limit: usize,
    },
}

#[derive(Serialize)]
struct Overview<'a> {
    ruleset_version: u32,
    selected: Option<crate::architecture::style::Style>,
    candidates: &'a [crate::architecture::style::Candidate],
    groups: &'a [Group],
    evidence: &'a [Connection],
    gaps: &'a [String],
    message: &'a str,
    auto_available: bool,
    total_evidence: usize,
}

#[derive(Serialize)]
struct EvidencePage {
    evidence: Vec<Connection>,
    total_evidence: usize,
    more: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ArchitectureBoundaryDetail {
    pub group: Option<Group>,
    pub evidence: Vec<Connection>,
    pub total_members: usize,
    pub total_evidence: usize,
    pub more: bool,
}

pub fn architecture_boundary_result(
    report: &Report,
    selection: &ArchitectureBoundarySelection,
) -> Result<Value> {
    match selection {
        ArchitectureBoundarySelection::Overview => {
            let total_evidence = report.evidence.len();
            encode(&Overview {
                ruleset_version: report.ruleset_version,
                selected: report.selected,
                candidates: &report.candidates,
                groups: &report.groups,
                evidence: &report.evidence[..total_evidence.min(OVERVIEW_EVIDENCE)],
                gaps: &report.gaps,
                message: &report.message,
                auto_available: report.auto_available,
                total_evidence,
            })
        }
        ArchitectureBoundarySelection::Detail {
            group,
            offset,
            limit,
        } => {
            validate_limit(*limit)?;
            encode(&detail(report, group, *offset, *limit))
        }
        ArchitectureBoundarySelection::Evidence { offset, limit } => {
            validate_limit(*limit)?;
            let total_evidence = report.evidence.len();
            encode(&EvidencePage {
                evidence: report
                    .evidence
                    .iter()
                    .skip(*offset)
                    .take(*limit)
                    .cloned()
                    .collect(),
                total_evidence,
                more: offset.saturating_add(*limit) < total_evidence,
            })
        }
    }
}

fn validate_limit(limit: usize) -> Result<()> {
    if !(1..=MAX_ARCHITECTURE_DETAIL).contains(&limit) {
        return Err(Error::new(
            "invalid_request",
            format!("Architecture detail limit must be 1..={MAX_ARCHITECTURE_DETAIL}"),
        ));
    }
    Ok(())
}

fn detail(report: &Report, id: &str, offset: usize, limit: usize) -> ArchitectureBoundaryDetail {
    let Some(group) = report.groups.iter().find(|group| group.id == id) else {
        return ArchitectureBoundaryDetail {
            group: None,
            evidence: Vec::new(),
            total_members: 0,
            total_evidence: 0,
            more: false,
        };
    };
    let total_members = group.members.len();
    let members: BTreeSet<_> = group.members.iter().collect();
    let mut total_evidence = 0;
    let mut evidence = Vec::new();
    for connection in &report.evidence {
        if members.contains(&connection.from) || members.contains(&connection.to) {
            if total_evidence >= offset && evidence.len() < limit {
                evidence.push(connection.clone());
            }
            total_evidence += 1;
        }
    }
    let visible_members: Vec<_> = group
        .members
        .iter()
        .skip(offset)
        .take(limit)
        .cloned()
        .collect();
    let visible: BTreeSet<_> = visible_members.iter().collect();
    let roles = group
        .roles
        .iter()
        .filter(|role| visible.contains(&role.class))
        .cloned()
        .collect();
    ArchitectureBoundaryDetail {
        group: Some(Group {
            id: group.id.clone(),
            label: group.label.clone(),
            members: visible_members,
            entries: group.entries.clone(),
            roles,
        }),
        evidence,
        total_members,
        total_evidence,
        more: offset.saturating_add(limit) < total_members.max(total_evidence),
    }
}
