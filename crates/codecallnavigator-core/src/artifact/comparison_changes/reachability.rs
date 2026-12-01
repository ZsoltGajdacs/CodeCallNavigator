use super::{Certainty, EntryPoint, stable_id};
use crate::{
    artifact::callers,
    entry_points::{self, reverse::ReverseWalk},
    model::GraphData,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_VISITED_EDGES_PER_SYMBOL: usize = 2048;
const MAX_VISITED_EDGES_PER_SIDE: usize = 100_000;

pub(super) type Matches = BTreeMap<String, (String, Certainty)>;

pub(super) struct Search<'a> {
    graph: &'a GraphData,
    incoming: Vec<Vec<usize>>,
    entries: BTreeMap<&'a str, String>,
    cache: BTreeMap<usize, Matches>,
    remaining: usize,
    pub complete: bool,
}

impl<'a> Search<'a> {
    pub fn new(graph: &'a GraphData) -> Self {
        let mut entries = BTreeMap::new();
        let labels: BTreeMap<_, _> = graph
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), &node.label))
            .collect();
        let mut routes = entry_points::http_route_names(graph);
        for symbol in entry_points::recognized_symbols(graph) {
            if let Some(label) = labels.get(symbol) {
                entries.insert(
                    symbol,
                    routes
                        .remove(symbol)
                        .map(|names| names.into_iter().collect::<Vec<_>>().join(", "))
                        .unwrap_or_else(|| (*label).clone()),
                );
            }
        }
        Self {
            graph,
            incoming: callers::incoming(graph),
            entries,
            cache: BTreeMap::new(),
            remaining: MAX_VISITED_EDGES_PER_SIDE,
            complete: graph.entry_points.is_some() || graph.nodes.is_empty(),
        }
    }

    pub fn extend(&mut self, matches: &mut Matches, target: usize) {
        if self.entries.is_empty() {
            return;
        }
        if !self.cache.contains_key(&target) {
            let found = self.trace(target);
            self.cache.insert(target, found);
        }
        for (id, (name, certainty)) in &self.cache[&target] {
            matches
                .entry(id.clone())
                .and_modify(|(_, existing)| *existing = (*existing).max(*certainty))
                .or_insert_with(|| (name.clone(), *certainty));
        }
    }

    fn trace(&mut self, target: usize) -> Matches {
        let mut frontier = ReverseWalk::new(target, false);
        let mut result = Matches::new();
        let mut budget = self.remaining.min(MAX_VISITED_EDGES_PER_SYMBOL);
        while let Some(visit) = frontier.next() {
            let index = visit.node;
            let node = &self.graph.nodes[index];
            if let Some(name) = self.entries.get(node.id.as_str()) {
                result.insert(node.id.clone(), (name.clone(), visit.certainty));
            }
            let incoming = &self.incoming[index];
            if incoming.len() > budget {
                self.complete = false;
            }
            let used = incoming.len().min(budget);
            frontier.enqueue(
                visit,
                incoming[..used].iter().map(|&index| {
                    let edge = &self.graph.edges[index];
                    (edge.from as usize, callers::possible(edge))
                }),
            );
            budget -= used;
            self.remaining -= used;
        }
        result
    }
}

pub(super) fn combine(before: &Matches, after: &Matches) -> Vec<EntryPoint> {
    let symbols: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let mut entries: Vec<_> = symbols
        .into_iter()
        .map(|symbol| {
            let old = before.get(symbol);
            let new = after.get(symbol);
            EntryPoint {
                id: stable_id("entry", &[symbol]),
                name: new
                    .or(old)
                    .expect("the union contains this symbol")
                    .0
                    .clone(),
                before: old.map(|(_, certainty)| *certainty),
                after: new.map(|(_, certainty)| *certainty),
            }
        })
        .collect();
    entries.sort_by(|left, right| (&left.name, &left.id).cmp(&(&right.name, &right.id)));
    entries
}

pub(super) fn routes(
    before: Option<&mut Search<'_>>,
    before_members: impl IntoIterator<Item = usize>,
    after: Option<&mut Search<'_>>,
    after_members: impl IntoIterator<Item = usize>,
) -> Vec<EntryPoint> {
    fn collect(
        search: Option<&mut Search<'_>>,
        members: impl IntoIterator<Item = usize>,
    ) -> Matches {
        let mut matches = Matches::new();
        if let Some(search) = search {
            for member in members {
                search.extend(&mut matches, member);
            }
        }
        matches
    }
    combine(
        &collect(before, before_members),
        &collect(after, after_members),
    )
}
