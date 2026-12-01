//! Camera transforms and viewport geometry, independent of graph interactions.
use crate::projection::ViewNode;
use rune::{Drag, Phase};
use serde::{Deserialize, Serialize};

pub(crate) const STANDARD_MIN_ZOOM: f32 = 0.08;
pub(crate) const OVERVIEW_MIN_ZOOM: f32 = 0.000_000_01;
pub(crate) const OVERVIEW_DETAIL_ZOOM: f32 = 0.35;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Camera {
    pub pan: [f32; 2],
    pub zoom: f32,
    #[serde(skip)]
    drag_start: [f32; 2],
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pan: [24.0, 24.0],
            zoom: 1.0,
            drag_start: [0.0; 2],
        }
    }
}

impl Camera {
    pub(crate) fn sanitize_with_minimum(&mut self, minimum: f32) {
        if !self.zoom.is_finite() {
            self.zoom = 1.0;
        }
        self.zoom = self.zoom.clamp(minimum, 3.0);
        if !self.pan.iter().all(|value| value.is_finite()) {
            self.pan = [24.0, 24.0];
        }
    }
    pub fn screen(&self, point: [f32; 2]) -> [f32; 2] {
        [
            point[0] * self.zoom + self.pan[0],
            point[1] * self.zoom + self.pan[1],
        ]
    }

    pub(crate) fn offset_pan(&mut self, world: [f32; 2]) {
        for ((pan, origin), offset) in self.pan.iter_mut().zip(&mut self.drag_start).zip(world) {
            let delta = offset * self.zoom;
            *pan += delta;
            *origin += delta;
        }
    }

    pub fn zoom_at(&mut self, point: [f32; 2], factor: f32) {
        self.zoom_at_with_minimum(point, factor, STANDARD_MIN_ZOOM);
    }

    pub(crate) fn zoom_at_with_minimum(&mut self, point: [f32; 2], factor: f32, minimum: f32) {
        let world = [
            (point[0] - self.pan[0]) / self.zoom,
            (point[1] - self.pan[1]) / self.zoom,
        ];
        self.zoom = (self.zoom * factor).clamp(minimum, 3.0);
        self.pan = [
            point[0] - world[0] * self.zoom,
            point[1] - world[1] * self.zoom,
        ];
    }

    pub fn fit(&mut self, world: [f32; 2], viewport: [f32; 2]) {
        self.fit_with_minimum(world, viewport, STANDARD_MIN_ZOOM);
    }

    pub(crate) fn fit_with_minimum(&mut self, world: [f32; 2], viewport: [f32; 2], minimum: f32) {
        self.zoom = ((viewport[0] - 48.0).max(1.0) / world[0].max(1.0))
            .min((viewport[1] - 48.0).max(1.0) / world[1].max(1.0))
            .clamp(minimum, 1.2);
        self.pan = [
            (viewport[0] - world[0] * self.zoom) / 2.0,
            (viewport[1] - world[1] * self.zoom) / 2.0,
        ];
    }

    pub fn drag(&mut self, drag: &Drag) {
        if drag.phase == Phase::Down {
            self.drag_start = self.pan;
        }
        self.pan = if drag.cancelled() {
            self.drag_start
        } else {
            [self.drag_start[0] + drag.dx, self.drag_start[1] + drag.dy]
        };
    }

    pub fn shows(&self, node: &ViewNode, viewport: [f32; 2]) -> bool {
        self.shows_box(node.position, node.size, viewport)
    }

    pub fn shows_box(&self, position: [f32; 2], size: [f32; 2], viewport: [f32; 2]) -> bool {
        let origin = self.screen(position);
        origin[0] + size[0] * self.zoom >= 0.0
            && origin[1] + size[1] * self.zoom >= 0.0
            && origin[0] <= viewport[0]
            && origin[1] <= viewport[1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_the_world_point_under_the_pointer() {
        let mut camera = Camera::default();
        let point = [150.0, 100.0];
        let shown = camera.screen(point);
        camera.zoom_at(shown, 2.0);
        assert_eq!(camera.screen(point), shown);
        camera.fit([1000.0, 500.0], [600.0, 400.0]);
        assert!(camera.zoom > 0.0 && camera.zoom < 1.0);
    }

    #[test]
    fn offset_pan_keeps_the_anchor_and_rebases_the_active_drag() {
        let mut camera = Camera {
            pan: [25.0, 18.0],
            zoom: 2.0,
            drag_start: [9.0, 12.0],
        };
        let before = camera.screen([140.0, 110.0]);
        camera.offset_pan([20.0, -15.0]);
        assert_eq!(camera.screen([120.0, 125.0]), before);
        assert_eq!(camera.drag_start, [49.0, -18.0]);
        camera.offset_pan([-20.0, 15.0]);
        assert_eq!(camera.pan, [25.0, 18.0]);
        assert_eq!(camera.drag_start, [9.0, 12.0]);
    }
}
