//! Supplement the production Cargo graph with declarations enabled only by cfg(test).
use codecallnavigator_core::model::GraphData;
use std::collections::{HashMap, HashSet};

pub(crate) fn merge(production: &mut GraphData, tests: GraphData) {
    let mut indices: HashMap<_, _> = production
        .nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.clone(), index as u32))
        .collect();
    let mut test_only = HashSet::new();
    let mut mapped = Vec::with_capacity(tests.nodes.len());
    for (old, mut node) in tests.nodes.into_iter().enumerate() {
        let index = *indices.entry(node.id.clone()).or_insert_with(|| {
            test_only.insert(old as u32);
            node.is_test = true;
            let index = production.nodes.len() as u32;
            production.nodes.push(node);
            index
        });
        mapped.push(index);
    }

    for mut edge in tests
        .edges
        .into_iter()
        .filter(|edge| test_only.contains(&edge.from))
    {
        edge.from = mapped[edge.from as usize];
        edge.to = mapped[edge.to as usize];
        production.edges.push(edge);
    }
    if let (Some(production_files), Some(test_files)) =
        (&mut production.architecture, tests.architecture)
    {
        let present: HashSet<_> = production_files
            .files
            .iter()
            .map(|file| (file.build.clone(), file.project.clone(), file.file.clone()))
            .collect();
        production_files
            .files
            .extend(test_files.files.into_iter().filter_map(|mut file| {
                if present.contains(&(file.build.clone(), file.project.clone(), file.file.clone()))
                {
                    return None;
                }
                file.is_test = true;
                Some(file)
            }));
    }

    if let (Some(production_flows), Some(test_flows)) =
        (&mut production.flow_inventory, tests.flow_inventory)
    {
        let symbols: HashSet<_> = test_only
            .into_iter()
            .map(|index| {
                production.nodes[mapped[index as usize] as usize]
                    .id
                    .as_str()
            })
            .collect();
        production_flows.functions.extend(
            test_flows
                .functions
                .into_iter()
                .filter(|flow| symbols.contains(flow.symbol.as_str())),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codecallnavigator_core::model::{Edge, Node};

    #[test]
    fn supplements_only_test_declarations_and_rekeys_their_edges() {
        let node = |id: &str| Node {
            id: id.into(),
            ..Node::default()
        };
        let edge = |from, to| Edge {
            from,
            to,
            kind: "call".into(),
            certainty: "direct".into(),
            provenance: String::new(),
            count: 1,
            evidence: vec![],
        };
        let mut production = GraphData {
            nodes: vec![node("main")],
            ..GraphData::default()
        };
        let tests = GraphData {
            nodes: vec![node("test_helper"), node("main")],
            edges: vec![edge(0, 1), edge(1, 0)],
            ..GraphData::default()
        };

        merge(&mut production, tests);

        assert_eq!(production.nodes[0].id, "main");
        assert!(!production.nodes[0].is_test);
        assert_eq!(production.nodes[1].id, "test_helper");
        assert!(production.nodes[1].is_test);
        assert_eq!(production.edges.len(), 1);
        assert_eq!((production.edges[0].from, production.edges[0].to), (1, 0));
    }
}
