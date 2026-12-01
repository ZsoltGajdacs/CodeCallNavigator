//! Median sweeps provide vertical preferences; the final positions stay continuous.
use super::{AtomicBool, BTreeMap, Dependencies, Rect, Result, check_cancel};

const ORDER_SWEEPS: usize = 4;

pub(super) struct VerticalOrder<'a> {
    dependencies: &'a Dependencies,
    areas: &'a [Rect],
    bands: Vec<Vec<usize>>,
    centers: BTreeMap<usize, f32>,
    gap: f32,
    span: f32,
}

impl<'a> VerticalOrder<'a> {
    pub(super) fn new(
        dependencies: &'a Dependencies,
        areas: &'a [Rect],
        gap: f32,
        component: &[usize],
    ) -> Self {
        let mut by_rank = BTreeMap::<_, Vec<_>>::new();
        for &area in component {
            by_rank
                .entry(dependencies.ranks[area])
                .or_default()
                .push(area);
        }
        let footprint = component
            .iter()
            .map(|&area| {
                let [w, h] = areas[area].size;
                (w + gap) * (h + gap)
            })
            .sum::<f32>();
        Self {
            dependencies,
            areas,
            bands: by_rank.into_values().collect(),
            centers: BTreeMap::new(),
            gap,
            span: footprint.sqrt(),
        }
    }

    pub(super) fn center(&self, area: usize) -> f32 {
        self.centers[&area]
    }

    pub(super) fn centers(&self) -> &BTreeMap<usize, f32> {
        &self.centers
    }

    pub(super) fn rank_order(&self) -> Vec<usize> {
        self.bands.iter().flatten().copied().collect()
    }

    pub(super) fn arrange(
        &mut self,
        scale: f32,
        reverse_first: bool,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let span = self.span * scale;
        for band in &self.bands {
            self.centers
                .extend(spread(band, self.areas, self.gap, span));
        }
        for pass in 0..ORDER_SWEEPS {
            let reverse = pass.is_multiple_of(2) == reverse_first;
            for index in 0..self.bands.len() {
                check_cancel(cancel)?;
                let index = if reverse {
                    self.bands.len() - 1 - index
                } else {
                    index
                };
                self.sweep(index, span, reverse);
            }
        }
        Ok(())
    }

    fn sweep(&mut self, index: usize, span: f32, reverse: bool) {
        let mut desired = self.bands[index]
            .iter()
            .map(|&area| (area, self.desired(area, reverse)))
            .collect::<Vec<_>>();
        desired.sort_unstable_by(|a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| self.centers[&a.0].total_cmp(&self.centers[&b.0]))
                .then(a.0.cmp(&b.0))
        });

        let band = &mut self.bands[index];
        *band = desired.iter().map(|&(area, _)| area).collect();
        let positions = spread(band, self.areas, self.gap, span);
        let mut offsets: Vec<_> = desired
            .iter()
            .zip(&positions)
            .map(|(target, base)| target.1 - base.1)
            .collect();
        let offset = median(&mut offsets).unwrap_or(0.0);
        for (&(area, target), (_, y)) in desired.iter().zip(positions) {
            self.centers
                .insert(area, (y + offset) * 0.76 + target * 0.24);
        }
    }

    fn desired(&self, area: usize, reverse: bool) -> f32 {
        let rank = self.dependencies.ranks[area];
        let neighbors = &self.dependencies.neighbors[area];
        let favored = |other| {
            let difference = self.dependencies.ranks[other] - rank;
            if reverse {
                difference > 0
            } else {
                difference < 0
            }
        };
        let mut preferred: Vec<_> = neighbors
            .iter()
            .filter(|neighbor| favored(neighbor.area))
            .map(|neighbor| self.centers[&neighbor.area])
            .collect();
        if preferred.is_empty() {
            preferred.extend(
                neighbors
                    .iter()
                    .map(|neighbor| self.centers[&neighbor.area]),
            );
        }
        median(&mut preferred).unwrap_or(self.centers[&area])
    }
}

fn spread(band: &[usize], areas: &[Rect], gap: f32, span: f32) -> Vec<(usize, f32)> {
    let total = band
        .iter()
        .map(|&area| areas[area].size[1] + gap)
        .sum::<f32>();
    let scale = (span / total).min(1.0);
    let mut top = -total * scale / 2.0;
    band.iter()
        .map(|&area| {
            let height = (areas[area].size[1] + gap) * scale;
            let middle = top + height / 2.0;
            top += height;
            (area, middle)
        })
        .collect()
}

pub(super) fn median(values: &mut [f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    let index = values.len() / 2;
    let even = values.len().is_multiple_of(2);
    let (left, middle, _) = values.select_nth_unstable_by(index, f32::total_cmp);
    Some(if even {
        (left.iter().copied().fold(f32::NEG_INFINITY, f32::max) + *middle) / 2.0
    } else {
        *middle
    })
}
