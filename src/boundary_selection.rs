//! Temporary selection in either Boundaries Overview layout.
use crate::{
    app::State,
    edges::{self, OverviewRoute},
    graph_emphasis::GraphEmphasis,
    navigation::ViewMode,
};
use std::rc::Rc;

#[derive(Default)]
pub(crate) struct Workspace {
    selection: Option<Selection>,
    pub(crate) expanded_bundle: Option<usize>,
    depth_refresh: Option<DepthRefresh>,
}

enum Selection {
    Class(String),
    Edge(usize, Rc<GraphEmphasis>),
    Box(String, Rc<GraphEmphasis>),
    Map(MapSelection, Rc<GraphEmphasis>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MapSelection {
    Class(usize),
    Route(usize),
}

struct DepthRefresh {
    revision: (u64, u64),
    key: String,
}

impl State {
    pub(crate) fn canvas_emphasis(&self) -> Rc<GraphEmphasis> {
        match &self.graph_interaction.overview.selection {
            Some(
                Selection::Box(_, emphasis)
                | Selection::Edge(_, emphasis)
                | Selection::Map(_, emphasis),
            ) => emphasis.clone(),
            _ => self
                .graph_emphasis
                .borrow_mut()
                .get(&self.graph_view, self.visual_selection.as_deref()),
        }
    }

    pub(crate) fn overview_has_selection(&self) -> bool {
        self.graph_interaction.overview.selection.is_some()
    }

    pub(crate) fn map_selection(&self) -> Option<MapSelection> {
        match self.graph_interaction.overview.selection {
            Some(Selection::Map(selection, _)) => Some(selection),
            _ => None,
        }
    }

    pub(crate) fn select_map(&mut self, selection: MapSelection) {
        if !self.view_is_current() || self.graph_view.call_map().is_none() {
            return;
        }
        let repeated = self.map_selection() == Some(selection);
        self.reset_boundary_trace();
        if !repeated {
            self.dismiss_within_class();
            let emphasis = match selection {
                MapSelection::Class(index) => {
                    GraphEmphasis::new(&self.graph_view, Some(&self.graph_view.nodes[index].key))
                }
                MapSelection::Route(index) => self.emphasize_map_route(index),
            };
            self.graph_interaction.overview.selection =
                Some(Selection::Map(selection, Rc::new(emphasis)));
        }
    }

    fn emphasize_map_route(&self, index: usize) -> GraphEmphasis {
        let view = &self.graph_view;
        let mut nodes = vec![false; view.nodes.len()];
        let mut edges = vec![false; view.edges.len()];
        for &index in &view.boundary_overview.as_ref().unwrap().bundles[index].edges {
            let edge = &view.edges[index];
            nodes[edge.from] = true;
            nodes[edge.to] = true;
            edges[index] = true;
        }
        GraphEmphasis::for_boundary(nodes, edges)
    }

    pub(crate) fn overview_class_selected(&self, key: &str) -> bool {
        matches!(&self.graph_interaction.overview.selection, Some(Selection::Class(current)) if current == key)
    }

    pub(crate) fn select_overview_class(&mut self, key: String) {
        if !matches!(
            self.graph_interaction.overview.selection,
            Some(Selection::Class(_))
        ) {
            self.reset_boundary_trace();
        }
        self.graph_interaction.overview.selection = Some(Selection::Class(key));
    }

    pub(crate) fn overview_edge_selection(&self) -> Option<usize> {
        match &self.graph_interaction.overview.selection {
            Some(Selection::Edge(index, _)) => Some(*index),
            _ => None,
        }
    }

    fn selected_boundary_key(&self) -> Option<&str> {
        match &self.graph_interaction.overview.selection {
            Some(Selection::Box(key, _)) => Some(key),
            _ => None,
        }
    }

    pub(crate) fn overview_box_selected(&self) -> bool {
        self.selected_boundary_key().is_some()
    }

    pub(crate) fn overview_boundary_selected(&self, index: usize) -> bool {
        self.selected_boundary_key() == Some(self.graph_view.boundary_boxes[index].key.as_str())
    }

    pub(crate) fn expanded_boundary_bundle(&self) -> Option<usize> {
        self.graph_interaction.overview.expanded_bundle
    }

    pub(crate) fn toggle_overview_bundle(&mut self, index: usize) {
        if !self.view_is_current() {
            return;
        }
        let Some(bundle) = self
            .graph_view
            .boundary_overview
            .as_ref()
            .and_then(|overview| overview.bundles.get(index))
        else {
            return;
        };
        if self
            .overview_edge_selection()
            .is_some_and(|edge| bundle.edges.contains(&edge))
        {
            self.clear_boundary_trace();
        }
        let expanded = &mut self.graph_interaction.overview.expanded_bundle;
        *expanded = (*expanded != Some(index)).then_some(index);
    }

    pub(crate) fn press_boundary_overview(&mut self, point: [f32; 2]) {
        if !self.view_is_current() || self.graph_view.boundary_overview.is_none() {
            return;
        }
        if self.graph_view.call_map().is_some() {
            self.press_map(point);
            return;
        }
        if self.overview_card_covers(point) {
            return;
        }
        if let Some(route) = edges::overview_route_at(self, &self.canvas_emphasis(), point) {
            self.press_overview_route(route);
        } else if let Some(index) = self.boundary_box_at(point) {
            let key = self.graph_view.boundary_boxes[index].key.clone();
            if self.selected_boundary_key() == Some(key.as_str()) {
                self.clear_boundary_trace();
            } else {
                self.select_overview_box(key);
            }
        } else {
            self.clear_boundary_trace();
        }
    }

    fn press_map(&mut self, point: [f32; 2]) {
        let map = self
            .graph_view
            .call_map()
            .expect("Call map pointer dispatch");
        let camera = &self.nav.camera;
        if map.endpoints.iter().any(|&area| {
            let (position, size) = area.rect(&self.graph_view);
            contains(point, camera.screen(position), size, camera.zoom)
        }) {
            return;
        }
        if let Some(OverviewRoute::Bundle(index)) =
            edges::overview_route_at(self, &self.canvas_emphasis(), point)
        {
            self.select_map(MapSelection::Route(index));
        } else {
            self.clear_boundary_trace();
        }
    }

    pub(crate) fn open_map_boundary(&mut self, index: usize) {
        if !self.view_is_current() || self.graph_view.call_map().is_none() {
            return;
        }
        let gateway = self.graph_view.boundary_boxes[index]
            .members
            .iter()
            .find_map(|&node| self.graph_view.nodes[node].boundary_gateway.clone());
        if let Some(gateway) = gateway {
            self.focus_boundary(gateway);
        }
    }

    fn press_overview_route(&mut self, route: OverviewRoute) {
        let index = match route {
            OverviewRoute::Edge(index) => index,
            OverviewRoute::Bundle(index) => {
                let overview = self
                    .graph_view
                    .boundary_overview
                    .as_ref()
                    .expect("Overview route");
                match overview.bundles[index].edges.as_slice() {
                    [edge] => *edge,
                    _ => {
                        self.toggle_overview_bundle(index);
                        return;
                    }
                }
            }
        };
        let repeated = self.overview_edge_selection() == Some(index);
        self.reset_boundary_trace();
        if !repeated {
            self.dismiss_within_class();
            let emphasis = GraphEmphasis::for_connector(&self.graph_view, index);
            self.graph_interaction.overview.selection =
                Some(Selection::Edge(index, Rc::new(emphasis)));
        }
    }

    fn overview_card_covers(&self, point: [f32; 2]) -> bool {
        let geometry = self.canvas_geometry();
        let camera = &self.nav.camera;
        // Unhandled portions of cards still obscure routes and boxes beneath them.
        self.graph_view
            .nodes
            .iter()
            .enumerate()
            .any(|(index, node)| {
                contains(
                    point,
                    camera.screen(geometry.node_position(index)),
                    node.size,
                    camera.zoom,
                )
            })
    }

    fn boundary_box_at(&self, point: [f32; 2]) -> Option<usize> {
        let geometry = self.canvas_geometry();
        let camera = &self.nav.camera;
        (0..self.graph_view.boundary_boxes.len())
            .rev()
            .find(|&index| {
                let (position, size) = geometry.boundary_rect(index);
                contains(point, camera.screen(position), size, camera.zoom)
            })
    }

    fn select_overview_box(&mut self, key: String) {
        let Some(overview) = self.graph_view.boundary_overview.as_ref() else {
            return;
        };
        let Some(group) = self
            .graph_view
            .boundary_boxes
            .iter()
            .find(|group| group.key == key)
        else {
            return;
        };
        let reached = overview.relationships.trace_members(
            &group.members,
            self.nav.overview_depth(ViewMode::Boundaries),
        );
        let emphasis = GraphEmphasis::for_boundary(reached.nodes, reached.edges);
        self.reset_boundary_trace();
        self.dismiss_within_class();
        self.graph_interaction.overview.selection = Some(Selection::Box(key, Rc::new(emphasis)));
    }

    pub(crate) fn boundary_key_for_depth_change(&self) -> Option<String> {
        self.selected_boundary_key().map(str::to_owned).or_else(|| {
            self.graph_interaction
                .overview
                .depth_refresh
                .as_ref()
                .map(|refresh| refresh.key.clone())
        })
    }

    pub(crate) fn retain_boundary_for_depth_change(&mut self, key: Option<String>) {
        self.graph_interaction.overview.depth_refresh = key.map(|key| DepthRefresh {
            revision: (self.epoch, self.revision),
            key,
        });
    }

    pub(crate) fn take_boundary_depth_selection(&mut self) -> Option<String> {
        self.graph_interaction
            .overview
            .depth_refresh
            .take()
            .filter(|refresh| refresh.revision == (self.epoch, self.revision))
            .map(|refresh| refresh.key)
    }

    pub(crate) fn restore_boundary_depth_selection(&mut self, key: Option<String>) {
        if let Some(key) = key {
            self.select_overview_box(key);
        }
    }

    pub(crate) fn clear_boundary_trace(&mut self) -> bool {
        if !self.overview_has_selection() {
            return false;
        }
        self.reset_boundary_trace();
        self.dirty_session = true;
        true
    }

    pub(crate) fn reset_boundary_trace(&mut self) {
        let interaction = &mut self.graph_interaction;
        if matches!(
            interaction.overview.selection.take(),
            Some(Selection::Class(_))
        ) {
            self.visual_selection = None;
        }
        interaction.overview.depth_refresh = None;
        interaction.boundary_trace.clear(&mut self.nav.camera);
    }
}

fn contains(point: [f32; 2], origin: [f32; 2], size: [f32; 2], zoom: f32) -> bool {
    (0..2)
        .all(|axis| point[axis] >= origin[axis] && point[axis] <= origin[axis] + size[axis] * zoom)
}
