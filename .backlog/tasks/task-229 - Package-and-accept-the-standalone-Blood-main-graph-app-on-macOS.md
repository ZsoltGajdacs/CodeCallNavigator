---
id: TASK-229
title: Package and accept the standalone Blood main graph app on macOS
status: To Do
assignee: []
created_date: '2027-01-02T06:31:33Z'
updated_date: '2027-01-02T06:31:44Z'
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
- [ ] #1 Launch CodeCallNavigator Blood.app outside the checkout with bundled engine, Graphviz, resources and notices without developer PATH dependencies. Preserve the Rust installation and profile.
- [ ] #2 After the native graph review passes, open and analyze a real project in the packaged app, explore Project and both boundary maps, search, inspect, refresh and reopen the saved session. Record results and verify independent removal.
<!-- AC:END -->
