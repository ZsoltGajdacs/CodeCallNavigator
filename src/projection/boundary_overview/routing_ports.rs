//! Route portals are ordered by the opposite area's position along each side.
use super::{Port, Rect, Side, Topology};

pub(super) struct Endpoints {
    pub(super) exit: [Port; 4],
    pub(super) entry: [Port; 4],
}

impl Endpoints {
    pub(super) fn port(&self, incoming: bool, side: Side) -> Port {
        let ports = if incoming { self.entry } else { self.exit };
        ports[side.index()]
    }
}

#[derive(Clone, Copy)]
struct Connection {
    crossing: usize,
    neighbor: usize,
    incoming: bool,
}

pub(super) fn locate(topology: &Topology, areas: &[Rect]) -> Vec<Endpoints> {
    let mut by_area = vec![Vec::new(); areas.len()];
    for (index, crossing) in topology.crossings.iter().enumerate() {
        by_area[crossing.from].push(Connection {
            crossing: index,
            neighbor: crossing.to,
            incoming: false,
        });
        by_area[crossing.to].push(Connection {
            crossing: index,
            neighbor: crossing.from,
            incoming: true,
        });
    }
    let mut fractions = vec![[[0.0; 4]; 2]; topology.crossings.len()];
    for connections in &mut by_area {
        for (side_index, side) in Side::ALL.into_iter().enumerate() {
            let tangent = 1 - side.axis();
            connections.sort_unstable_by(|a, b| {
                areas[a.neighbor]
                    .middle(tangent)
                    .total_cmp(&areas[b.neighbor].middle(tangent))
                    .then_with(|| (a.crossing, a.incoming).cmp(&(b.crossing, b.incoming)))
            });
            let divisor = (connections.len() + 1) as f32;
            for (slot, connection) in connections.iter().enumerate() {
                let fraction = 0.15 + 0.70 * (slot + 1) as f32 / divisor;
                fractions[connection.crossing][usize::from(connection.incoming)][side_index] =
                    fraction;
            }
        }
    }
    topology
        .crossings
        .iter()
        .zip(fractions)
        .map(|(crossing, [exit, entry])| Endpoints {
            exit: portals(areas[crossing.from], exit),
            entry: portals(areas[crossing.to], entry),
        })
        .collect()
}

fn portals(area: Rect, fractions: [f32; 4]) -> [Port; 4] {
    std::array::from_fn(|index| Port::new(Side::ALL[index], area, fractions[index]))
}
