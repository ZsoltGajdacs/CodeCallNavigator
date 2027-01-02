---
id: TASK-229
title: Package and accept the standalone Blood main graph app on macOS
status: Done
assignee: []
created_date: '2027-01-02T06:31:33Z'
updated_date: '2027-01-02T12:55:23Z'
labels:
  - blood
  - packaging
milestone: m-2
dependencies:
  - TASK-228
ordinal: 248000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Enable local use alongside Rust before full distribution work in TASK-210. No publication, default switch or performance qualification.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Launch CodeCallNavigator Blood.app outside the checkout with bundled engine, Graphviz, resources and notices without developer PATH dependencies. Preserve the Rust installation and profile.
- [x] #2 After the native graph review passes, open and analyze a real project in the packaged app, explore Project and both boundary maps, search, inspect, refresh and reopen the saved session. Record results and verify independent removal.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Assemble a signed local bundle with isolated storage, bundled Graphviz, engine, fonts, language tools and corresponding notices. Verify it from a new path using system PATH. Exercise the project, both maps, search, Inspector, refresh, persistence, restart and removal on a disposable installation.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The first copy-only launch caught a missing sidecar checksum dependency. Rebuilt and verified with only CodeCallNavigator Blood.app in a fresh directory, a disposable HOME and /usr/bin:/bin. Bundled CLI, TypeScript adapter, Node, worker, Graphviz, fonts and notices were present. The host SDK for other project types is still a project requirement. A disposable release-profile acceptance build instrumented the mounted production shell to drive the real project picker, analysis, double Shift lookup and click, Inspector, Back, Files, filters, invocation, boundary, card expansion, style and refresh journeys in the relocated app. The test build exited, reopened Boundaries with the same graph, reloaded and saved Layered. Replaced that test copy with the unmodified signed product, checked it opened the same private session without developer PATH and preserved its selection. Separate strict signature and relocated dot checks passed on two launches. Removed only the throwaway copy, verified its database still existed, then removed that isolated profile. Rust catalog digest matched before and after. Production contains no event driver. Local ad hoc signing only. The build directory contains a source manifest for verification. The app alone can move. Profile is Library/Application Support/CodeCallNavigatorBlood under the current home. Delete that profile separately only when explicitly discarding Blood data.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Built and verified the side-by-side macOS bundle. Added a native launcher and local packaging command. Sealed analyzer checksums inside Resources after signing helpers, preserving older external manifests. A relocated signed copy passed isolated launch, Graphviz, reopen, profile and removal checks. The final selector passed 18 default and 4 desktop stages.
<!-- SECTION:FINAL_SUMMARY:END -->
