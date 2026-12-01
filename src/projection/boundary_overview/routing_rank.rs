//! Rank each route against nearby geometry rather than against insertion order.
use super::{Point, Trunk, score};
use crate::projection::boundary_overview::topology::Crossing;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    ops::RangeInclusive,
};

const BAND_HEIGHT: f32 = 256.0;
const MAX_BANDS: usize = 16;
const MAX_CONTACT_ROUTES: usize = 64;

#[derive(Default)]
pub(super) struct Nearby {
    bounds: Vec<Bounds>,
    bands: BTreeMap<usize, Vec<usize>>,
    wide: Vec<usize>,
}

impl Nearby {
    pub(super) fn insert(&mut self, trunk: &Trunk) {
        let bounds = Bounds::new(&trunk.vertices);
        let index = self.bounds.len();
        self.bounds.push(bounds);
        self.add_bands(index, bounds);
    }

    pub(super) fn replace(&mut self, index: usize, trunk: &Trunk) {
        let current = Bounds::new(&trunk.vertices);
        let old = std::mem::replace(&mut self.bounds[index], current);
        if old.bands() == current.bands() {
            return;
        }
        if let Some(bands) = old.bands() {
            for band in bands {
                self.bands
                    .entry(band)
                    .or_default()
                    .retain(|&id| id != index);
            }
        } else {
            self.wide.retain(|&id| id != index);
        }
        self.add_bands(index, current);
    }

    fn add_bands(&mut self, index: usize, bounds: Bounds) {
        if let Some(bands) = bounds.bands() {
            for band in bands {
                self.bands.entry(band).or_default().push(index);
            }
        } else {
            self.wide.push(index);
        }
    }

    fn intersecting(&self, vertices: &[Point], ignore: Option<usize>) -> Vec<usize> {
        let bounds = Bounds::new(vertices);
        let relevant = |&index: &usize| Some(index) != ignore && bounds.touches(self.bounds[index]);
        let mut candidates: Vec<_> = if let Some(bands) = bounds.bands() {
            self.bands
                .range(bands)
                .flat_map(|(_, indices)| indices)
                .chain(&self.wide)
                .copied()
                .filter(relevant)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        } else {
            (0..self.bounds.len()).filter(relevant).collect()
        };
        if candidates.len() > MAX_CONTACT_ROUTES {
            candidates.select_nth_unstable_by(MAX_CONTACT_ROUTES, |&a, &b| {
                bounds
                    .distance(self.bounds[a])
                    .total_cmp(&bounds.distance(self.bounds[b]))
                    .then(a.cmp(&b))
            });
            candidates.truncate(MAX_CONTACT_ROUTES);
            candidates.sort_unstable();
        }
        candidates
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    fn new(vertices: &[Point]) -> Self {
        let extent = |combine: fn(f32, f32) -> f32, seed| {
            std::array::from_fn(|axis| vertices.iter().map(|point| point[axis]).fold(seed, combine))
        };
        Self {
            min: extent(f32::min, f32::INFINITY),
            max: extent(f32::max, f32::NEG_INFINITY),
        }
    }

    fn bands(self) -> Option<RangeInclusive<usize>> {
        let band = |y: f32| (y / BAND_HEIGHT) as usize;
        let [low, high] = [band(self.min[1]), band(self.max[1])];
        (high - low < MAX_BANDS).then_some(low..=high)
    }

    fn distance(self, other: Self) -> f32 {
        (0..2)
            .map(|i| ((self.min[i] + self.max[i]) - (other.min[i] + other.max[i])).abs())
            .sum()
    }

    fn touches(self, other: Self) -> bool {
        (0..2).all(|i| self.min[i] <= other.max[i] && other.min[i] <= self.max[i])
    }
}

pub(super) struct RouteRank<'a> {
    pub(super) crossing: &'a Crossing,
    pub(super) crossings: &'a [Crossing],
    pub(super) trunks: &'a [Trunk],
    pub(super) nearby: &'a Nearby,
    pub(super) ignore: Option<usize>,
}

impl RouteRank<'_> {
    pub(super) fn quality(&self, trunk: &Trunk) -> Quality {
        Quality::new(trunk, self.contacts(trunk))
    }

    pub(super) fn contacts(&self, trunk: &Trunk) -> score::Contacts {
        let mut total = score::Contacts::default();
        for index in self.nearby.intersecting(&trunk.vertices, self.ignore) {
            let unrelated = score::unrelated(self.crossing, &self.crossings[index]);
            let mut contact =
                score::contacts(&trunk.vertices, &self.trunks[index].vertices, unrelated);
            if !unrelated {
                contact.overlap = 0.0;
            }
            total.add(contact);
        }
        total
    }
}

#[derive(Clone, Copy)]
pub(super) struct Quality {
    contacts: score::Contacts,
    length: f32,
    vertices: usize,
}

impl Quality {
    pub(super) fn new(trunk: &Trunk, contacts: score::Contacts) -> Self {
        Self {
            contacts,
            length: score::length(&trunk.vertices),
            vertices: trunk.vertices.len(),
        }
    }

    pub(super) fn compare(self, other: Self) -> Ordering {
        self.contacts
            .compare(other.contacts)
            .then_with(|| self.length.total_cmp(&other.length))
            .then_with(|| self.vertices.cmp(&other.vertices))
    }
}
