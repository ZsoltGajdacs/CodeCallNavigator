//! Snapshot lookup and a held Git child exercise revision pinning and cancellation.
use super::*;
use crate::flow_comparison::{SNAPSHOT_REQUEST_CANCELLED, SnapshotSide};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RefMove {
    Move,
    Reload,
    Pinned,
    DismissSnapshots,
    OpenAfter,
    PickAfter,
    CloseAfter,
    Loaded,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cancellation {
    Arm,
    Find,
    WaitGate,
    Cancel,
    Cancelled,
    LoadFresh,
    DismissSnapshots,
    Loaded,
    Close,
    Closed,
}
impl Driver {
    pub(super) fn ref_move_action(
        &mut self,
        runtime: &mut Runtime<State>,
        step: RefMove,
    ) -> Result<()> {
        match step {
            RefMove::Move => self.external(
                Operation::MoveAfterRef,
                Checkpoint::AfterRefMoved,
                Phase::RefMove(RefMove::Reload),
            )?,
            RefMove::Reload => self.click(
                runtime,
                "comparison-snapshot-after-find",
                Phase::RefMove(RefMove::Pinned),
            ),
            RefMove::DismissSnapshots => self.click(
                runtime,
                "comparison-snapshot-variants-done",
                Phase::RefMove(RefMove::OpenAfter),
            ),
            RefMove::OpenAfter => self.click(
                runtime,
                "comparison-head",
                Phase::RefMove(RefMove::PickAfter),
            ),
            RefMove::PickAfter => self.click(
                runtime,
                &format!("comparison-revision-{}", self.config.reloaded.head_commit),
                Phase::RefMove(RefMove::CloseAfter),
            ),
            RefMove::CloseAfter => self.click(
                runtime,
                "comparison-revisions-done",
                Phase::RefMove(RefMove::Loaded),
            ),
            _ => (),
        }
        Ok(())
    }
    pub(super) fn ref_move_observed(
        &mut self,
        runtime: &Runtime<State>,
        step: RefMove,
    ) -> Result<()> {
        match step {
            RefMove::Pinned
                if runtime.find("comparison-snapshot-variants").is_some()
                    && observation::bound(&runtime.state, &self.config.initial)? =>
            {
                self.report.check("moved_tag_left_selected_commit_pinned");
                self.phase = Phase::RefMove(RefMove::DismissSnapshots);
            }
            RefMove::Loaded if observation::bound(&runtime.state, &self.config.reloaded)? => {
                self.report.check("selected_later_commit_rebound");
                self.select_case(0, Purpose::Reloaded);
            }
            _ => (),
        }
        Ok(())
    }
    pub(super) fn cancel_action(
        &mut self,
        runtime: &mut Runtime<State>,
        step: Cancellation,
    ) -> Result<()> {
        match step {
            Cancellation::Find => self.click(
                runtime,
                "comparison-snapshot-base-find",
                Phase::Cancellation(Cancellation::WaitGate),
            ),
            Cancellation::Cancel => {
                ensure!(
                    before_lookup_pending(&runtime.state),
                    "Before snapshot lookup finished before the held Git read could be cancelled"
                );
                self.click(
                    runtime,
                    "comparison-cancel",
                    Phase::Cancellation(Cancellation::Cancelled),
                );
            }
            Cancellation::LoadFresh => self.click(
                runtime,
                "comparison-snapshot-base-find",
                Phase::Cancellation(Cancellation::DismissSnapshots),
            ),
            Cancellation::DismissSnapshots => self.click(
                runtime,
                "comparison-snapshot-variants-done",
                Phase::Cancellation(Cancellation::Loaded),
            ),
            Cancellation::Close => self.click(
                runtime,
                "comparison-close",
                Phase::Cancellation(Cancellation::Closed),
            ),
            _ => (),
        }
        Ok(())
    }
    pub(super) fn cancel_observed(
        &mut self,
        runtime: &Runtime<State>,
        step: Cancellation,
    ) -> Result<()> {
        let comparison = &runtime.state.flow_comparison;
        match step {
            Cancellation::Arm if !comparison.pending() && comparison.stopped() => {
                self.external(
                    Operation::ArmGitGate,
                    Checkpoint::GateArmed,
                    Phase::Cancellation(Cancellation::Find),
                )?;
            }
            Cancellation::WaitGate => {
                if before_lookup_pending(&runtime.state) {
                    self.external(
                        Operation::WaitGitGate,
                        Checkpoint::GateHeld,
                        Phase::Cancellation(Cancellation::Cancel),
                    )?;
                }
            }
            Cancellation::Cancelled => self.release_cancelled_lookup(&runtime.state)?,
            Cancellation::Loaded => {
                // Latest can settle between the UI poll and this observation.
                // Wait for the UI to publish the catalog or its terminal error.
                if !comparison.pending()
                    && !matches!(comparison.phase, crate::flow_comparison::Phase::Loading)
                {
                    ensure!(
                        observation::bound(&runtime.state, &self.config.reloaded)?,
                        "Fresh snapshot lookup did not retain the committed comparison binding: {:?}",
                        comparison.phase
                    );
                    self.select_case(0, Purpose::Fresh);
                }
            }
            Cancellation::Closed => {
                ensure!(
                    runtime.state.graph.is_none()
                        && !runtime.state.flow_comparison.controls.visible,
                    "Comparison did not return to its no-graph workspace"
                );
                self.report.check("no_graph_returned");
                self.finish(true)?;
            }
            _ => (),
        }
        Ok(())
    }

    fn release_cancelled_lookup(&mut self, state: &State) -> Result<()> {
        let comparison = &state.flow_comparison;
        if comparison.snapshots.pending() || !comparison.stopped() {
            return Ok(());
        }
        ensure!(
            comparison.snapshots.side == Some(SnapshotSide::Base)
                && comparison.snapshots.message == SNAPSHOT_REQUEST_CANCELLED,
            "Before snapshot lookup did not report cancellation"
        );
        ensure!(
            observation::bound(state, &self.config.reloaded)?,
            "Cancelling snapshot lookup discarded the current committed binding"
        );
        self.external(
            Operation::ReleaseGitGate,
            Checkpoint::GateReleased,
            Phase::Cancellation(Cancellation::LoadFresh),
        )
    }
}

fn before_lookup_pending(state: &State) -> bool {
    let snapshots = &state.flow_comparison.snapshots;
    snapshots.side == Some(SnapshotSide::Base) && snapshots.pending()
}
