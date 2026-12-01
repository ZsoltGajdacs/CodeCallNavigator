//! Reuse obstacle geometry for all connectors inside one boundary box.
use super::{LayoutKind, Obstacles, Point, Port, Rect, Side, check_cancel, cubic};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

pub(in crate::projection::boundary_overview) struct LocalRouter {
    obstacles: Obstacles,
}

impl LocalRouter {
    pub(in crate::projection::boundary_overview) fn new(cards: &[Rect]) -> Self {
        Self {
            obstacles: Obstacles::new(cards),
        }
    }

    pub(in crate::projection::boundary_overview) fn with_ports(
        &self,
        from: Port,
        to: Port,
        cancel: &AtomicBool,
    ) -> Result<Vec<Point>> {
        Ok(cubic(self.vertices(from, to, cancel)?))
    }

    pub(super) fn between(
        &self,
        [from, to]: [Rect; 2],
        layout: LayoutKind,
        cancel: &AtomicBool,
    ) -> Result<Vec<Point>> {
        let [first, last] = Side::preferred_pair(layout, from, to);
        self.with_ports(
            Port::new(first, from, 0.5),
            Port::new(last, to, 0.5),
            cancel,
        )
    }

    pub(super) fn vertices(&self, from: Port, to: Port, cancel: &AtomicBool) -> Result<Vec<Point>> {
        check_cancel(cancel)?;
        Ok(self.obstacles.between([from, to], cancel)?.vertices)
    }
}
