//! Place relative class cards and positioned areas on the overview canvas.
use super::{
    LayoutKind, Rect, check_cancel,
    placement_areas::AreaPlacer,
    placement_functional_core as functional_core, placement_members,
    placement_vertical_slice as vertical_slice,
    routing::{Score, Trunk, refine_routes, route_area_trunks, score_trunks},
    topology::{Area, Topology, direct_call},
};
use crate::projection::{GraphView, card_metrics};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

pub(super) const GUTTER: f32 = 24.0;
const MIN_COLUMN_GAP: f32 = 168.0;
const MAX_COLUMN_GAP: f32 = 440.0;
pub(super) const MARGIN: f32 = 48.0;

pub(super) struct Placement {
    pub(super) layout: LayoutKind,
    pub(super) cards: Vec<Rect>,
    pub(super) areas: Vec<Rect>,
    pub(super) trunks: Vec<Trunk>,
    #[cfg(test)]
    pub(super) crossing_counts: [Option<usize>; 2],
    pub(super) size: [f32; 2],
}

impl Placement {
    #[cfg(test)]
    pub(super) fn connection_driven(
        view: &GraphView,
        topology: &Topology,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let layout = LayoutKind::Adaptive;
        let packed = PackedAreas::new(view, topology, layout, cancel)?;
        let areas = super::call_map_layout::arrange(&packed.areas, topology, cancel)?;
        let trunks = super::routing::prototype::trunks(topology, &areas, cancel)?;
        Ok(Self::finish(
            packed.cards,
            topology,
            Chosen {
                areas,
                trunks,
                score: None,
                initial_crossings: None,
            },
            layout,
        ))
    }

    pub(super) fn new(
        view: &GraphView,
        topology: &Topology,
        layout: LayoutKind,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let packed = PackedAreas::new(view, topology, layout, cancel)?;
        let chosen = match layout {
            LayoutKind::Adaptive | LayoutKind::CallMap => {
                choose_free(&packed.areas, topology, layout, cancel)?
            }
            LayoutKind::VerticalSlice => Chosen::fixed(
                vertical_slice::arrange(packed.areas, topology, cancel)?,
                topology,
                layout,
                cancel,
            )?,
            LayoutKind::FunctionalCoreImperativeShell => Chosen::fixed(
                functional_core::arrange(packed.areas, topology, view, cancel)?,
                topology,
                layout,
                cancel,
            )?,
        };
        Ok(Self::finish(packed.cards, topology, chosen, layout))
    }

    pub(super) fn summaries(
        endpoints: &[Rect],
        topology: &Topology,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let layout = LayoutKind::CallMap;
        let areas = free_placer(endpoints, topology, layout, cancel)?.arrange(1.0, false)?;
        let chosen = Chosen {
            areas,
            trunks: Vec::new(),
            score: None,
            #[cfg(test)]
            initial_crossings: None,
        };
        Ok(Self::finish(Vec::new(), topology, chosen, layout))
    }

    fn finish(
        mut cards: Vec<Rect>,
        topology: &Topology,
        mut chosen: Chosen,
        layout: LayoutKind,
    ) -> Self {
        chosen.pad_exterior();
        for (card, &owner) in cards.iter_mut().zip(&topology.owners) {
            let origin = chosen.areas[owner].origin;
            card.origin[0] += origin[0];
            card.origin[1] += origin[1];
        }
        Self {
            layout,
            cards,
            size: canvas_size(&chosen.areas, &chosen.trunks),
            #[cfg(test)]
            crossing_counts: [
                chosen.initial_crossings,
                chosen.score.map(|score| score.intersections()),
            ],
            areas: chosen.areas,
            trunks: chosen.trunks,
        }
    }

    pub(super) fn apply(self, view: &mut GraphView, topology: &Topology) {
        view.size = self.size;
        for (node, rect) in view.nodes.iter_mut().zip(self.cards) {
            node.position = rect.origin;
            node.size = rect.size;
        }
        for (&area, rect) in topology.areas.iter().zip(self.areas) {
            apply_area(view, area, rect);
        }
    }
}

pub(super) fn apply_area(view: &mut GraphView, area: Area, rect: Rect) {
    match area {
        Area::Boundary(index) => {
            view.boundary_boxes[index].position = rect.origin;
            view.boundary_boxes[index].size = rect.size;
        }
        Area::Class(index) => {
            view.nodes[index].position = rect.origin;
            view.nodes[index].size = rect.size;
        }
    }
}

struct Chosen {
    areas: Vec<Rect>,
    trunks: Vec<Trunk>,
    score: Option<Score>,
    #[cfg(test)]
    initial_crossings: Option<usize>,
}

fn choose_free(
    packed: &[Rect],
    topology: &Topology,
    layout: LayoutKind,
    cancel: &AtomicBool,
) -> Result<Chosen> {
    let placer = free_placer(packed, topology, layout, cancel)?;
    let mut chosen = Chosen::route(placer.arrange(1.0, false)?, topology, layout, cancel)?;
    if chosen.score.is_none() || topology.crossings.is_empty() {
        return Ok(chosen);
    }

    // Keep the adaptive baseline even when optional work becomes too costly.
    let work = packed.len().saturating_mul(topology.crossings.len());
    for (height_scale, reverse) in placement_trials(work) {
        let alternate = placer.arrange(height_scale, reverse)?;
        let trunks = route_area_trunks(topology, &alternate, layout, cancel)?;
        chosen.consider(Some(alternate), trunks, topology);
    }
    chosen.refine(topology, cancel)?;
    Ok(chosen)
}

fn free_placer<'a>(
    packed: &'a [Rect],
    topology: &Topology,
    layout: LayoutKind,
    cancel: &'a AtomicBool,
) -> Result<AreaPlacer<'a>> {
    let mut placer = AreaPlacer::new(packed, Gaps::for_areas(packed), topology, cancel)?;
    if layout == LayoutKind::CallMap {
        placer.prioritize_boundaries(topology);
    }
    Ok(placer)
}

fn placement_trials(work: usize) -> impl Iterator<Item = (f32, bool)> {
    // Try taller fans and the opposite sweep when the first graph placement
    // creates long detours. Bound the number of full routing passes.
    [(1.0, true), (1.65, false), (1.65, true)]
        .into_iter()
        .take(40_000usize.checked_div(work).unwrap_or(0))
}

impl Chosen {
    fn fixed(
        areas: Vec<Rect>,
        topology: &Topology,
        layout: LayoutKind,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let mut chosen = Self::route(areas, topology, layout, cancel)?;
        if chosen.score.is_some() && !topology.crossings.is_empty() {
            chosen.refine(topology, cancel)?;
        }
        Ok(chosen)
    }

    fn route(
        areas: Vec<Rect>,
        topology: &Topology,
        layout: LayoutKind,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let trunks = route_area_trunks(topology, &areas, layout, cancel)?;
        let score = score_trunks(&trunks, topology);
        Ok(Self {
            areas,
            trunks,
            score,
            #[cfg(test)]
            initial_crossings: score.map(|score| score.intersections()),
        })
    }

    fn refine(&mut self, topology: &Topology, cancel: &AtomicBool) -> Result<()> {
        let trunks = refine_routes(topology, &self.areas, &self.trunks, cancel)?;
        self.consider(None, trunks, topology);
        Ok(())
    }

    fn pad_exterior(&mut self) {
        let shift = std::array::from_fn::<_, 2, _>(|axis| {
            let minimum = self
                .trunks
                .iter()
                .flat_map(|trunk| trunk.vertices.iter().map(|point| point[axis]))
                .fold(MARGIN, f32::min);
            MARGIN - minimum
        });
        for area in &mut self.areas {
            area.origin = std::array::from_fn(|axis| area.origin[axis] + shift[axis]);
        }
        for point in self.trunks.iter_mut().flat_map(|trunk| &mut trunk.vertices) {
            *point = std::array::from_fn(|axis| point[axis] + shift[axis]);
        }
    }

    fn consider(&mut self, areas: Option<Vec<Rect>>, trunks: Vec<Trunk>, topology: &Topology) {
        let Some(score) = score_trunks(&trunks, topology) else {
            return;
        };
        if self.score.is_some_and(|best| !score.compare(best).is_lt()) {
            return;
        }
        if let Some(areas) = areas {
            self.areas = areas;
        }
        self.trunks = trunks;
        self.score = Some(score);
    }
}

fn canvas_size(areas: &[Rect], trunks: &[Trunk]) -> [f32; 2] {
    let extent = |axis| {
        areas
            .iter()
            .map(|area| area.end(axis))
            .chain(
                trunks
                    .iter()
                    .flat_map(|trunk| trunk.vertices.iter().map(|point| point[axis])),
            )
            .fold(MARGIN, f32::max)
            + MARGIN
    };
    [extent(0).max(400.0), extent(1).max(300.0)]
}

struct PackedAreas {
    cards: Vec<Rect>,
    areas: Vec<Rect>,
}

impl PackedAreas {
    fn new(
        view: &GraphView,
        topology: &Topology,
        layout: LayoutKind,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let mut cards: Vec<_> = view
            .nodes
            .iter()
            .map(|node| Rect {
                origin: [0.0; 2],
                size: [
                    node.size[0].max(card_metrics::WIDTH),
                    node.size[1].max(card_metrics::HEIGHT),
                ],
            })
            .collect();
        let areas = AreaPacking {
            view,
            topology,
            layout,
        }
        .pack(&mut cards, cancel)?;
        Ok(Self { cards, areas })
    }
}

struct AreaPacking<'a> {
    view: &'a GraphView,
    topology: &'a Topology,
    layout: LayoutKind,
}

impl AreaPacking<'_> {
    fn pack(&self, cards: &mut [Rect], cancel: &AtomicBool) -> Result<Vec<Rect>> {
        let topology = self.topology;
        let mut internal = vec![Vec::new(); topology.areas.len()];
        for edge in self.view.edges.iter().filter(|edge| direct_call(edge)) {
            check_cancel(cancel)?;
            let owner = topology.owners[edge.from];
            if owner == topology.owners[edge.to] {
                internal[owner].push((edge.from, edge.to));
            }
        }
        topology
            .areas
            .iter()
            .zip(&topology.members)
            .zip(internal)
            .map(|((area, members), edges)| {
                check_cancel(cancel)?;
                let size = match (area, self.layout) {
                    (Area::Boundary(_), LayoutKind::VerticalSlice) => vertical_slice::Slice {
                        nodes: &self.view.nodes,
                        members,
                        calls: &edges,
                    }
                    .pack(cards, cancel)?,
                    (Area::Boundary(_), _) => {
                        placement_members::pack(cards, members, &edges, cancel)?
                    }
                    (Area::Class(node), _) => cards[*node].size,
                };
                Ok(Rect {
                    origin: [0.0; 2],
                    size,
                })
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
pub(super) struct Gaps {
    pub(super) column: f32,
    pub(super) row: f32,
}

impl Gaps {
    pub(super) fn for_areas(areas: &[Rect]) -> Self {
        let widest = areas.iter().map(|area| area.size[0]).fold(0.0, f32::max);
        // Open wider corridors at Fit while keeping the vertical expansion
        // modest so the zoom level remains readable.
        let column = (widest / 12.0).clamp(MIN_COLUMN_GAP, MAX_COLUMN_GAP);
        let row = (column * 0.46).clamp(64.0, 184.0);
        Self { column, row }
    }
}
