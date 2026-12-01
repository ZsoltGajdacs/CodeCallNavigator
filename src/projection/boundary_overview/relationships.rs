//! Connector endpoints and adjacency for the filtered Overview projection.
use super::GraphView;
use std::collections::VecDeque;

#[derive(Debug, Default)]
pub(crate) struct Index {
    endpoints: Vec<[usize; 2]>,
    incident: Vec<Vec<usize>>,
}

pub(crate) struct Reached {
    pub(crate) nodes: Vec<bool>,
    pub(crate) edges: Vec<bool>,
}

impl Index {
    pub(super) fn new(view: &GraphView) -> Self {
        Self::from_endpoints(
            view.nodes.len(),
            view.edges.iter().map(|edge| [edge.from, edge.to]),
        )
    }

    fn from_endpoints(nodes: usize, endpoints: impl IntoIterator<Item = [usize; 2]>) -> Self {
        let mut incident = vec![Vec::new(); nodes];
        let endpoints = endpoints
            .into_iter()
            .enumerate()
            .map(|(edge, [from, to])| {
                incident[from].push(edge);
                if to != from {
                    incident[to].push(edge);
                }
                [from, to]
            })
            .collect();
        Self {
            endpoints,
            incident,
        }
    }

    pub(super) fn endpoints(&self) -> &[[usize; 2]] {
        &self.endpoints
    }

    pub(super) fn incident(&self, node: usize) -> &[usize] {
        &self.incident[node]
    }

    pub(crate) fn trace_members(&self, members: &[usize], depth: Option<u32>) -> Reached {
        let limit = depth.map_or(usize::MAX, |depth| depth as usize);
        let mut reached = Reached {
            nodes: vec![false; self.incident.len()],
            edges: vec![false; self.endpoints.len()],
        };
        let mut queue: VecDeque<_> = members
            .iter()
            .map(|&node| {
                reached.nodes[node] = true;
                (node, 0)
            })
            .collect();
        // The queue is ordered by hop count, so no remaining card can
        // contribute another edge after reaching the limit.
        while let Some((node, hops)) = queue.pop_front().filter(|&(_, hops)| hops < limit) {
            for &edge in self.incident(node) {
                if std::mem::replace(&mut reached.edges[edge], true) {
                    continue;
                }
                let [from, to] = self.endpoints[edge];
                let next = if node == from { to } else { from };
                if !std::mem::replace(&mut reached.nodes[next], true) {
                    queue.push_back((next, hops + 1));
                }
            }
        }
        reached
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_trace_follows_both_directions_and_counts_hops_from_any_member() {
        // 0 and 1 are members. 5 and 6 form a separate component.
        let index =
            Index::from_endpoints(8, [[0, 1], [1, 2], [3, 0], [2, 3], [2, 4], [5, 6], [4, 7]]);
        let selected = |depth| {
            index
                .trace_members(&[0, 1], depth)
                .edges
                .into_iter()
                .enumerate()
                .filter_map(|(edge, traced)| traced.then_some(edge))
                .collect::<Vec<_>>()
        };
        assert_eq!(selected(Some(1)), [0, 1, 2]);
        assert_eq!(selected(Some(2)), [0, 1, 2, 3, 4]);
        assert_eq!(selected(None), [0, 1, 2, 3, 4, 6]);
        assert_eq!(
            index.trace_members(&[0, 1], Some(2)).nodes,
            [true, true, true, true, true, false, false, false]
        );
    }
}
