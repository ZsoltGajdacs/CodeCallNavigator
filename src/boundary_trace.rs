//! Temporary Boundary Overview geometry and its background selection job.
use crate::{
    app::State,
    camera::Camera,
    projection::{
        GraphView,
        boundary_overview::{
            LayoutKind, SHELL_FRAME_PADDING,
            trace::{GeometryOverrides, Input},
        },
    },
};
use rune::Latest;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default)]
pub(crate) struct Workspace {
    job: Latest<Answer>,
    cancel: Option<Arc<AtomicBool>>,
    next_revision: u64,
    active: Option<Active>,
}

struct Answer {
    serial: u64,
    target: Target,
    geometry: Result<Option<GeometryOverrides>, String>,
}

struct Target {
    view_revision: (u64, u64),
    key: String,
    node: usize,
}

impl Target {
    fn current(&self, state: &State) -> bool {
        if state.closing || !state.view_is_current() {
            return false;
        }
        state.visible_revision == Some(self.view_revision)
            && state.overview_class_selected(&self.key)
    }
}

struct Active {
    serial: u64,
    geometry: GeometryOverrides,
    // Keep the pan adjustment in world units so later zooms preserve the
    // relationship between the traced camera and the original camera.
    camera_offset: [f32; 2],
}

impl Workspace {
    pub(crate) fn set_waker(&self, waker: rune::Waker) {
        self.job.set_waker(waker);
    }

    fn request(&mut self, input: Arc<Input>, target: Target) {
        self.stop_job();
        self.next_revision += 1;
        let serial = self.next_revision;
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(cancel.clone());
        self.job.request((), move |_| Answer {
            serial,
            geometry: input
                .trace(&target.key, &cancel)
                .map_err(|error| error.to_string()),
            target,
        });
    }

    fn stop_job(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
            self.job.cancel();
        }
    }

    pub(crate) fn clear(&mut self, camera: &mut Camera) -> bool {
        let pending = self.cancel.is_some();
        self.stop_job();
        let Some(active) = self.active.take() else {
            return pending;
        };
        camera.offset_pan(active.camera_offset.map(|offset| -offset));
        true
    }

    pub(crate) fn base_camera(&self, mut camera: Camera) -> Camera {
        if let Some(active) = &self.active {
            camera.offset_pan(active.camera_offset.map(|offset| -offset));
        }
        camera
    }

    pub(crate) fn fitted(&mut self) {
        if let Some(active) = &mut self.active {
            active.camera_offset = [0.0; 2];
        }
    }
    fn activate(&mut self, serial: u64, geometry: GeometryOverrides, offset: [f32; 2]) {
        let mut camera_offset = self
            .active
            .as_ref()
            .map_or([0.0; 2], |active| active.camera_offset);
        for (sum, step) in camera_offset.iter_mut().zip(offset) {
            *sum += step;
        }
        self.active = Some(Active {
            serial,
            geometry,
            camera_offset,
        });
    }
}

impl State {
    pub(crate) fn request_boundary_trace(&mut self, key: String) {
        if let Some((input, target)) = self.boundary_trace_target(key) {
            self.graph_interaction.boundary_trace.request(input, target);
        } else {
            self.graph_interaction
                .boundary_trace
                .clear(&mut self.nav.camera);
        }
    }

    fn boundary_trace_target(&self, key: String) -> Option<(Arc<Input>, Target)> {
        let input = self.graph_view.boundary_overview.as_ref()?.trace.as_ref()?;
        let node = input.class_index(&key)?;
        let view_revision = self.visible_revision.filter(|_| self.view_is_current())?;
        Some((
            input.clone(),
            Target {
                view_revision,
                key,
                node,
            },
        ))
    }

    pub(crate) fn canvas_geometry(&self) -> CanvasGeometry<'_> {
        CanvasGeometry {
            view: &self.graph_view,
            active: self.graph_interaction.boundary_trace.active.as_ref(),
        }
    }
}

pub(crate) fn poll(state: &mut State) -> bool {
    let Some(answer) = state.graph_interaction.boundary_trace.job.take() else {
        return false;
    };
    state.graph_interaction.boundary_trace.cancel = None;
    if !answer.target.current(state) {
        return false;
    }
    match answer.geometry {
        Ok(Some(geometry)) => {
            let node = answer.target.node;
            let before = state.canvas_geometry().node_position(node);
            let after = geometry
                .cards
                .get(&node)
                .copied()
                .unwrap_or(state.graph_view.nodes[node].position);
            let offset = [before[0] - after[0], before[1] - after[1]];
            state.nav.camera.offset_pan(offset);
            state.dismiss_within_class();
            state
                .graph_interaction
                .boundary_trace
                .activate(answer.serial, geometry, offset);
        }
        Ok(None) => {
            state
                .graph_interaction
                .boundary_trace
                .clear(&mut state.nav.camera);
        }
        Err(error) => {
            state
                .graph_interaction
                .boundary_trace
                .clear(&mut state.nav.camera);
            state.warning = format!("Could not arrange the class trace: {error}");
        }
    }
    true
}

/// One world-space geometry source for drawing, culling, controls and Fit.
#[derive(Clone, Copy)]
pub(crate) struct CanvasGeometry<'a> {
    view: &'a GraphView,
    active: Option<&'a Active>,
}

impl<'a> CanvasGeometry<'a> {
    pub(crate) fn revision(self) -> u64 {
        self.active.map_or(0, |active| active.serial)
    }

    pub(crate) fn size(self) -> [f32; 2] {
        self.active
            .map_or(self.view.size, |active| active.geometry.size)
    }

    pub(crate) fn node_position(self, index: usize) -> [f32; 2] {
        self.active
            .and_then(|active| active.geometry.cards.get(&index).copied())
            .unwrap_or(self.view.nodes[index].position)
    }

    pub(crate) fn boundary_rect(self, index: usize) -> ([f32; 2], [f32; 2]) {
        let group = &self.view.boundary_boxes[index];
        self.active
            .and_then(|active| active.geometry.boxes.get(&index))
            .map_or((group.position, group.size), |rect| {
                (rect.position, rect.size)
            })
    }

    pub(crate) fn shell_frame(self) -> Option<([f32; 2], [f32; 2])> {
        let layout = self.view.boundary_overview.as_ref()?.layout;
        if layout != LayoutKind::FunctionalCoreImperativeShell {
            return None;
        }
        let mut boxes = (0..self.view.boundary_boxes.len()).map(|index| self.boundary_rect(index));
        let (mut start, size) = boxes.next()?;
        let mut end = std::array::from_fn::<_, 2, _>(|axis| start[axis] + size[axis]);
        for (origin, size) in boxes {
            for axis in 0..2 {
                start[axis] = start[axis].min(origin[axis]);
                end[axis] = end[axis].max(origin[axis] + size[axis]);
            }
        }
        let padding = SHELL_FRAME_PADDING;
        Some((
            start.map(|value| value - padding),
            std::array::from_fn(|axis| end[axis] - start[axis] + 2.0 * padding),
        ))
    }

    pub(crate) fn edge_points(self, index: usize) -> &'a [[f32; 2]] {
        self.active
            .and_then(|active| active.geometry.edges.get(&index).map(Vec::as_slice))
            .unwrap_or(&self.view.edges[index].points)
    }

    pub(crate) fn bundle_points(self, index: usize) -> &'a [[f32; 2]] {
        self.bundle_geometry(index).0
    }

    pub(crate) fn bundle_label(self, index: usize) -> [f32; 2] {
        self.bundle_geometry(index).1
    }

    fn bundle_geometry(self, index: usize) -> (&'a [[f32; 2]], [f32; 2]) {
        if let Some(bundle) = self
            .active
            .and_then(|active| active.geometry.bundles.get(&index))
        {
            return (&bundle.points, bundle.label);
        }
        let bundle = &self
            .view
            .boundary_overview
            .as_ref()
            .expect("bundle belongs to Overview")
            .bundles[index];
        (&bundle.points, bundle.label)
    }
}
