---
id: TASK-227
title: Limit Blood MVP navigation to working graph features
status: To Do
assignee: []
created_date: '2027-01-02T06:31:19Z'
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
- [ ] #1 Menus, shortcuts, hover, double-click and inspector actions cannot open deferred views or empty panes. Hide unavailable actions or disable them with an explanation.
- [ ] #2 Project, Files, search, Inspector, Entry Points and both boundary maps remain reachable. Restoring a session with a deferred view opens a usable graph without losing saved data.
<!-- AC:END -->
