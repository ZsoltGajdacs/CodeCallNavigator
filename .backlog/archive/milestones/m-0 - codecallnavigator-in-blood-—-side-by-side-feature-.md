---
id: m-0
title: "CodeCallNavigator in Blood — side-by-side feature and visual parity"
---

## Description

Rebuild CodeCallNavigator alongside the working Rust application on develop. Deliver a complete Blood core, engine and CLI, independent MCP package and native desktop with the reference feature set, visual quality and interaction behavior. Keep the two products runnable through acceptance. Replacing the default installation, publishing and removing Rust are separate decisions.

## Reference and scope

Start from cd964c4d64113d12120916115a4da9db5830884dfd9bc9e1713c6d6686dde51b plus the planning-time working changes. The local 36-file overlay manifest has SHA-256 6c3c453ccbbfc9272a4bca438299c24834cd528891fcdf723ad5413ce150f927. Capture the reference before drift. TASK-146 is an opt-in candidate with open design and compatibility checks. Keep its behavior distinguishable from the committed baseline. Reconcile later decisions explicitly. Record differences among current code, documentation and older packages. TASK-147 through TASK-149 are experiments, not UI specifications or parity evidence. Track delivered behavior of TASK-144 and TASK-145 independently of their open release work.

## Inside-out delivery

1. Establish an isolated Blood workspace and freeze examples, then implement the shared model, graph, flow, evidence, artifacts and storage. Require Rust and Blood to read each other's outputs before moving outward.
2. Build the standalone Blood engine and CLI on that core. Exercise the four compiler-backed languages, saved analyses, sessions, refresh and comparisons with the current Rust desktop and external consumers.
3. Build the isolated Blood MCP and agent integration. Prove process and package independence. Finish the headless distribution before desktop work.
4. Implement desktop process integration, state, projection, navigation and geometry without new UI. Prove generation consistency, recovery and layout with recorded journeys and real CLI processes.
5. Build the native UI last. Match the Rune reference screen by screen, then verify the packaged product, resource use and visual and interaction quality on Apple Silicon. Keep Rust available for rollback.

## Ownership and simplification

Use a parallel blood/ subtree with independently buildable core, engine, desktop and MCP packages. Desktop and engine may depend on core. Desktop obtains analyzed data only through the engine executable. MCP uses only the public CLI and owns validation and child lifetime, including in tests. No production delegation to the Rust application, core or engine at completion. Existing external compilers and pinned language workers remain behind their current contracts. Reimplement application decisions in Blood. Keep platform bindings small.

Give each invariant one owner. Use one identity mapping, one relationship model for graph and flow, one analysis pipeline for all entry points, one generation-bound desktop query context and one display geometry for drawing and hit testing. Preserve complete semantic selections before presentation paging. Separate pure decisions from effects. Avoid speculative extension frameworks and duplicated business logic in native glue.

## Changing Blood APIs

Pin compiler, standard library and package revisions. At the owning task and each stage exit, check actual standard facilities against the pinned version and the same behavior, performance and failure cases. Keep an exception register for necessary custom code with owner, reason, narrow boundary, upstream capability to watch, comparison test and removal condition. Revisit at toolchain updates. Adopt equivalent standard APIs when demonstrated, remove the superseded path and keep rollback reproducible. Do not fork upstream without recorded patches. No dependence on an unreleased feature.

## Completion evidence

Each task owns tests at the cheapest reliable layer and updates the parity inventory. Exercise failures, recovery and real boundaries. Use the repository selector, isolated copies and ignored evidence. Record unavailable checks honestly. Keep private graphs and paths out of versioned records. Visual work needs paired Rust and Blood captures and native input checks, including light and dark, backing scales, resizing and reduced motion. Finish with no unexplained differences or missing journeys. Record any accepted exception explicitly. No fixed rollout date or speedup is assumed.
