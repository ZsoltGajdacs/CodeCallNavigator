//! Graph canvas and cards render projection metadata; interaction policy lives in its controller.
use crate::{
    app::State,
    camera::Camera,
    projection::boundaries::BoundaryBox,
    theme::{self, BoundaryBoxColors},
};
use rune::{Color, Cx, Drag, El, MagnifyEvent, TextStyle, WheelEvent, canvas, col, el, text};
use rune_kit::Kit;
mod bundles;
mod call_map;
mod cards;
#[cfg(test)]
pub(crate) use cards::node_detail;
pub(super) use cards::preview_card;

pub fn graph_canvas(state: &State, cx: &mut Cx<State>, k: &Kit) -> El {
    state.graph_motion.reduced.set(cx.is_reduced_motion());
    let canvas = el()
        .key("graph-canvas")
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .clip_soft(0.0)
        .fill(theme::canvas(k))
        .on_layout(|state: &mut State, rect| {
            state.resize_graph_viewport([rect[2], rect[3]]);
            state.source_popup.canvas = [rect[0], rect[1]];
        })
        .on_wheel(|state: &mut State, event: WheelEvent, _| {
            if event.over_scroll_viewport {
                return false;
            }
            state.zoom_graph_at([event.x, event.y], (event.dy / 240.0).exp());
            true
        })
        .on_magnify(|state: &mut State, event: MagnifyEvent, _| {
            state.zoom_graph_at([event.x, event.y], 1.0 + event.delta);
            true
        })
        .on_drag(|state: &mut State, drag: &mut Drag, _| {
            state.cancel_graph_camera();
            state.nav.camera.drag(drag);
            state.dirty_session = true;
        })
        .child(match state.graph_view.call_map() {
            Some(map) => call_map::render(state, k, map),
            None => graph_content(state, k),
        });
    let canvas = if state.graph_view.boundary_overview.is_some() {
        canvas
            .on_background_press_tx(|state: &mut State, tx| {
                if let Some(point) = tx.press_point() {
                    state.press_boundary_overview([point.x, point.y]);
                }
            })
            .focusable(true)
    } else {
        canvas
    };
    if state.graph_view.nodes.is_empty() {
        // Actions in the empty state stay interactive even before the first
        // layout, when the graph world deliberately ignores pointer input.
        canvas.child(empty_canvas(state, k))
    } else {
        canvas
    }
}

fn graph_content(state: &State, k: &Kit) -> El {
    let emphasis = state.canvas_emphasis();
    // Displayed geometry is already sampled by graph_motion. A second inherited
    // Rune layout spring would detach cards/hit targets from canvas edge shapes.
    let current = state.view_is_current();
    let camera = &state.nav.camera;
    let geometry = state.canvas_geometry();
    let compact = compact_overview(state);
    let overview = state.graph_view.boundary_overview.as_ref();
    let summarize_boundaries = compact && overview.is_some();
    let box_colors = if overview.is_some() {
        BoundaryBoxColors::overview(k)
    } else {
        BoundaryBoxColors::accent(k)
    };
    let groups = visible_boundaries(state);
    let boxes = groups.clone().map(|(index, boundary)| {
        let colors = if state.overview_boundary_selected(index) {
            BoundaryBoxColors {
                outline: theme::boundary_connector(k),
                ..box_colors
            }
        } else {
            box_colors
        };
        boundary
            .render(camera, colors, (!compact).then_some(k.c.text_base))
            .key(&boundary.group.key)
    });
    let headings = groups
        .filter(|_| summarize_boundaries)
        .map(|(index, boundary)| {
            let label = overview
                .and_then(|overview| overview.headings.get(index))
                .map_or(boundary.group.name.as_str(), String::as_str);
            boundary.heading(label, camera, k)
        });
    let nodes = state
        .graph_view
        .nodes
        .iter()
        .enumerate()
        .filter(|(index, node)| {
            camera.shows_box(geometry.node_position(*index), node.size, state.viewport)
        })
        .map(|(index, _)| cards::node_card(state, index, k, &emphasis));
    let ghosts = state
        .graph_motion
        .ghosts()
        .filter(|_| !summarize_boundaries)
        .map(|(node, opacity)| cards::ghost(state, node, opacity, k));
    let shapes = crate::edges::render(state, k, &emphasis);
    let content = el()
        .key("graph-world")
        .motion(rune::Spring::NONE)
        .w_full()
        .h_full()
        .children(render_shell_frame(state, k))
        .children(boxes)
        .child(canvas(shapes).w_full().h_full().inert())
        .children(nodes)
        .children(ghosts)
        .children(headings)
        .children(bundles::labels(state, k));
    if current {
        content
    } else {
        content.inert().opacity(0.45)
    }
}

fn render_shell_frame(state: &State, k: &Kit) -> Option<El> {
    let (position, size) = state.canvas_geometry().shell_frame()?;
    let camera = &state.nav.camera;
    if !camera.shows_box(position, size, state.viewport) {
        return None;
    }
    let [x, y] = camera.screen(position);
    let colors = BoundaryBoxColors::accent(k);
    Some(
        el().key("imperative-shell-frame")
            .absolute(x, y)
            .size(size[0] * camera.zoom, size[1] * camera.zoom)
            .radius(12.0)
            .border(1.0, colors.outline)
            .fill(colors.fill)
            .inert(),
    )
}

pub(super) fn compact_overview(state: &State) -> bool {
    state.in_connection_canvas() && state.nav.camera.zoom < crate::camera::OVERVIEW_DETAIL_ZOOM
}

fn visible_boundaries(state: &State) -> impl Iterator<Item = (usize, PlacedBoundary<'_>)> + Clone {
    let geometry = state.canvas_geometry();
    state
        .graph_view
        .boundary_boxes
        .iter()
        .enumerate()
        .map(move |(index, group)| {
            (
                index,
                PlacedBoundary::new(group, geometry.boundary_rect(index)),
            )
        })
        .filter(|(_, boundary)| {
            state
                .nav
                .camera
                .shows_box(boundary.position, boundary.size, state.viewport)
        })
}

pub(super) fn preview_boundary_box(group: &BoundaryBox, camera: &Camera, k: &Kit) -> El {
    PlacedBoundary::new(group, (group.position, group.size)).render(
        camera,
        BoundaryBoxColors::accent(k),
        Some(k.c.text_base),
    )
}

struct PlacedBoundary<'a> {
    group: &'a BoundaryBox,
    position: [f32; 2],
    size: [f32; 2],
}

impl<'a> PlacedBoundary<'a> {
    fn new(group: &'a BoundaryBox, (position, size): ([f32; 2], [f32; 2])) -> Self {
        Self {
            group,
            position,
            size,
        }
    }

    fn heading(&self, label: &str, camera: &Camera, k: &Kit) -> El {
        let [x, y] = camera.screen(self.position);
        let width = (self.size[0] * camera.zoom - 6.0).clamp(1.0, 300.0);
        let count = self.group.members.len();
        let label = if width >= 170.0 {
            format!("{label}  ·  {count}")
        } else {
            label.to_owned()
        };
        text(label)
            .key(format!("boundary-heading-{}", self.group.key))
            .absolute(x + 3.0, y + 2.0)
            .w(width)
            .h(16.0)
            .font(theme::mono(11.0, 600.0))
            .color(k.c.text_base)
            .truncate_middle()
            .inert()
    }

    fn render(
        &self,
        camera: &Camera,
        colors: BoundaryBoxColors,
        heading_color: Option<Color>,
    ) -> El {
        let point = camera.screen(self.position);
        let scale = camera.zoom;
        col()
            .absolute(point[0], point[1])
            .size(self.size[0] * scale, self.size[1] * scale)
            .radius(8.0)
            .border(1.0, colors.outline)
            .fill(colors.fill)
            .padding(12.0 * scale)
            .children(heading_color.map(|color| {
                text(&self.group.name)
                    .font(theme::mono((13.0 * scale).max(8.0), 600.0))
                    .color(color)
            }))
            .inert()
    }
}

fn empty_canvas(state: &State, k: &Kit) -> El {
    let feedback = state.graph.is_none().then(|| state.feedback()).flatten();
    let description = feedback.as_ref().map(|failure| failure.summary());
    let (title, description) = description.as_deref().map_or_else(
        || empty_message(state),
        |description| ("Analysis failed", description),
    );
    let panel = col()
        .key("empty-canvas")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .center()
        .padding(24.0)
        .gap(12.0)
        .child(
            text(title)
                .font(TextStyle::new(20.0, 600.0))
                .color(k.c.text_base)
                .max_w(580.0)
                .wrap(),
        )
        .child(
            text(description)
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .max_w(580.0)
                .wrap(),
        );
    if let Some(failure) = feedback {
        panel
            .child(
                text(failure.excerpt())
                    .key("analysis-failure-excerpt")
                    .font(k.ty.small)
                    .color(k.c.warning.fg)
                    .max_w(580.0)
                    .wrap_anywhere(),
            )
            .child(super::analysis_failure::actions(state, k, true))
    } else {
        panel
    }
}

fn empty_message(state: &State) -> (&str, &str) {
    if state.graph.is_none() {
        return (
            "See how your application connects",
            "Choose a folder, select its builds, then generate a call graph.",
        );
    }
    if state.in_connection_canvas() {
        return empty_overview_message(state);
    }
    if layout_pending(state) {
        return (
            "Preparing graph view…",
            "The complete analysis is available while the visible layout is prepared.",
        );
    }
    if !state.graph_view.message.is_empty() {
        return ("Graph view", &state.graph_view.message);
    }
    if !state.warning.is_empty() {
        return (
            "Graph view unavailable",
            "Your last successful analysis is preserved. Read the message in the inspector, or change the graph filters.",
        );
    }
    (
        "No symbols in this view",
        "Adjust the filters, search for a method, or return to Overview.",
    )
}

fn layout_pending(state: &State) -> bool {
    state.jobs.layout.is_pending() || state.needs_layout
}

fn empty_overview_message(state: &State) -> (&str, &str) {
    if layout_pending(state) {
        return (
            "Preparing overview…",
            "Loading the complete connection graph.",
        );
    }
    if state.view_is_current() {
        return ("Overview", &state.graph_view.message);
    }
    ("Overview unavailable", &state.warning)
}
