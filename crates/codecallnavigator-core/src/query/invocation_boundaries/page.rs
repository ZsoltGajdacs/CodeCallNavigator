//! Bound paged region responses while retaining their gateway and crossing relationships.
use super::{
    EntryPointEdge, InvocationBoundaryCatalog, InvocationBoundaryEdge,
    InvocationBoundaryNeighborhood, InvocationBoundaryRegion, InvocationBoundaryWithinClass,
    depth::members_within_depth,
    detection::{Region, discover},
    relationships::{ClassIndex, ClassRelationship},
};
use crate::{
    graph::{Filter, GraphIndex},
    model::RelationshipClassification,
    search::ClassIdentity,
};
use std::collections::{BTreeMap, BTreeSet};

const PREVIEW_MEMBERS: usize = 12;
const PREVIEW_EDGES: usize = 96;
const DETAIL_EDGES: usize = 600;

pub(super) struct PageLimits {
    offset: usize,
    members: usize,
    edges: usize,
    depth: Option<u32>,
}

impl PageLimits {
    pub(super) fn detail(offset: usize, members: usize, depth: Option<u32>) -> Self {
        Self {
            offset,
            members,
            edges: DETAIL_EDGES,
            depth,
        }
    }
}

const PREVIEW: PageLimits = PageLimits {
    offset: 0,
    members: PREVIEW_MEMBERS,
    edges: PREVIEW_EDGES,
    depth: None,
};

struct MemberPage {
    members: Vec<usize>,
    more: bool,
    edge_limit: usize,
}

impl MemberPage {
    fn new(gateway: usize, eligible: &[usize], limits: PageLimits) -> Self {
        let members = std::iter::once(gateway)
            .chain(
                eligible
                    .iter()
                    .copied()
                    .filter(|&class| class != gateway)
                    .skip(limits.offset)
                    .take(limits.members),
            )
            .collect();
        Self {
            members,
            more: (eligible.len() - 1).saturating_sub(limits.offset) > limits.members,
            edge_limit: limits.edges,
        }
    }
}

pub(super) fn catalog(
    graph: &GraphIndex,
    filter: &Filter,
    offset: usize,
    limit: usize,
) -> InvocationBoundaryCatalog {
    let (calls, regions) = discover(graph);
    let links = PageRelationships::new(graph, &calls.classes, filter);
    InvocationBoundaryCatalog {
        total_regions: regions.len(),
        more: regions.len().saturating_sub(offset) > limit,
        regions: regions
            .iter()
            .skip(offset)
            .take(limit)
            .map(|region| {
                let page = MemberPage::new(region.gateway, &region.members, PREVIEW);
                links.region_page(region, page)
            })
            .collect(),
    }
}

pub(super) fn detail_page(
    graph: &GraphIndex,
    filter: &Filter,
    gateway: &ClassIdentity,
    limits: PageLimits,
) -> InvocationBoundaryNeighborhood {
    let (calls, regions) = discover(graph);
    let Some(region) = regions
        .iter()
        .find(|region| &calls.classes.identities[region.gateway] == gateway)
    else {
        return InvocationBoundaryNeighborhood::default();
    };
    let within_depth = limits
        .depth
        .map(|depth| members_within_depth(&calls, region, depth));
    let eligible = within_depth.as_deref().unwrap_or(&region.members);
    let page = MemberPage::new(region.gateway, eligible, limits);
    let links = PageRelationships::new(graph, &calls.classes, filter);
    InvocationBoundaryNeighborhood {
        region: Some(links.region_page(region, page)),
        eligible_members: eligible.len(),
    }
}

struct PageRelationships<'a> {
    graph: &'a GraphIndex,
    classes: &'a ClassIndex,
    incident: Vec<Vec<ClassRelationship>>,
    within_class: Vec<BTreeMap<RelationshipClassification, u64>>,
}

impl<'a> PageRelationships<'a> {
    fn new(graph: &'a GraphIndex, classes: &'a ClassIndex, filter: &Filter) -> Self {
        let mut incident = vec![Vec::new(); classes.identities.len()];
        let mut within_class = vec![BTreeMap::new(); classes.identities.len()];
        for link in classes.relationships(graph, filter) {
            if link.source == link.target {
                let count = graph.data.edges[link.relationship as usize].count;
                let classification = graph.classification(link.relationship);
                *within_class[link.source].entry(classification).or_default() += u64::from(count);
            } else {
                incident[link.source].push(link);
                incident[link.target].push(link);
            }
        }
        Self {
            graph,
            classes,
            incident,
            within_class,
        }
    }

    fn region_page(&self, region: &Region, page: MemberPage) -> InvocationBoundaryRegion {
        let (visible, total_edges) = self.page_edges(region, &page.members);
        let identity = |index: usize| self.classes.identities[index].clone();
        let edges: Vec<_> = visible
            .into_iter()
            .take(page.edge_limit)
            .map(|link| InvocationBoundaryEdge {
                from_class: identity(link.source),
                to_class: identity(link.target),
                relationship: EntryPointEdge::from_graph(self.graph, link.relationship),
            })
            .collect();
        InvocationBoundaryRegion {
            gateway: identity(region.gateway),
            omitted_members: region.members.len() - page.members.len(),
            within_class_edges: self.within_class_edges(&page.members),
            members: page.members.into_iter().map(identity).collect(),
            omitted_edges: total_edges - edges.len(),
            total_members: region.members.len(),
            more: page.more,
            edges,
        }
    }

    fn within_class_edges(&self, members: &[usize]) -> Vec<InvocationBoundaryWithinClass> {
        members
            .iter()
            .flat_map(|&member| {
                self.within_class[member]
                    .iter()
                    .map(
                        move |(&classification, &count)| InvocationBoundaryWithinClass {
                            class: self.classes.identities[member].clone(),
                            classification,
                            count,
                        },
                    )
            })
            .collect()
    }

    fn page_edges(&self, region: &Region, members: &[usize]) -> (Vec<ClassRelationship>, usize) {
        let shown: BTreeSet<_> = members.iter().copied().collect();
        let visible = |class| shown.contains(&class) || !region.contains(class);
        let mut total = 0;
        let mut edges: Vec<_> = self
            .region_edges(region)
            .inspect(|_| total += 1)
            .filter(|link| visible(link.source) && visible(link.target))
            .collect();
        edges.sort_unstable_by_key(|link| edge_order(region, *link));
        (edges, total)
    }

    fn region_edges<'b>(
        &'b self,
        region: &'b Region,
    ) -> impl Iterator<Item = ClassRelationship> + 'b {
        region.members.iter().copied().flat_map(move |member| {
            // Count internal links at their source and crossing links at their only member.
            self.incident[member]
                .iter()
                .copied()
                .filter(move |link| member == link.source || !region.contains(link.source))
        })
    }
}

fn edge_order(region: &Region, link: ClassRelationship) -> (u8, usize, usize, u32) {
    let kind = match (region.contains(link.source), region.contains(link.target)) {
        (false, true) => 0,
        (true, false) => 1,
        _ => 2,
    };
    (kind, link.source, link.target, link.relationship)
}
