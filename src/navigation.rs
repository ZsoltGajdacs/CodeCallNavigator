//! Persisted navigation and its transitions; derived graph roots stay in projection.
use crate::{
    camera::{Camera, OVERVIEW_MIN_ZOOM, STANDARD_MIN_ZOOM},
    projection::{FlowDirection, FocusTarget, Scope, boundary_overview::LayoutKind},
};
use codecallnavigator::{
    architecture::style::Mode as ArchitectureMode,
    graph::{Filter, GraphIndex},
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf};

const BOUNDARY_OVERVIEW_CAMERA_LAYOUT: u8 = 4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    #[default]
    Project,
    EntryPoints,
    Boundaries,
}

impl ViewMode {
    pub(crate) fn connection_index(self) -> Option<usize> {
        match self {
            Self::Project => None,
            Self::EntryPoints => Some(0),
            Self::Boundaries => Some(1),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum ConnectionMode {
    #[default]
    Overview,
    Listing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GraphPresentation {
    Project,
    Focused,
    Overview(ViewMode),
    Listing(ViewMode),
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Navigation {
    pub view: ViewMode,
    connection_modes: [ConnectionMode; 2],
    overview_depths: [Option<u32>; 2],
    overview_cameras: [Option<Camera>; 2],
    boundary_overview_camera_layout: u8,
    boundary_overview_template: LayoutKind,
    listing_offsets: [Option<[f32; 2]>; 2],
    pub entry_point: Option<String>,
    pub entry_witness: Vec<String>,
    pub boundary_gateway: Option<codecallnavigator::search::ClassIdentity>,
    pub(crate) architecture_group: Option<String>,
    pub(crate) build_module_focus_all: bool,
    pub(crate) boundary_style: ArchitectureMode,
    pub expanded: HashSet<String>,
    pub focus: Option<String>,
    pub focus_target: Option<FocusTarget>,
    pub selected: Option<String>,
    pub direction: FlowDirection,
    pub depth: u32,
    pub filter: Filter,
    pub path_from: Option<String>,
    pub path_to: Option<String>,
    pub show_path: bool,
    pub page: usize,
    pub camera: Camera,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            view: ViewMode::Project,
            connection_modes: Default::default(),
            overview_depths: Default::default(),
            overview_cameras: Default::default(),
            boundary_overview_camera_layout: 0,
            boundary_overview_template: LayoutKind::Adaptive,
            listing_offsets: Default::default(),
            entry_point: None,
            entry_witness: Vec::new(),
            boundary_gateway: None,
            architecture_group: None,
            build_module_focus_all: false,
            boundary_style: ArchitectureMode::Auto,
            expanded: HashSet::new(),
            focus: None,
            focus_target: None,
            selected: None,
            direction: FlowDirection::Callees,
            depth: 1,
            filter: Filter::default(),
            path_from: None,
            path_to: None,
            show_path: false,
            page: 0,
            camera: Camera::default(),
        }
    }
}

impl Navigation {
    pub(crate) fn minimum_zoom(&self) -> f32 {
        if matches!(self.presentation(), GraphPresentation::Overview(_)) {
            OVERVIEW_MIN_ZOOM
        } else {
            STANDARD_MIN_ZOOM
        }
    }

    pub(crate) fn presentation(&self) -> GraphPresentation {
        use GraphPresentation::*;
        let focused = match self.view {
            ViewMode::Project => return Project,
            ViewMode::EntryPoints => self.entry_point.is_some(),
            ViewMode::Boundaries => {
                self.boundary_gateway.is_some() || self.architecture_group.is_some()
            }
        };
        if focused {
            return Focused;
        }
        match self.connection_mode() {
            Some(ConnectionMode::Overview) => Overview(self.view),
            Some(ConnectionMode::Listing) => Listing(self.view),
            None => unreachable!("Connection presentation requires a connection view"),
        }
    }

    pub(crate) fn connection_mode(&self) -> Option<ConnectionMode> {
        self.view
            .connection_index()
            .map(|index| self.connection_modes[index])
    }

    pub(crate) fn set_connection_mode(&mut self, mode: ConnectionMode) {
        if let Some(index) = self.view.connection_index() {
            self.connection_modes[index] = mode;
        }
    }

    pub(crate) fn overview_depth(&self, view: ViewMode) -> Option<u32> {
        self.overview_depths[view.connection_index()?]
    }

    pub(crate) fn set_overview_depth(&mut self, view: ViewMode, depth: Option<u32>) {
        if let Some(index) = view.connection_index() {
            self.overview_depths[index] = depth;
            self.overview_cameras[index] = None;
        }
    }

    pub(crate) fn adopt_boundary_layout(&mut self, layout: LayoutKind) -> bool {
        if self.presentation() != GraphPresentation::Overview(ViewMode::Boundaries)
            || self.boundary_overview_template == layout
        {
            return false;
        }
        self.boundary_overview_template = layout;
        self.overview_cameras[ViewMode::Boundaries.connection_index().unwrap()] = None;
        true
    }

    pub(crate) fn save_overview_camera(&mut self) {
        if let GraphPresentation::Overview(view) = self.presentation() {
            self.overview_cameras[view.connection_index().unwrap()] = Some(self.camera.clone());
            if view == ViewMode::Boundaries {
                self.boundary_overview_camera_layout = BOUNDARY_OVERVIEW_CAMERA_LAYOUT;
            }
        }
    }

    pub(crate) fn overview_camera(&self) -> Option<Camera> {
        let GraphPresentation::Overview(view) = self.presentation() else {
            return None;
        };
        // The compact layout uses new world coordinates for Boundaries. Older positions cannot frame this canvas.
        if view == ViewMode::Boundaries
            && self.boundary_overview_camera_layout != BOUNDARY_OVERVIEW_CAMERA_LAYOUT
        {
            return None;
        }
        self.overview_cameras[view.connection_index()?].clone()
    }

    pub(crate) fn listing_offset(&self) -> Option<[f32; 2]> {
        self.listing_offsets[self.view.connection_index()?]
    }

    pub(crate) fn set_listing_offset(&mut self, offset: Option<[f32; 2]>) {
        if let Some(index) = self.view.connection_index() {
            self.listing_offsets[index] = offset;
        }
    }

    pub fn overview(&mut self) {
        self.entry_point = None;
        self.entry_witness.clear();
        self.boundary_gateway = None;
        self.architecture_group = None;
        self.focus = None;
        self.focus_target = None;
        self.show_path = false;
        self.page = 0;
    }

    pub fn set_direction(&mut self, direction: FlowDirection) {
        self.direction = direction;
        self.show_path = false;
        self.page = 0;
    }

    pub fn focus_method(&mut self, identity: String) {
        self.focus_target = Some(FocusTarget::Method(identity.clone()));
        self.focus = Some(identity);
        self.show_path = false;
        self.page = 0;
    }

    pub fn scope(&self, graph: &GraphIndex) -> Scope {
        let resolve = |value: &Option<String>| value.as_deref().and_then(|id| graph.node_index(id));
        if self.show_path
            && let Some((from, to)) = resolve(&self.path_from).zip(resolve(&self.path_to))
        {
            return Scope::Path(from, to);
        }
        resolve(&self.focus)
            .map(Scope::Focus)
            .unwrap_or(Scope::Overview)
    }

    #[cfg(test)]
    pub fn retain_known(&mut self, graph: &GraphIndex) {
        self.retain_with_inventory(graph, &crate::projection::NavigationInventory::new(graph));
    }

    pub fn retain_with_inventory(
        &mut self,
        graph: &GraphIndex,
        inventory: &crate::projection::NavigationInventory,
    ) {
        self.focus_target = self
            .focus_target
            .take()
            .filter(|target| inventory.focus(graph, target));
        self.expanded.retain(|key| inventory.group(key));
        let known = |identity: &String| graph.node_index(identity).is_some();
        self.entry_point = self.entry_point.take().filter(known);
        let witness_resolves =
            self.entry_witness.len() <= 65 && self.entry_witness.iter().all(known);
        if self.entry_point.is_none() || !witness_resolves {
            self.entry_witness.clear();
        }
        if self.view != ViewMode::Project {
            self.page = 0;
        }
        self.selected = self.selected.take().filter(known);
        self.focus = self.focus.take().filter(known);
        self.path_from = self.path_from.take().filter(known);
        self.path_to = self.path_to.take().filter(known);
        self.show_path &= self.path_from.is_some() && self.path_to.is_some();
        self.depth = self.depth.clamp(1, 64);
        for depth in self.overview_depths.iter_mut().flatten() {
            *depth = (*depth).clamp(1, 64);
        }
        self.camera.sanitize_with_minimum(self.minimum_zoom());
        for camera in self.overview_cameras.iter_mut().flatten() {
            camera.sanitize_with_minimum(OVERVIEW_MIN_ZOOM);
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedSession {
    pub recent_projects: Vec<String>,
    pub presentation_cache: Option<crate::presentation_cache::PresentationCache>,
    pub graph_context: Option<crate::engine_client::Descriptor>,
    pub root: String,
    pub active_folder: Option<String>,
    pub linked_roots: std::collections::BTreeMap<String, Vec<(String, PathBuf)>>,
    pub selected_builds: Vec<PathBuf>,
    pub selected_targets: Option<Vec<crate::discovery::BuildIdentity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cargo_options: Option<crate::discovery::CargoOptions>,
    pub navigation: Navigation,
    pub presentation: crate::presentation::Preferences,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary_overview_reframes_legacy_camera_and_restores_new_position() {
        let mut navigation: Navigation = serde_json::from_value(serde_json::json!({
            "view": "Boundaries",
            "overview_cameras": [
                {"pan": [12.0, 18.0], "zoom": 0.7},
                {"pan": [-23.0, -42.0], "zoom": 0.05}
            ]
        }))
        .unwrap();
        assert!(navigation.overview_camera().is_none());
        navigation.view = ViewMode::EntryPoints;
        assert_eq!(navigation.overview_camera().unwrap().pan, [12.0, 18.0]);
        navigation.view = ViewMode::Boundaries;
        navigation.camera.pan = [-123.0, -45.0];
        navigation.camera.zoom = 0.72;
        navigation.save_overview_camera();
        let mut restored: Navigation =
            serde_json::from_value(serde_json::to_value(navigation).unwrap()).unwrap();
        let camera = restored.overview_camera().unwrap();
        assert_eq!(camera.pan, [-123.0, -45.0]);
        assert_eq!(camera.zoom, 0.72);
        assert!(!restored.adopt_boundary_layout(LayoutKind::Adaptive));
        assert!(restored.adopt_boundary_layout(LayoutKind::VerticalSlice));
        assert!(restored.overview_camera().is_none());
        restored.save_overview_camera();
        let mut restored: Navigation =
            serde_json::from_value(serde_json::to_value(restored).unwrap()).unwrap();
        assert!(!restored.adopt_boundary_layout(LayoutKind::VerticalSlice));
        assert_eq!(restored.overview_camera().unwrap().pan, [-123.0, -45.0]);
        assert!(restored.adopt_boundary_layout(LayoutKind::FunctionalCoreImperativeShell));
        assert!(restored.overview_camera().is_none());
        restored.save_overview_camera();
        let mut restored: Navigation =
            serde_json::from_value(serde_json::to_value(restored).unwrap()).unwrap();
        assert!(!restored.adopt_boundary_layout(LayoutKind::FunctionalCoreImperativeShell));
        assert_eq!(restored.overview_camera().unwrap().pan, [-123.0, -45.0]);
        assert!(restored.adopt_boundary_layout(LayoutKind::Adaptive));
        assert!(restored.overview_camera().is_none());
    }
}
