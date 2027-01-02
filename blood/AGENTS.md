# Blood rebuild

Follow the root instructions. Use milestone m-1 and Backlog docs 37 and 38
for Rust reference behavior and parity cases. Implement from core outward.
Keep the Rust application runnable throughout.

- `ccn_core` owns shared contracts and graph semantics without app dependencies.
- `ccn_engine` uses core and owns CLI, analysis and persistence effects.
- `ccn_mcp` talks to the CLI over its public protocol with no package imports.
- `ccn_desktop` uses core for desktop preparation, scoring and state. Keep
  decisions testable without a window. Invoke the engine as a process.
- `ccn_ui` imports desktop only and owns presentation and native input.

Use only the Blood standard library and Anomaly-maintained first-party
extensions for external Blood dependencies, including tests and transitive
packages. Follow the root Blood dependency policy when updating locks.

Keep each temporary Blood workaround small. Record the missing upstream
feature, removal condition and behavior test in the owning Backlog task.
Use experiments/blood only as historical reference. Keep private project
data and screenshot evidence out of Git.

Run the root selector from the repository root. On Linux use cloud-unit
while developing and cloud before handoff as documented in AGENTS.md at
the root. Register new checks in the inventory. Keep native tests separate
from portable unit and integration components. Record missing coverage
and pass the original comparison base to the macOS runner.

Use Blood headless windows for all UI tests that can run offscreen. Drive
mounted controls through posted host events and use `present_offscreen` for
rendering. Check scene accessibility and layout directly. Open a window only
when the assertion absolutely requires AppKit, such as a platform accessibility
bridge, system dialog or full-screen transition. Document that dependency and
isolate the smallest possible check behind `--desktop-only`.
