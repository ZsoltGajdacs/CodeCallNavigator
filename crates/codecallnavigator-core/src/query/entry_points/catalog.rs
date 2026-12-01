use super::{
    EntryPointCatalog, EntryPointClass, EntryPointDescriptor, EntryPointEdge, EntryPointKind,
    EntryPointRow,
};
use crate::{
    entry_points::{http_route_names, recognized_symbols},
    graph::{Direction, Filter, GraphIndex},
    model::Node,
    search::ClassIdentity,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_PREVIEW_CLASSES: usize = 12;
const MAX_PREVIEW_EDGES_PER_CLASS: usize = 4;

pub(super) struct Catalog<'a> {
    graph: &'a GraphIndex,
    routes: BTreeMap<&'a str, BTreeSet<String>>,
    symbols: BTreeSet<&'a str>,
    starts: BTreeSet<&'a str>,
}

impl<'a> Catalog<'a> {
    pub(super) fn new(graph: &'a GraphIndex) -> Self {
        let routes = http_route_names(&graph.data);
        let mut symbols = recognized_symbols(&graph.data).collect::<BTreeSet<_>>();
        symbols.extend(routes.keys().copied());
        let starts = graph
            .data
            .entry_points
            .iter()
            .flat_map(|points| points.application_starts.iter().map(String::as_str))
            .collect();
        Self {
            graph,
            routes,
            symbols,
            starts,
        }
    }

    fn node(&self, symbol: &str) -> Option<&Node> {
        let index = self.graph.node_index(symbol)?;
        Some(&self.graph.data.nodes[index as usize])
    }

    pub(super) fn descriptor(&self, symbol: &str) -> Option<EntryPointDescriptor> {
        if !self.symbols.contains(symbol) {
            return None;
        }
        let node = self.node(symbol)?;
        let routes = self
            .routes
            .get(symbol)
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        let handler = if node.container.is_empty() {
            node.label.clone()
        } else {
            format!("{}.{}", node.container, node.label)
        };
        let (kind, name) = if !routes.is_empty() {
            (EntryPointKind::Http, routes.join(", "))
        } else if self.starts.contains(symbol) {
            (EntryPointKind::ApplicationStart, handler.clone())
        } else {
            (EntryPointKind::Framework, handler.clone())
        };
        Some(EntryPointDescriptor {
            symbol: symbol.into(),
            name,
            handler,
            kind,
            routes,
        })
    }

    pub(super) fn metadata_available(&self) -> bool {
        self.graph.data.entry_points.is_some() || !self.routes.is_empty()
    }

    pub(super) fn entries(&self, filter: &Filter) -> Vec<EntryPointDescriptor> {
        self.symbols
            .iter()
            .filter_map(|symbol| {
                let node = self.node(symbol)?;
                if !filter.accepts_node(node) {
                    return None;
                }
                self.descriptor(symbol)
            })
            .collect()
    }

    pub(super) fn page(&self, offset: usize, limit: usize, filter: &Filter) -> EntryPointCatalog {
        let mut entries = self.entries(filter);
        entries.sort_unstable_by(|a, b| (&a.name, &a.symbol).cmp(&(&b.name, &b.symbol)));
        let total_rows = entries.len();
        let more = total_rows.saturating_sub(offset) > limit;
        let rows = entries
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|entry| self.row(entry, filter))
            .collect();
        EntryPointCatalog {
            metadata_available: self.metadata_available(),
            rows,
            total_rows,
            more,
        }
    }

    fn row(&self, entry: EntryPointDescriptor, filter: &Filter) -> EntryPointRow {
        let root = self
            .graph
            .node_index(&entry.symbol)
            .expect("catalog entry resolves to its method");
        let mut class_edges = BTreeMap::<ClassIdentity, Vec<u32>>::new();
        for index in self.graph.incident_edges(root, Direction::Outgoing, filter) {
            let edge = &self.graph.data.edges[index as usize];
            class_edges
                .entry(ClassIdentity::from_node(
                    &self.graph.data.nodes[edge.to as usize],
                ))
                .or_default()
                .push(index);
        }
        let omitted_classes = class_edges.len().saturating_sub(MAX_PREVIEW_CLASSES);
        let total_edges: usize = class_edges.values().map(Vec::len).sum();
        let classes = class_edges
            .into_iter()
            .take(MAX_PREVIEW_CLASSES)
            .map(|(identity, edges)| {
                let edges = edges
                    .into_iter()
                    .take(MAX_PREVIEW_EDGES_PER_CLASS)
                    .map(|id| EntryPointEdge::from_graph(self.graph, id))
                    .collect();
                EntryPointClass { identity, edges }
            })
            .collect::<Vec<_>>();
        let omitted_edges =
            total_edges - classes.iter().map(|class| class.edges.len()).sum::<usize>();
        EntryPointRow {
            entry,
            classes,
            omitted_classes,
            omitted_edges,
        }
    }
}
