//! Textbook placement of feature boundaries around the entry-to-member flow.
use super::{
    LayoutKind, Rect, check_cancel,
    placement::{GUTTER, Gaps, MARGIN},
    placement_rows::{RowLayout, measure},
    topology::{Area, Topology},
};
use crate::projection::ViewNode;
use anyhow::Result;
use std::{
    collections::{BTreeMap, HashMap, VecDeque, hash_map::Entry},
    sync::atomic::AtomicBool,
};

const CARDS_PER_ROW: usize = 4;

pub(super) struct Slice<'a> {
    pub(super) nodes: &'a [ViewNode],
    pub(super) members: &'a [usize],
    pub(super) calls: &'a [(usize, usize)],
}

impl Slice<'_> {
    pub(super) fn pack(&self, cards: &mut [Rect], cancel: &AtomicBool) -> Result<[f32; 2]> {
        let ranks = self.ranks(cancel)?;
        let mut rows = Vec::new();
        for mut members in ranks.into_values() {
            check_cancel(cancel)?;
            members.sort_unstable_by_key(|&member| &self.nodes[member].key);
            rows.extend(
                members
                    .chunks(CARDS_PER_ROW)
                    .map(|row| measure(row, cards, GUTTER)),
            );
        }
        let width = rows.iter().map(|row| row.size[0]).fold(0.0, f32::max);
        let layout = RowLayout {
            width,
            start: [GUTTER, LayoutKind::VerticalSlice.member_header()],
            column_gap: GUTTER,
            row_gap: GUTTER,
        };
        let height = layout.place(cards, &rows, cancel)?;
        Ok([width + 2.0 * GUTTER, height])
    }

    fn ranks(&self, cancel: &AtomicBool) -> Result<BTreeMap<usize, Vec<usize>>> {
        let entries = self
            .members
            .iter()
            .copied()
            .filter(|&member| self.nodes[member].architecture_feature_entry);
        let mut visited: HashMap<_, _> = entries.map(|member| (member, 0)).collect();
        if visited.is_empty() {
            visited.extend(
                self.members
                    .iter()
                    .copied()
                    .filter(|&member| self.nodes[member].architecture_entry)
                    .map(|member| (member, 0)),
            );
        }
        let mut frontier: VecDeque<_> = visited.keys().copied().collect();
        let mut outgoing = HashMap::<_, Vec<_>>::new();
        for &(from, to) in self.calls {
            check_cancel(cancel)?;
            outgoing.entry(from).or_default().push(to);
        }
        while let Some(from) = frontier.pop_front() {
            check_cancel(cancel)?;
            let rank = visited[&from] + 1;
            for &to in outgoing.get(&from).into_iter().flatten() {
                if let Entry::Vacant(unseen) = visited.entry(to) {
                    unseen.insert(rank);
                    frontier.push_back(to);
                }
            }
        }
        let mut ranks = BTreeMap::<_, Vec<_>>::new();
        for &member in self.members {
            let rank = visited.get(&member).copied().unwrap_or(usize::MAX);
            ranks.entry(rank).or_default().push(member);
        }
        Ok(ranks)
    }
}

pub(super) fn arrange(
    mut areas: Vec<Rect>,
    topology: &Topology,
    cancel: &AtomicBool,
) -> Result<Vec<Rect>> {
    let [above, slices, below] = sections(topology, cancel)?;
    let gaps = Gaps::for_areas(&areas);
    let slice_row = measure(&slices, &areas, gaps.column);
    let width = areas
        .iter()
        .map(|area| area.size[0])
        .fold(slice_row.size[0], f32::max);

    let layout = RowLayout {
        width,
        start: [MARGIN; 2],
        column_gap: gaps.column,
        row_gap: gaps.row,
    };
    let mut rows = layout.wrap(&above, &areas, cancel)?;
    if !slices.is_empty() {
        rows.push(slice_row);
    }
    rows.extend(layout.wrap(&below, &areas, cancel)?);
    layout.place(&mut areas, &rows, cancel)?;
    Ok(areas)
}

#[derive(Clone, Copy, Default)]
struct OutsideCalls {
    into_slice: bool,
    from_slice: bool,
}

fn outside_calls(topology: &Topology, cancel: &AtomicBool) -> Result<Vec<OutsideCalls>> {
    let mut calls = vec![OutsideCalls::default(); topology.areas.len()];
    for crossing in topology.crossings.iter().filter(|link| link.direct) {
        check_cancel(cancel)?;
        match [topology.areas[crossing.from], topology.areas[crossing.to]] {
            [Area::Class(_), Area::Boundary(_)] => calls[crossing.from].into_slice = true,
            [Area::Boundary(_), Area::Class(_)] => calls[crossing.to].from_slice = true,
            _ => {}
        }
    }
    Ok(calls)
}

fn sections(topology: &Topology, cancel: &AtomicBool) -> Result<[Vec<usize>; 3]> {
    let calls = outside_calls(topology, cancel)?;
    let mut above = Vec::new();
    let mut slices = Vec::new();
    let mut below = Vec::new();
    for (area, (&kind, calls)) in topology.areas.iter().zip(calls).enumerate() {
        check_cancel(cancel)?;
        match kind {
            Area::Boundary(_) => slices.push(area),
            Area::Class(_) if calls.into_slice && !calls.from_slice => above.push(area),
            Area::Class(_) => below.push(area),
        }
    }
    Ok([above, slices, below])
}
