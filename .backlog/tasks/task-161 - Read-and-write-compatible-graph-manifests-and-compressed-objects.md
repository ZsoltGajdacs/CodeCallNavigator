---
id: TASK-161
title: Read and write compatible graph manifests and compressed objects
status: Done
assignee:
  - '@codex'
created_date: '2026-12-27T19:02:28Z'
updated_date: '2026-12-30T12:39:28Z'
labels:
  - blood
  - 01-core
milestone: m-1
dependencies:
  - TASK-153
  - TASK-158
  - TASK-160
references:
  - crates/codecallnavigator-core/src/artifact/storage
  - crates/codecallnavigator-core/src/artifact/validation.rs
  - docs/graph-contract.md
  - docs/graph.schema.json
  - docs/graph.manifest.schema.json
documentation:
  - doc-37
ordinal: 181000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Existing saved graphs must remain useful throughout parallel operation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cross-read Rust and Blood structure and flow objects, manifests and supported legacy cases. Compare canonical ordering and exact bytes where required, Zstandard level 9 and BLAKE3 generation digests.
- [x] #2 Round trips preserve metadata, diagnostics, architecture, provenance, source ownership and flow order. Reject tampering, malformed IDs, wrong version and truncated objects before use.
- [x] #3 Record the standard-library versus native codec decision, pinned dependencies, portable paths and replacement tests.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Link the reference case and verification result to the parity inventory. Record unresolved differences and any custom implementation that needs a replacement test.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Use the isolated TASK-158 and TASK-160 implementations after Linux parity. Keep object parsing, catalogue agreement, validation, canonical ordering, digest and decompression in core. Bind a pinned Zstandard 1.5.7 streaming level 9 writer at the engine boundary, with a narrow allowlist and upstream provenance, because the standard encoder lacks compression levels. Compare compressed objects and manifest bytes, both read directions, legacy inputs, truncation, corruption and path failures. Promote and rerun independently after prerequisites land.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From 5b4fdab, development passed. Mac full headless setup 8.4s, compilation 547.6s, tests 813.4s, cleanup 49.8s, other 465.2s. Offline Linux setup 6.1s, compilation 33.8s, tests 72s and cleanup 0.3s. Three desktop checks deferred to TASK-151 and TASK-216.

Blood 0.0.26 substitution review (TASK-221)

Keep the native encoder until the standard Zstandard encoder exposes the required compression level and streaming frame settings and reproduces canonical bytes, bounds and digests in both directions.

Blood 0.0.28 substitution review (TASK-223)

Evaluate std.compress.zstd.compress_options_with_scratch_into using content_size None and reusable scratch. EncodeOptions still lacks level selection. Require canonical level-9 bytes, digest parity and cross-reader tests before retiring the writer.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added canonical Blood artifact decoding, encoding and validation with pinned level 9 streaming compression. Both readers accepted identical published bytes and rejected damaged objects.
<!-- SECTION:FINAL_SUMMARY:END -->
