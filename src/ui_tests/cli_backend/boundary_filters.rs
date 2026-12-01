//! Exercise shared filters across CLI-backed Boundary views.
use super::{
    Preview, Runtime, State, assert_boundary_members, assert_overview_restored, click, settle,
};
use codecallnavigator::model::RelationshipKind::Call;

pub(super) fn verify(runtime: &mut Runtime<State>, first: &str) {
    click(runtime, "graph-filters");
    click(runtime, "filter-calls");
    runtime.update(|state, _| state.close_overlay());
    settle(runtime, State::view_is_current);
    assert_boundary_members(runtime, 13);
    super::within_class::assert_filtered(&runtime.state.graph_view);
    assert!(
        runtime
            .state
            .graph_view
            .edges
            .iter()
            .all(|edge| edge.classification.kind != Call)
    );

    click(runtime, "overview");
    assert_overview_restored(runtime, first);
    settle(runtime, |state| {
        matches!(state.connection_listing.cards[0].preview, Preview::Ready(_))
    });
    let Preview::Ready(view) = &runtime.state.connection_listing.cards[0].preview else {
        unreachable!();
    };
    super::within_class::assert_filtered(view);
    assert!(
        view.edges
            .iter()
            .all(|edge| edge.classification.kind != Call)
    );

    click(runtime, "segment0");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
    assert!(
        runtime
            .state
            .graph_view
            .edges
            .iter()
            .all(|edge| edge.classification.kind != Call)
    );
    click(runtime, "graph-filters");
    click(runtime, "reset-filters");
    runtime.update(|state, _| state.close_overlay());
    settle(runtime, State::view_is_current);
    assert!(
        runtime
            .state
            .graph_view
            .edges
            .iter()
            .any(|edge| edge.classification.kind == Call)
    );
}
