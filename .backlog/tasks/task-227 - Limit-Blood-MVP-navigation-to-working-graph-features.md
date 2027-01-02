---
id: TASK-227
title: Limit Blood MVP navigation to working graph features
status: Done
assignee: []
created_date: '2027-01-02T06:31:19Z'
updated_date: '2027-01-02T12:25:27Z'
labels:
  - blood
  - 05-ui
milestone: m-2
dependencies:
  - TASK-205
ordinal: 246000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Keep users in working graph journeys while the source, flowchart and comparison views are deferred.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Menus, shortcuts, hover, double-click and inspector actions cannot open deferred views or empty panes. Hide unavailable actions or disable them with an explanation.
- [x] #2 Project, Files, search, Inspector, Entry Points and both boundary maps remain reachable. Restoring a session with a deferred view opens a usable graph without losing saved data.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Audit mounted controls, desktop actions and saved history. Restrict navigation to MVP views and verify restoration and indirect actions headlessly.
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removed deferred comparison, source and flowchart triggers. The Inspector copies file and line. Added headless checks with enabled engine capabilities and a saved-view fallback round trip. All 18 default stages passed, followed by all four desktop stages including Inspector accessibility after a transient native sheet timeout.
<!-- SECTION:FINAL_SUMMARY:END -->
