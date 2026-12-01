---
id: doc-35
title: Architecture style evidence and acceptance corpus
type: specification
created_date: '2026-11-26T21:33:00Z'
updated_date: '2026-11-27T12:40:00Z'
---
# Saved evidence for architecture recognition

All three analyzers save production nodes, qualified class or container identities, namespaces or paths, and call relationships with resolution and provenance. These relationships show static evidence. The saved generation's exact target selection, including its completeness marker, determines whether Auto is eligible. A solution or reactor remains one selected source even when it contains multiple projects.

| Analyzer | Existing declarations | Gap to close or preserve |
| --- | --- | --- |
| Java | Compiler-attributed types, ancestor names, kinds and annotations aggregated by file. Bytecode invocations and targeted framework bindings. | Save type-owned direct implementations and compiler-resolved type references. Distinguish JPMS and application module declarations if present. |
| C# | Roslyn/CallAtlas file aggregates for namespace, types, interfaces and bases, with separately saved visibility and dispatch. | Require Roslyn symbols for reliable per-type implementations and dependency direction. Changes to upstream extraction belong in checked-in patches. |
| TypeScript | Compiler-backed file aggregates, export identities and call binding. Graph containers may represent files rather than classes. | Save named explicit heritage and compiler-resolved references. Type compatibility alone cannot establish an implementation declaration. Preserve ambiguity when several declarations share a container. |

File-level annotations and repeated names are candidate signals. Never assign them to an arbitrary class in a multi-type file. Native ownership declarations can establish stronger grouping. Business vocabulary and deployment topology may remain unresolved.

| Style | Positive case | Near match | Leave unresolved |
| --- | --- | --- | --- |
| Hexagonal | HTTP adapter calls an application-owned use-case interface; a persistence adapter implements an outbound dependency. | Call chain follows the core but depends directly on SQL infrastructure. | Interface calls with no attributed owner or implementation. |
| Clean / Onion | Adapter depends on use case and core; presenter implements inner-owned output. | Outer adapter and core link both ways. | Role hints from package names alone. |
| Layered | Multiple feature paths depend from presentation through service to persistence. | A repository calls back into presentation. | One unlabeled chain. |
| Vertical Slice | Place and Get have separate endpoint/handler paths and share infrastructure. | One slice calls another slice's internal handler. | Feature folders without corroborating connections or identifiable roles. |
| DDD Bounded Context | Sales and Billing own distinct models; a translator crosses between them. | Separate models are coupled through direct internal references. | Separate packages with no reliable model ownership or contract evidence. |
| Modular Monolith | Two modules cross through an exposed Inventory API and its internal classes. | Checkout directly calls Inventory internals. | Build directories without application cohesion or an API distinction; deployment topology can remain unknown. |

Include a multi-type file with separate interface owners, a shared dependency, multiple entry classes, missing compiler facts and a close Hexagonal/Clean result. Assert that repeated calls and input ordering do not affect scores.

## Corroborated Auto selection

Auto checks connected, resolved operations and compiler-owned declarations. Possible receiver targets remain inspectable and do not establish a signature or a contradiction. Keep raw fit counts for explicit inspection. Ownership heuristics propose groups and compiler evidence corroborates the qualifying operations.

The unit corpus exercises all six styles, including possible-only calls, shared services, self-contained feature handlers, split signature evidence, concrete Hexagonal ingress, typed context bridges, declared module exposure, and ambiguity at the entry coverage threshold. Compiler-backed Java, C#, and TypeScript fixtures exercise the Layered verdict through the saved graph and public CLI. The CLI-backed desktop journey also exercises a structural DDD match and an explained fallback.

A single credible signature with no confirmed contradiction must cover at least half of the recognized production entry classes. A second credible signature causes abstention even if it falls short on coverage. No-entry graphs require a compiler-backed public operation or exposed module API. DDD leaves domain intent unverified and Modular Monolith leaves common deployment unverified.

### Verification of the corroborated rules

The previous Layered matcher could select a graph whose four supporting calls all had possible runtime targets. The new corpus verifies that Auto falls back for that graph and still recognizes two entry operations using a shared business service. It also verifies deterministic assessments, the coverage threshold, direct boundary violations and explained abstention for overlapping signatures.

Run `changes-xfml8kv5` passed the six-style unit corpus, the Java JAX-RS, C# cold and warm, and retained TypeScript compiler-to-CLI cases, and the CLI-backed Boundaries journey for a structural DDD match and explained fallback. The separate native Flow Comparison probe stopped at the previously recorded second-hop source timeout. See TASK-129 for final selector status.
