---
id: TASK-198
title: Restore freshness, automatic refresh and recovery controls
status: Done
assignee:
  - codex
created_date: '2026-12-27T19:06:15Z'
updated_date: '2026-12-31T07:30:16Z'
labels:
  - blood
  - 05-ui
milestone: m-1
dependencies:
  - TASK-197
references:
  - src/view/automatic_refresh.rs
  - src/view/freshness_diagnostics.rs
  - src/view/activity_details.rs
  - docs/graph-freshness.md
ordinal: 218000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep the user in control of saved changes and analysis authorization.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Match all validity indicators separately from session progress. Exercise details, copy, retry verification, reload saved graph, opt-in before and after generation, cancel attempt and disable.
- [x] #2 Verify a real saved edit, build failure, recovery, changed target selection and generation replacement. Ensure no automatic analysis without the reference opt-in.
- [x] #3 Compare banners, details, action availability and text overflow in both themes with long paths and narrow layouts.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Prepare freshness independently from session progress in desktop. Preserve generation and selected-target scope, capability, bounded diagnostics, quoted verification command and reason filtering. Check the Rust status matrix and authorization lifetime.
2. Present status, generation notice, current attempt and selectable details in the existing activity UI. Bind copy, retry, reload, explicit session opt-in, cancellation and disable to the painted revision. Follow the Rust direct opt-in button without an extra modal.
3. Exercise real saved and pre-generation edits on both CLIs, cancellation, failure, recovery, changed targets and generation replacement. Test stale input rejection and negative authorization cases.
4. Pair light and dark captures for narrow and wide layouts, including long diagnostics. Verify native controls and both Linux phases, document differences and results in docs 37 and 38.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Blood 0.0.28 substitution review (TASK-223)

Use native confirmation only for explicit refresh decisions. A stale alert completion must never restart work on a different project. Check disabled automatic refresh and recovery after cancellation.

Started from 2129ee7 after TASK-197 passed all four deferred native checks. TASK-215 is verifying in an independent checkout.

Rust uses a direct opt-in button. Kept the same interaction and guarded consent by displayed revision and same-batch command order. No deferred alert is necessary. First development run ykmh8frt confirmed the missing freshness component. Initial controls passed kc81knif (191 desktop and 37 UI). Native 4gjpi_sk exposed panel offsets of 4 pt on stale and replacement states and 3 pt on long diagnostics in both themes. Review also exposed hidden retry after disconnect with a newer graph, hidden failure before first publication and stale manual feedback. Reproduced all three in tk3fpxma and fixed them. Development 8mg34wcd passed 193 desktop and 38 UI cases. Updated the TypeScript fixture expectation because the symlinked external SDK is outside observed scope. Rechecking real consumers and native geometry.

Both engines confirmed Graph ready rather than Graph up to date in the initial Linux fixture (bshovdbk). With that assertion corrected, arm64 Linux snapshot 1da49f4a from 2129ee7 passed cloud-unit lhl8kvr4 4/4 (setup 4.40 s, test 30.10 s, cleanup 0.12 s) and cloud 017cidty 16/16 (setup 32.62 s, compilation 406.31 s, tests 989.13 s, cleanup 1.60 s). The 185 real integration tests include saved consent, stale and external generation, changed target revoke and re-enable, cancellation and recovery on both engines. Corrected panel geometry passed paired captures in eq391_uz. Windowed checks deferred on lock. Development _991_4gq passed 194 desktop and 40 UI cases including Cmd-C on a selected entry and cancellation of manual work pending monitor shutdown.

Mac arm64 from 2129ee7 to snapshot 1da49f4a, final changes-xhqiz9_n passed all 36 non-windowed stages, including both real-engine refresh journeys, all 170 selected Python integrations and paired native captures. Setup 33.06 s, compilation 1020.38 s, tests 1191.11 s, cleanup 16.13 s, other 173.68 s. Four desktop gates deferred on lock.

Combined Linux arm64 cloud-unit pn8wwyus passed all four stages on cfa8dc74 (1da49f4a plus the 12 TASK-215 files from da589302). All 196 desktop and 42 UI cases passed. Setup 2.95 s, tests 16.80 s and cleanup 0.06 s. See docs 37 and 38 for current copy granularity and remaining verification.

Desktop-only changes-sj9tjudq passed 7/7 stages on the original Mac build with base 2129ee7 including all four deferred native checks. Setup 4.85 s, no rebuild, tests 201.72 s, cleanup 1.37 s.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Restored input validity, explicit session authorization, retry, reload, cancellation and diagnostic copy. Real saved edits and target changes passed on both CLIs. Paired light and dark captures met layout checks. All selected Linux and macOS checks passed. See docs 37 and 38 for diagnostic selection granularity and follow-up.
<!-- SECTION:FINAL_SUMMARY:END -->
