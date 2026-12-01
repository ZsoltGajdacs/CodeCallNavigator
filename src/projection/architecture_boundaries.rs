//! Project engine-classified architecture groups onto connection cards.
use super::{
    GraphView,
    boundaries::BoundaryBox,
    boundary_overview::LayoutKind,
    connection_cards::{ClassCards, Connectors},
};
use anyhow::{Result, ensure};
use codecallnavigator::{
    architecture::style::{
        Assessment, Candidate, Connection, ConnectionKind, Group, Report, Style,
    },
    graph::{Filter, GraphIndex},
    model::{RelationshipClassification, RelationshipKind, TargetResolution},
    search::ClassIdentity,
};
use std::collections::{HashMap, HashSet, VecDeque};

const AUTO_NOTICE: &str = "Auto requires a saved analysis of exactly one selected build source.";

#[derive(Clone, Debug)]
pub(crate) struct Summary {
    pub auto_available: bool,
    pub styles_available: bool,
    pub selected: Option<Style>,
    pub message: String,
    pub details: Vec<String>,
}

impl Summary {
    pub(crate) fn unavailable() -> Self {
        Self {
            auto_available: false,
            styles_available: false,
            selected: None,
            message: "Architecture styles require a compatible CLI. Showing call boundaries."
                .into(),
            details: Vec::new(),
        }
    }

    pub(crate) fn from_report(report: &Report) -> Self {
        Self::from_evidence(report, &report.evidence)
    }

    fn from_evidence(report: &Report, evidence: &[Connection]) -> Self {
        let show_auto_notice = !report.auto_available && report.selected.is_some();
        let details = report
            .candidates
            .iter()
            .flat_map(candidate_details)
            .chain(report.gaps.iter().cloned())
            .chain(show_auto_notice.then(|| AUTO_NOTICE.to_owned()))
            .chain(evidence.iter().map(connection_detail))
            .collect();
        Self {
            auto_available: report.auto_available,
            styles_available: true,
            selected: report.selected,
            message: report_message(report),
            details,
        }
    }

    pub(crate) fn for_group(
        report: &Report,
        group: Option<&Group>,
        evidence: &[Connection],
    ) -> Self {
        let mut summary = Self::from_evidence(report, &[]);
        if let Some(group) = group {
            summary.details.extend(
                group
                    .roles
                    .iter()
                    .map(|role| format!("{} · {}", role.class.container, role.role)),
            );
        }
        summary
            .details
            .extend(evidence.iter().map(connection_detail));
        summary
    }
}

fn report_message(report: &Report) -> String {
    match (report.auto_available, report.message.is_empty()) {
        (false, true) => AUTO_NOTICE.into(),
        (false, false) if report.selected.is_some() => {
            format!("{} {AUTO_NOTICE}", report.message)
        }
        _ => report.message.clone(),
    }
}

fn candidate_detail(candidate: &Candidate) -> String {
    let signature = candidate
        .auto_assessment
        .as_ref()
        .map(|auto| auto.signature_complete);
    let detail = match (
        candidate.style,
        candidate.distinguishing_evidence,
        signature,
    ) {
        (Style::BuildModules, true, _) => "Multiple recorded build modules",
        (Style::BuildModules, false, _) => {
            "Requires at least two recorded production build modules for Auto"
        }
        (_, _, Some(true)) => "Signature established",
        (_, _, Some(false)) => "Signature incomplete",
        (_, _, None) => return explicit_candidate_detail(candidate),
    };
    format!("{} · {detail}", candidate.style.label())
}

fn explicit_candidate_detail(candidate: &Candidate) -> String {
    format!(
        "{} · {:.1}% · {} supporting · {} conflicting · {} unclassified",
        candidate.style.label(),
        f64::from(candidate.score) / 100.0,
        candidate.supporting,
        candidate.conflicting,
        candidate.unclassified
    )
}

fn candidate_details(candidate: &Candidate) -> impl Iterator<Item = String> + '_ {
    std::iter::once(candidate_detail(candidate)).chain(candidate.auto_assessment.iter().flat_map(
        |assessment| {
            let coverage = (assessment.total_entries > 0).then(|| {
                format!(
                    "Entry coverage · {} of {}",
                    assessment.covered_entries, assessment.total_entries
                )
            });
            coverage
                .into_iter()
                .chain(assessment.qualification.iter().cloned())
                .chain(
                    assessment
                        .observations
                        .iter()
                        .map(|fact| format!("Observed · {fact}")),
                )
                .chain(
                    assessment
                        .violations
                        .iter()
                        .map(|fact| format!("Conflict · {fact}")),
                )
                .chain(
                    assessment
                        .missing
                        .iter()
                        .map(|fact| format!("Missing · {fact}")),
                )
        },
    ))
}

fn connection_detail(connection: &Connection) -> String {
    let assessment = match connection.assessment {
        Assessment::Supporting => "Supports",
        Assessment::Conflicting => "Conflicts",
        Assessment::Unclassified => "Unclassified",
    };
    let kind = match connection.kind {
        ConnectionKind::Call => "call",
        ConnectionKind::Implementation => "implementation",
        ConnectionKind::TypeDependency => "type dependency",
    };
    let provenance = connection
        .provenance
        .iter()
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if provenance.is_empty() {
        format!(
            "{assessment} · {} → {} · {kind} · {}",
            connection.from.container, connection.to.container, connection.reason
        )
    } else {
        format!(
            "{assessment} · {} → {} · {kind} · {} · {provenance}",
            connection.from.container, connection.to.container, connection.reason
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DisplayKind {
    Overview,
    Focus,
    Preview,
}

pub(crate) struct Display<'a> {
    pub depth: Option<u32>,
    pub filter: &'a Filter,
    pub style: Style,
    pub kind: DisplayKind,
}

pub(crate) fn project(
    graph: &GraphIndex,
    groups: &[Group],
    evidence: &[Connection],
    display: Display<'_>,
) -> Result<GraphView> {
    let overview = display.kind == DisplayKind::Overview;
    let modules = display.style == Style::BuildModules;
    let mut canvas = Canvas {
        view: GraphView {
            focus_valid: true,
            horizontal: true,
            pages: 1,
            connection_overview: overview,
            boundary_overview: overview.then(Default::default),
            ..Default::default()
        },
        classes: ClassCards::default(),
        visible: HashSet::new(),
        owned: groups.iter().flat_map(|group| &group.members).collect(),
        include_outside: !(modules && display.kind == DisplayKind::Preview),
    };
    let links = ClassLinks::new(graph);
    let depth_index = display
        .depth
        .map(|_| links.call_adjacency(modules.then_some(display.filter)));
    for group in groups {
        let eligible = match display.depth.zip(depth_index.as_ref()) {
            Some((depth, index)) => index.within_depth(group, depth),
            None => group.members.iter().collect(),
        };
        canvas.place_group(group, eligible, overview)?;
    }
    if !canvas.view.boundary_boxes.is_empty()
        && let Some(overview) = canvas.view.boundary_overview.as_mut()
    {
        overview.layout = LayoutKind::for_style(display.style);
    }
    canvas.view.edges = links.project_links(&mut canvas, evidence, &display);
    super::within_class::collect(&mut canvas.view);
    Ok(canvas.view)
}

struct Canvas<'a> {
    view: GraphView,
    classes: ClassCards,
    visible: HashSet<&'a ClassIdentity>,
    owned: HashSet<&'a ClassIdentity>,
    include_outside: bool,
}

impl<'a> Canvas<'a> {
    fn place_group(
        &mut self,
        group: &Group,
        eligible: Vec<&'a ClassIdentity>,
        overview: bool,
    ) -> Result<()> {
        let mut members = Vec::with_capacity(eligible.len());
        let roles: HashMap<_, _> = group
            .roles
            .iter()
            .map(|role| (&role.class, role.role.as_str()))
            .collect();
        for identity in eligible {
            ensure!(
                self.visible.insert(identity),
                "Architecture groups repeated a class"
            );
            let index = self.classes.insert(&mut self.view, identity, None);
            let node = &mut self.view.nodes[index];
            node.architecture_entry = group.entries.contains(identity);
            // This is the CLI report's role, distinct from a graph ingress.
            node.architecture_feature_entry = roles
                .get(identity)
                .is_some_and(|role| *role == "Feature entry");
            match (node.architecture_entry, roles.get(identity)) {
                (true, Some(role)) => node.detail = format!("Entry · {role}"),
                (true, None) => node.detail = "Entry".into(),
                (false, Some(role)) => node.detail = (*role).into(),
                (false, None) => {}
            }
            let opens_group =
                node.architecture_entry || (group.entries.is_empty() && members.is_empty());
            node.architecture_group = (overview && opens_group).then(|| group.id.clone());
            members.push(index);
        }
        if !members.is_empty() {
            self.view.boundary_boxes.push(BoundaryBox::group(
                group.id.clone(),
                group.label.clone(),
                members,
            ));
        }
        Ok(())
    }

    fn contains_link(&self, from: &ClassIdentity, to: &ClassIdentity) -> bool {
        let in_view = |class| self.visible.contains(class);
        if !self.include_outside {
            return in_view(from) && in_view(to);
        }
        let hidden = |class| self.owned.contains(class) && !in_view(class);
        (in_view(from) || in_view(to)) && !hidden(from) && !hidden(to)
    }

    fn endpoints(&mut self, from: &ClassIdentity, to: &ClassIdentity) -> (usize, usize) {
        let [from, to] = [from, to].map(|id| self.classes.insert(&mut self.view, id, None));
        (from, to)
    }
}

struct ClassLinks<'a> {
    graph: &'a GraphIndex,
    identities: Vec<ClassIdentity>,
}

impl<'a> ClassLinks<'a> {
    fn new(graph: &'a GraphIndex) -> Self {
        let identities = graph
            .data
            .nodes
            .iter()
            .map(ClassIdentity::from_node)
            .collect();
        Self { graph, identities }
    }

    fn call_adjacency(&self, code_filter: Option<&Filter>) -> CallAdjacency<'_> {
        let mut outgoing = HashMap::<_, HashSet<_>>::new();
        let eligible = |id: u32| {
            let node = &self.graph.data.nodes[id as usize];
            code_filter.map_or_else(|| !node.is_test, |filter| filter.accepts_node(node))
        };
        let calls = self
            .graph
            .data
            .edges
            .iter()
            .enumerate()
            .filter(|(index, _)| {
                self.graph.classification(*index as u32).kind == RelationshipKind::Call
            });
        for (_, edge) in calls.filter(|(_, edge)| eligible(edge.from) && eligible(edge.to)) {
            outgoing
                .entry(&self.identities[edge.from as usize])
                .or_default()
                .insert(&self.identities[edge.to as usize]);
        }
        CallAdjacency(outgoing)
    }

    fn project_links(
        &self,
        canvas: &mut Canvas<'_>,
        evidence: &[Connection],
        display: &Display<'_>,
    ) -> Vec<super::ViewEdge> {
        let filter = display.filter;
        let mut connectors = Connectors::default();
        for (index, edge) in self.graph.data.edges.iter().enumerate() {
            let from = &self.identities[edge.from as usize];
            let to = &self.identities[edge.to as usize];
            if canvas.contains_link(from, to) && self.graph.accepts_edge(index as u32, filter) {
                let endpoints = canvas.endpoints(from, to);
                connectors.add_snapshot(self.graph, index as u32, endpoints);
            }
        }
        add_type_links(canvas, &mut connectors, evidence, display);
        connectors.finish()
    }
}

fn add_type_links(
    canvas: &mut Canvas<'_>,
    connectors: &mut Connectors,
    evidence: &[Connection],
    display: &Display<'_>,
) {
    if !display
        .filter
        .accepts_classification(TYPE_LINK_CLASSIFICATION)
    {
        return;
    }
    let modules = display.style == Style::BuildModules;
    let supplemental = evidence
        .iter()
        .filter(|item| item.kind != ConnectionKind::Call)
        .filter(|item| !modules || item.resolutions.is_empty());
    for item in supplemental {
        if canvas.contains_link(&item.from, &item.to) {
            let endpoints = canvas.endpoints(&item.from, &item.to);
            connectors.add(endpoints, TYPE_LINK_CLASSIFICATION, 1);
        }
    }
}

struct CallAdjacency<'a>(HashMap<&'a ClassIdentity, HashSet<&'a ClassIdentity>>);

impl CallAdjacency<'_> {
    fn within_depth<'g>(&self, group: &'g Group, depth: u32) -> Vec<&'g ClassIdentity> {
        if group.entries.is_empty() {
            return group.members.iter().collect();
        }
        let owned: HashSet<_> = group.members.iter().collect();
        let seeds = group
            .entries
            .iter()
            .filter_map(|entry| owned.get(entry).copied());
        let mut reached: HashSet<_> = seeds.clone().collect();
        let mut frontier: VecDeque<_> = seeds.map(|entry| (entry, 0)).collect();
        while let Some((class, level)) = frontier.pop_front() {
            if level >= depth {
                continue;
            }
            let neighbors = self
                .0
                .get(class)
                .into_iter()
                .flatten()
                .filter_map(|neighbor| owned.get(*neighbor).copied());
            frontier.extend(
                neighbors
                    .filter(|member| reached.insert(*member))
                    .map(|member| (member, level + 1)),
            );
        }
        group
            .members
            .iter()
            .filter(|member| reached.contains(member))
            .collect()
    }
}

pub(crate) const TYPE_LINK_CLASSIFICATION: RelationshipClassification =
    RelationshipClassification {
        kind: RelationshipKind::Other,
        resolution: TargetResolution::Direct,
    };
