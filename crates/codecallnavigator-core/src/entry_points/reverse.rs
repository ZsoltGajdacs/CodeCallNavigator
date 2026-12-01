//! Certainty-aware traversal from a method toward its invocation roots.
use super::EntryPointReachability as Certainty;
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Copy)]
pub(crate) struct Visit {
    pub node: usize,
    pub certainty: Certainty,
    link: Option<usize>,
}

pub(crate) struct ReverseWalk {
    queue: VecDeque<Visit>,
    seen: BTreeMap<usize, Certainty>,
    paths: Option<Vec<Visit>>,
}

impl ReverseWalk {
    pub(crate) fn new(target: usize, track_path: bool) -> Self {
        let start = Visit {
            node: target,
            certainty: Certainty::Direct,
            link: None,
        };
        Self {
            queue: VecDeque::from([start]),
            seen: BTreeMap::from([(target, Certainty::Direct)]),
            paths: track_path.then(Vec::new),
        }
    }

    pub(crate) fn next(&mut self) -> Option<Visit> {
        while let Some(visit) = self.queue.pop_front() {
            if self.seen[&visit.node] == visit.certainty {
                return Some(visit);
            }
        }
        None
    }

    pub(crate) fn enqueue(&mut self, current: Visit, callers: impl Iterator<Item = (usize, bool)>) {
        let link = self.paths.as_mut().map(|paths| {
            let index = paths.len();
            paths.push(current);
            index
        });
        for (node, possible) in callers {
            let certainty = if possible {
                Certainty::Possible
            } else {
                current.certainty
            };
            if self.seen.get(&node).is_none_or(|old| *old < certainty) {
                self.seen.insert(node, certainty);
                self.queue.push_back(Visit {
                    node,
                    certainty,
                    link,
                });
            }
        }
    }

    pub(crate) fn path(&self, visit: Visit) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(visit), |step| {
            self.paths.as_ref()?.get(step.link?).copied()
        })
        .map(|step| step.node)
    }
}
