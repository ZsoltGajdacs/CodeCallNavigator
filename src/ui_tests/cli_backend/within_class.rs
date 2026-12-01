//! Exercise same-class summaries on real compiler-backed class cards.
use super::{Key, KeyEvent, Mods, Runtime, State, capture_graph_view, click, settle};
use crate::{connection_listing::Preview, projection::GraphView};
use codecallnavigator::model::RelationshipKind;

const POPOVER: &str = "within-class-popover";

pub(super) fn in_project(runtime: &mut Runtime<State>) {
    let path = runtime
        .state
        .graph
        .as_ref()
        .unwrap()
        .data
        .nodes
        .iter()
        .find(|node| node.label == "dbService")
        .expect("The fixture analyzes dbService")
        .file
        .clone();
    runtime.update(move |state, _| assert!(state.reveal_file_classes(path)));
    settle(runtime, |state| {
        state.view_is_current()
            && matches!(
                state.nav.focus_target,
                Some(crate::projection::FocusTarget::FileClasses(_))
            )
    });
    in_graph(runtime, "project-within-class");
}

pub(super) fn in_entry_focus(runtime: &mut Runtime<State>) {
    runtime.update(|state, _| state.set_depth(2));
    settle(runtime, State::view_is_current);
    in_graph(runtime, "entry-focus-within-class");
    runtime.update(|state, _| state.set_depth(1));
    settle(runtime, State::view_is_current);
}

pub(super) fn in_graph(runtime: &mut Runtime<State>, capture: &str) {
    // Focused views animate card positions after a depth change. Frame settled
    // geometry so the camera adjustment and pointer target use the same card.
    let reduced = runtime.system_reduced_motion();
    runtime.set_system_reduced_motion(true);
    runtime.frame(1.0 / 60.0);
    runtime.frame(1.0 / 60.0);
    let (index, label) = assert_summary(&runtime.state.graph_view);
    let key = format!("within-class-graph-{index}");
    let camera = runtime.state.nav.camera.clone();
    runtime.update(move |state, _| {
        state.cancel_graph_camera();
        let node = &state.graph_view.nodes[index];
        // Keep the trigger on screen while making a right-hand popover flip.
        state.nav.camera.zoom = 1.0;
        state.nav.camera.pan = [
            state.viewport[0] - node.size[0] - node.position[0] - 12.0,
            250.0 - node.position[1],
        ];
    });
    runtime.frame(1.0 / 60.0);
    let revision = runtime.state.visible_revision;
    click(runtime, &key);
    assert!(
        runtime.find(POPOVER).is_some(),
        "{capture}: click on {key} at {:?} left overlay {:?}",
        runtime.find(&key),
        runtime.state.ui.overlay,
    );
    assert_popover(runtime, &label);
    capture_graph_view(runtime, capture);
    press(runtime, Key::Escape);
    assert!(runtime.find(POPOVER).is_none());
    assert_eq!(runtime.state.visible_revision, revision);
    runtime.update(move |state, _| state.nav.camera = camera);
    runtime.set_system_reduced_motion(reduced);
    runtime.frame(1.0 / 60.0);
}

pub(super) fn in_boundary_listing(runtime: &mut Runtime<State>) {
    let Preview::Ready(graph) = &runtime.state.connection_listing.cards[0].preview else {
        panic!("The first boundary preview is ready");
    };
    let (index, label) = assert_summary(graph);
    let key = format!("within-class-listing-0-{index}");
    let focus = key.clone();
    runtime.update(move |_, tx| tx.focus(focus, true));
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.presented_focus_key(), Some(key.as_str()));
    press(runtime, Key::Enter);
    assert_popover(runtime, &label);
    capture_graph_view(runtime, "boundary-listing-within-class");
    press(runtime, Key::Escape);
    assert!(runtime.find(POPOVER).is_none());
    assert_eq!(runtime.presented_focus_key(), Some(key.as_str()));
    assert!(runtime.state.in_connection_listing());
    assert!(runtime.state.nav.boundary_gateway.is_none());
}

pub(super) fn assert_filtered(view: &GraphView) {
    let node = view
        .nodes
        .iter()
        .find(|node| node.label.contains("dbService"))
        .expect("Relationship filtering retains class cards");
    assert!(node.within_class.counts.is_empty());
}

fn assert_summary(view: &GraphView) -> (usize, String) {
    let (index, node) = view
        .nodes
        .iter()
        .enumerate()
        .find(|(_, node)| node.label.contains("dbService"))
        .expect("The projected view contains the dbService class");
    let calls = node
        .within_class
        .counts
        .iter()
        .filter(|(classification, _)| classification.kind == RelationshipKind::Call)
        .map(|(_, count)| count)
        .sum::<u64>();
    assert_eq!(calls, 2, "The real fixture calls its internal helper twice");
    assert!(
        view.edges
            .iter()
            .all(|edge| edge.from != index || edge.to != index)
    );
    (index, node.label.clone())
}

fn assert_popover(runtime: &Runtime<State>, label: &str) {
    let elements = runtime.elements();
    let popup = elements
        .iter()
        .find(|element| element.key.as_deref() == Some(POPOVER) && !element.exiting)
        .expect("The within-class control opens its breakdown");
    assert_eq!(popup.role, "dialog");
    assert_eq!(
        popup.label.as_deref(),
        Some(format!("Relationships within {label}").as_str())
    );
    let [x, y, width, height] = popup.rect;
    let [root_x, root_y, root_width, root_height] = elements
        .iter()
        .find(|element| element.key.as_deref() == Some("application"))
        .expect("Main app frame")
        .rect;
    assert!(x >= root_x && y >= root_y);
    assert!(x + width <= root_x + root_width + 1.0);
    assert!(y + height <= root_y + root_height + 1.0);
    assert!(elements.iter().any(|element| {
        element.path.starts_with(&popup.path)
            && element.text.as_deref() == Some("Direct calls")
            && element.visible[2] > 0.0
            && element.visible[3] > 0.0
    }));
}

fn press(runtime: &mut Runtime<State>, key: Key) {
    runtime.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
    runtime.frame(1.0 / 60.0);
}
