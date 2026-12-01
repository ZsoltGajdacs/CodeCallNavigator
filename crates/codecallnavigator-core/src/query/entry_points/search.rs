//! Rank entry names and method-level witnesses for reachable class names.
use super::{
    EntryPointDescriptor, EntryPointSearch, EntryPointSearchHit, EntryPointWitness,
    MAX_ENTRY_POINT_DEPTH, catalog::Catalog,
};
use crate::{
    entry_points::reverse::{ReverseWalk, Visit},
    graph::{Direction, Filter, GraphIndex},
    model::TargetResolution,
    search::{ClassIdentity, class_name, rank},
};
use std::collections::{BTreeMap, HashSet};

const MAX_VISITED_EDGES: usize = 100_000;
const MAX_EDGES_PER_TARGET: usize = 2048;

pub(super) struct Request<'a> {
    pub text: &'a str,
    pub offset: usize,
    pub limit: usize,
    pub filter: &'a Filter,
}

pub(super) fn page(
    graph: &GraphIndex,
    catalog: &Catalog<'_>,
    request: Request<'_>,
) -> EntryPointSearch {
    let Request {
        text,
        offset,
        limit,
        filter,
    } = request;
    let text = text.trim().to_lowercase();
    let mut page = EntryPointSearch {
        metadata_available: catalog.metadata_available(),
        hits: Vec::new(),
        more: false,
        complete: true,
    };
    if text.is_empty() {
        return page;
    }
    let entries = catalog.entries(filter);
    if entries.is_empty() {
        return page;
    }
    let roots = entries
        .iter()
        .filter_map(|entry| graph.node_index(&entry.symbol))
        .collect::<HashSet<_>>();
    let mut search = Witnesses::new(graph, filter, roots);
    search.find(&text);
    let mut hits = entries
        .into_iter()
        .filter_map(|entry| {
            let witness = search.matches.remove(&graph.node_index(&entry.symbol)?);
            let ranking = entry_rank(graph, &entry, &text)
                .or_else(|| witness.as_ref().map(|witness| witness.rank + 3))?;
            let hit = EntryPointSearchHit {
                entry,
                witness: witness.map(|witness| witness.path),
            };
            Some((ranking, hit))
        })
        .collect::<Vec<_>>();
    hits.sort_unstable_by(|(a_rank, a), (b_rank, b)| {
        (a_rank, &a.entry.name, &a.entry.symbol).cmp(&(b_rank, &b.entry.name, &b.entry.symbol))
    });
    page.more = hits.len().saturating_sub(offset) > limit;
    page.complete = search.complete;
    page.hits = hits
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(_, hit)| hit)
        .collect();
    page
}

fn entry_rank(graph: &GraphIndex, entry: &EntryPointDescriptor, text: &str) -> Option<u8> {
    let method = &graph.data.nodes[graph.node_index(&entry.symbol)? as usize];
    let names = [
        entry.name.as_str(),
        entry.handler.as_str(),
        method.label.as_str(),
    ]
    .into_iter()
    .chain(entry.routes.iter().map(String::as_str))
    .map(str::to_lowercase)
    .collect::<Vec<_>>();
    rank(&names, text)
}

struct Target {
    rank: u8,
    class: ClassIdentity,
    node: usize,
}

struct RankedWitness {
    rank: u8,
    path: EntryPointWitness,
}

impl RankedWitness {
    fn preferable_to(&self, old: &Self) -> bool {
        self.path.certainty > old.path.certainty
            || (self.path.certainty == old.path.certainty
                && (
                    self.rank,
                    self.path.truncated,
                    self.path.symbols.len(),
                    &self.path.class,
                    &self.path.symbols,
                ) < (
                    old.rank,
                    old.path.truncated,
                    old.path.symbols.len(),
                    &old.path.class,
                    &old.path.symbols,
                ))
    }
}

struct Witnesses<'a> {
    graph: &'a GraphIndex,
    filter: &'a Filter,
    roots: HashSet<u32>,
    matches: BTreeMap<u32, RankedWitness>,
    remaining: usize,
    complete: bool,
}

impl<'a> Witnesses<'a> {
    fn new(graph: &'a GraphIndex, filter: &'a Filter, roots: HashSet<u32>) -> Self {
        Self {
            graph,
            filter,
            roots,
            matches: BTreeMap::new(),
            remaining: MAX_VISITED_EDGES,
            complete: true,
        }
    }

    fn find(&mut self, text: &str) {
        let mut targets = self
            .graph
            .data
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(index, node)| {
                if node.container.is_empty() || !self.filter.accepts_node(node) {
                    return None;
                }
                let ranking = rank(
                    &[
                        class_name(node).to_lowercase(),
                        node.container.to_lowercase(),
                    ],
                    text,
                )?;
                Some(Target {
                    rank: ranking,
                    class: ClassIdentity::from_node(node),
                    node: index,
                })
            })
            .collect::<Vec<_>>();
        targets.sort_unstable_by(|a, b| {
            let id = |target: &Target| self.graph.data.nodes[target.node].id.as_str();
            (a.rank, &a.class, id(a)).cmp(&(b.rank, &b.class, id(b)))
        });
        for target in &targets {
            if self.remaining == 0 {
                self.complete = false;
                break;
            }
            self.trace(target);
        }
    }

    fn trace(&mut self, target: &Target) {
        let mut walk = ReverseWalk::new(target.node, true);
        let mut budget = self.remaining.min(MAX_EDGES_PER_TARGET);
        while let Some(visit) = walk.next() {
            let node = visit.node as u32;
            self.record(target, &walk, visit);
            let mut edges = self
                .graph
                .incident_edges(node, Direction::Incoming, self.filter);
            self.complete &= edges.len() <= budget;
            edges.sort_unstable_by_key(|&index| {
                let edge = &self.graph.data.edges[index as usize];
                (
                    &self.graph.data.nodes[edge.from as usize].id,
                    edge.certainty.as_str(),
                    index,
                )
            });
            let used = edges.len().min(budget);
            walk.enqueue(
                visit,
                edges[..used].iter().map(|&edge| {
                    let relation = &self.graph.data.edges[edge as usize];
                    (
                        relation.from as usize,
                        self.graph.classification(edge).resolution != TargetResolution::Direct,
                    )
                }),
            );
            budget -= used;
            self.remaining -= used;
        }
    }

    fn record(&mut self, target: &Target, walk: &ReverseWalk, visit: Visit) {
        let node = visit.node as u32;
        if self.roots.contains(&node) {
            let mut path = walk.path(visit);
            let symbols = path
                .by_ref()
                .take(MAX_ENTRY_POINT_DEPTH as usize + 1)
                .map(|id| self.graph.data.nodes[id].id.clone())
                .collect();
            let truncated = path.next().is_some();
            self.complete &= !truncated;
            let witness = RankedWitness {
                rank: target.rank,
                path: EntryPointWitness {
                    class: target.class.clone(),
                    symbols,
                    certainty: visit.certainty,
                    truncated,
                },
            };
            if self
                .matches
                .get(&node)
                .is_none_or(|old| witness.preferable_to(old))
            {
                self.matches.insert(node, witness);
            }
        }
    }
}
