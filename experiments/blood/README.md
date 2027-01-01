# Blood rendering experiments

These are three standalone macOS prototypes from TASK-147 through TASK-149.
The five-package implementation lives in [blood](../../blood/). Linux
developers can inspect the code here. Native runs require Apple Silicon
macOS, a logged-in desktop, Metal, Apple command line tools, Blood 0.0.30
and Python 3. The desktop builds fetch the Blood UI packages in their lockfiles.

From the repository root, run a scratch copy so executable files, screenshots
and CSV results stay under the ignored verification directory. Keep each
shader beside its executable.

```sh
unset BLOOD_TOOLCHAIN BLOOD_STD_STORE BLOOD_DB
mkdir -p target/verification
work=$(mktemp -d "$PWD/target/verification/blood-experiments.XXXXXXXX")
cp -R experiments/blood/. "$work/"
"$work/canvas/run.sh"
"$work/canvas-desktop/run.sh" build
"$work/canvas-desktop/run.sh" smoke
"$work/canvas-desktop/run.sh" benchmark
"$work/canvas-desktop/run.sh" open
```

**Canvas** builds Blood geometry as a static library and renders offscreen.
**Canvas Desktop** adds native Blood UI, selection, zoom, panning and a
Metal post-pass. Both synthetic runs pan across 300 cards and 6,000 edges
at 1× and 2×. Each scale gets 10 warmup and 30 measured frames per process
over five launches. Completion includes the GPU wait. These simplified
scenes omit parts of Rune's visual and interaction workload, so the results
cannot establish application performance parity.

**Graph Client** requires the Rust `ccnavigator` CLI and Graphviz `dot` on
PATH. Use `CCNAVIGATOR` and `GRAPHVIZ_DOT` for explicit executable paths.

```sh
"$work/graph-client/run.sh" --build
"$work/graph-client/run.sh"
```

Choose **Open project** and select a copy of an already analyzed checkout.
Use **Find method**, double-click a card to refocus, or choose **Back**.
The overview requests up to 300 nodes and 3,000 edges. Focused views merge
two bounded directional queries and may omit cross-links. Include child
CLI memory when comparing process footprints. Keep graphs, profiles and
captures private.
