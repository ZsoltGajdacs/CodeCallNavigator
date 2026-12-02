---
id: doc-36
title: Local function flow explanations proposal
type: specification
created_date: '2026-12-02T09:02:16Z'
updated_date: '2026-12-02T09:02:52Z'
---
## Recommendation and review

Use a user-selected, installed local Ollama model via the fixed loopback endpoint. Keep a local executable adapter and a hosted API as future alternatives. A custom executable adds process configuration and trust decisions. A hosted API would require a separate source disclosure, credential and retention decision. CodeGraph owns no provider credentials and initiates no model downloads. The user manages the local server and its configuration. The provider API supports installed-model discovery and a non-streaming structured response. [List models](https://docs.ollama.com/api/tags) · [Generate a chat message](https://docs.ollama.com/api/chat)

The current proposal awaits approval of the provider, whether to allow source excerpts, and the in-memory retention policy.

## Request and disclosure

Enable only for an ordinary analyzed single-function flow. Require a deliberate Explain action and a preview with the selected model and the complete chart context, followed by Generate. The chart-only proposal sends opaque request-local step keys, structural kinds, edge kinds and targets, and a partial-flow flag. Omit source excerpts, authored labels, repository names and paths, artifact IDs, symbol IDs, credentials and unrelated files. Use the fixed loopback address without remote redirects. The local service is a separate process with its own retention behavior.

Bound generation to 64 steps, 128 edges, a 32 KiB request, a 16 KiB response, at most 32 explanations and a 60-second deadline. If the chart exceeds the input bounds, show that it is unavailable for explanation. Cancel on explicit request or when the chart, analysis binding, model or workspace changes. Keep response text in memory for the active chart only. Exclude payloads and output from logs, graph artifacts and persisted settings.

## Anchors and validation

Bind the active request locally to the saved analysis generation or artifact digest, function identity, chart identity and one exact step occurrence per opaque request key. Separate repeated cleanup occurrences even when they share a source span. Snapshot the key allowlist at confirmation. Verify the request identity and active chart binding before displaying any result. Keep revision comparison and expanded flows outside the initial scope.

Require a bounded JSON object containing keyed explanation items. Reject unknown or duplicate keys, malformed or oversized responses, and empty items. Accept a nonempty subset of keys as a labeled partial result. Show results as generated interpretation beside the chart, with navigation to the corresponding existing step. The provider response cannot alter compiler facts, edge labels or graph state. Distinguish cancellation, offline provider, invalid output and timeout. Retry requires an explicit action.

## Verification

Use synthetic charts to exercise repeated spans, partial flow, invalid output, bounds, cancellation and stale completions. A local transport fault probe may test timeouts and malformed output. Validate successful generation against an installed model on a synthetic flow, and exercise the real desktop flow from preview to step navigation.
