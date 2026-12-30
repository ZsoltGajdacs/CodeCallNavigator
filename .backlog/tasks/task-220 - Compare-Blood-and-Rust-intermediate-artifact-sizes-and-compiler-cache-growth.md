---
id: TASK-220
title: Compare Blood and Rust intermediate artifact sizes and compiler cache growth
status: Done
assignee:
  - '@codex'
created_date: '2026-12-28T15:29:12Z'
updated_date: '2026-12-30T12:40:28Z'
labels:
  - blood
  - 02-engine
milestone: m-1
dependencies:
  - TASK-164
references:
  - tools/verification/blood_build.py
  - tools/verification/suites.py
  - tools/verification/category_cleanup.py
  - tests/test_blood_parity.py
documentation:
  - doc-37
  - doc-38
ordinal: 184500
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rust build directories can accumulate substantial disk usage during everyday development. Existing verification combines outputs from different tools, disables Cargo incremental compilation and cleans between runs. Its cleanup totals cannot establish how much each compiler retains across edits. Use the paired core workloads from TASK-164 as a comparable baseline for the engine phase.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Run equivalent Blood and Rust development builds on the same host and revision. Record compiler versions, dependency pins, build scope, profiles and cache settings. Enable Cargo incremental compilation and verify Blood reuses its compiler store.
- [x] #2 Compare a clean build, a no-change rebuild and repeated successful incremental builds with equivalent deterministic edits. Include local implementation edits and shared API edits, preserve state between builds and report checkpoints through at least 100 edits.
- [x] #3 Report per-tool intermediate artifacts, compiler caches, native build outputs, shared dependency downloads and final binaries separately without double counting. Include peak disk usage during builds, retained bytes at each checkpoint, growth per edit and bytes reclaimed by cleanup. Identify any unattributable bytes.
- [x] #4 Publish a side-by-side table and growth chart with rebuild times and disk usage. Explain whether growth stabilizes, flag workload differences and provide a reproducible headless selector command. Keep raw measurements in ignored output and verify cleanup affects only benchmark-owned files.
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Keep the method, results and unresolved differences in TASK-220 with a reference to the Blood parity inventory (doc-37), per the task-only delivery request.
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Build the TASK-164 paired probes in disposable workspaces, track disk use and elapsed time across 100 matched edits, clean up owned outputs, and publish the comparison in this task only.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scope agreed for this run: TASK-220 is the sole deliverable. Use a task-local headless command for the paired benchmark. Leave the verification selector and parity inventory unchanged and skip test suites.

### Measured results

| Build wall time | Blood | Rust |
|---|---:|---:|
| Clean | 17.925 s | 13.927 s |
| First unchanged | 0.443 s | 0.048 s |
| Unchanged after 100 | 0.454 s | 0.052 s |
| Local median | 0.900 s | 2.005 s |
| API median | 1.326 s | 2.181 s |
| All median | 0.905 s | 2.011 s |
| 100 edited builds combined | 98.565 s | 204.273 s |

Allocated storage in MiB. Cache includes reusable objects and the standard archive for Blood. Rust cache here counts incremental files beyond hard links already attributed to build outputs.

| Step | Blood total | Rust total | Blood cache | Rust cache | Blood build (s) | Rust build (s) |
|---|---:|---:|---:|---:|---:|---:|
| cold | 124.750 | 848.371 | 117.113 | 207.246 | 17.925 | 13.927 |
| warm | 124.754 | 848.371 | 117.117 | 207.246 | 0.443 | 0.048 |
| 1 | 125.895 | 834.270 | 118.258 | 193.332 | 0.852 | 1.981 |
| 10 | 139.438 | 839.574 | 131.801 | 194.062 | 1.298 | 2.225 |
| 20 | 139.562 | 841.699 | 131.926 | 194.055 | 1.303 | 2.139 |
| 25 | 149.590 | 842.516 | 141.953 | 193.805 | 1.344 | 2.161 |
| 30 | 139.887 | 843.020 | 132.250 | 193.242 | 1.346 | 2.157 |
| 40 | 140.258 | 845.590 | 132.621 | 193.680 | 1.316 | 2.166 |
| 50 | 140.598 | 847.848 | 132.961 | 193.805 | 1.313 | 2.179 |
| 60 | 140.625 | 849.730 | 132.988 | 193.555 | 1.306 | 2.175 |
| 70 | 159.582 | 852.238 | 151.945 | 193.930 | 1.376 | 2.183 |
| 75 | 150.566 | 853.430 | 142.930 | 194.055 | 1.321 | 2.171 |
| 80 | 161.613 | 853.871 | 153.977 | 193.430 | 1.319 | 2.162 |
| 90 | 161.312 | 856.316 | 153.676 | 193.742 | 1.336 | 2.173 |
| 100 | 154.359 | 859.684 | 146.723 | 193.688 | 1.323 | 2.261 |
| end | 154.359 | 859.684 | 146.723 | 193.688 | 0.454 | 0.052 |

Growth relative to the first unchanged build, in MiB. Each column represents one edit in order, left to right. Both rows use the same scale. Each step is 10 MiB, from ▁ below −10 to █ at +50 or higher.

```text
Blood ▃▃▃▃▃▃▃▃▄▄▄▄▅▅▅▃▃▄▄▄▄▄▅▅▅▅▃▄▄▄▄▄▅▅▅▅▅▄▄▄▄▄▅▅▅▅▅▆▄▄▄▄▅▅▅▅▅▆▆▄▄▄▅▅▅▅▅▆▆▆▄▅▅▅▅▅▅▆▆▆▆▅▅▅▅▅▆▆▆▆▆▇▅▅▅▅▅▅▅▅
Rust  ▁▁▁▁▁▁▁▁▁▂▁▁▁▁▂▁▁▁▁▂▂▁▂▁▂▁▂▁▂▂▂▁▂▁▂▂▂▂▂▂▂▂▁▂▂▂▂▃▂▂▂▂▂▂▃▃▂▂▂▃▃▃▂▃▃▃▃▃▂▃▃▃▃▂▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▃▄
```

| Storage | Blood | Rust |
|---|---:|---:|
| Sampled peak | 164.977 MiB | 881.457 MiB |
| Growth over 100 edits | 29.605 MiB | 11.312 MiB |
| Net growth per edit | 0.296 MiB | 0.113 MiB |
| Last 25 edits per edit | 0.152 MiB | 0.250 MiB |
| Logical file sizes at cleanup | 148.151 MiB | 842.456 MiB |
| Removed at cleanup | 161,857,536 bytes | 901,443,584 bytes |

### Where the space went

| Final allocation, MiB | Blood | Rust |
|---|---:|---:|
| Compiler store or incremental data | 111.227 | 193.688 |
| Objects and receipts (Blood) or remaining Cargo intermediates including dependencies, metadata and build tools (Rust) | 29.430 | 611.461 |
| Cached standard archive and supporting files | 6.055 | Outside measured target |
| Other cache files, unassigned | 0.012 | Included in intermediates |
| Native project and dependency outputs | 2.609 | 15.762 |
| Linked probe | 5.027 | 38.773 |
| Total excluding linked probe | 149.332 | 820.910 |

The rows above partition the totals, with rounding. The native Rust subset was 16,527,360 bytes across three checks. Shared inputs stayed unchanged before and after cleanup. Blood packages occupied 26.203 MiB. Cargo registry archives occupied 151.652 MiB, unpacked sources 1,003.668 MiB and Git inputs 332.504 MiB. These host-wide caches include unrelated projects and are excluded from the comparison.

Neither series establishes a plateau. Blood objects and receipts grew from 10.063 to 29.430 MiB. The store periodically shrank, including a 17.73 MiB drop in total allocation at edit 16. Rust started with a much larger footprint. Its build intermediates grew by 24.871 MiB while incremental allocation fell by 13.559 MiB. Endpoint growth depends on the cleanup cycle. Keep the two build trees separate and measure again with the full engine before projecting long-term disk needs.

The recorder completed 103 builds per tool, then checked workspace identity and open files with lsof and removed only its disposable root. The root was absent afterward. Raw logs and measurements stayed under ignored `target/verification/t220/`. The recipe below folds the separate object and native-file accounting into the recorder and makes hard-link attribution order explicit.

### Workload and accounting

- The TASK-164 paired probes from [the parity inventory](<../docs/testing/doc-37 - Blood-parity-inventory-and-Rust-reference.md>) were built on 2026-12-28 at `ec3d66749ae8ff3f671978cc0650cb3e09ce55203d65a8c1b690767868e8e316` on one Apple M4 Pro, arm64, macOS 27.2.1, Apple clang 21.0.0. This measures compilation and linking only. No graph runs or test suites.
- Blood 0.0.25 (store e480e909), default frozen build of `differential.main`, private XDG cache and BLOOD_DB, verdict cache disabled, daemon override unset. The frozen regex, xml and yaml packages use commit `427981f4d5a53da52eaa1f70b75170bd23c2de46` from `blood/package.lock`. The probe imports core and engine helpers. Its first build includes 13.076 s of workspace and native staging (SQLite, Zstd and storage), then 4.849 s to build. Later edits reuse those archives. The same memo.pack inode and 36,397,564-byte file persisted across builds. The first no-change build added 4 KiB.
- Rust and Cargo 1.100.0, frozen `incident` example of the isolated core crate, default dev profile with debug info, `CARGO_INCREMENTAL=1`, private target. Offline pruning retained 69 package records, each checked against the root Cargo.lock including source and checksum. Source copying and lock pruning precede timing. Cargo builds dependencies and native code inside its timed build. The two toolchains have different debug information, dependency sets and native staging. This comparison applies to these workflows, with no inference about the whole desktop or release builds.
- Start from empty outputs with existing dependencies. Run serially, Blood first for clean and unchanged builds and even edits, Rust first for odd edits. Edit i adds or updates an internal walk limit of 1000+i in both cores, except every fifth edit renames the public multi_neighborhood function and all callers with suffix _i. Keep all earlier changes and outputs. Finish with one unchanged build. One series per compiler. Report wall time, excluding source edits and checkpoint scans.
- Count file allocation in bytes (512 × st_blocks), once per device and inode. Rust build outputs take precedence over incremental hard links. Separate C archives and objects from Rust .rcgu.o files under Cargo build directories. Blood cache totals include its compiler store, objects with receipts and cached standard archive. Exclude source copies and shared downloads. Sample output and temporary directories every 100 ms plus build boundaries. Peaks are lower bounds and sampling adds overhead. Filesystem metadata, APFS shared extents, OS caches and writes outside the measured roots cannot be attributed. Cleanup figures are removed file allocations, not a system free-space delta.

### Headless reproduction

Use the measured source revision and pinned tools on macOS with the shared packages already present. From the repository root, select the paired benchmark below from this task record. Use Python 3.13 with the verification dependencies. No changes to the project selector are required.

```sh
mkdir -p target/verification
run=$(mktemp -d target/verification/task220.XXXXXX)
awk '/^```python$/{p=1; next} /^```$/{p=0} p' .backlog/tasks/task-220\ -\ *.md > "$run/bench.py"
.venv-verification/bin/python -u "$run/bench.py" > "$run/log" 2>&1
```

<details>
<summary>Paired build recipe and JSONL recorder</summary>

```python
from pathlib import Path as P
import stat, os, sys, shutil, tempfile, subprocess as sp, time, threading, json, re, collections
root = P.cwd()
sys.path.insert(0, str(root / 'tools'))
from verification.blood_build import probe_workspace, blood_environment, packages
out = P(__file__).resolve().parent

def shared():
    c = P.home() / '.cargo'
    for d in [c / 'registry/cache', c / 'registry/src', c / 'git', P.home() / '.cache/blood/v1/pkgs']:
        if d.exists():
            print(d.name, sp.check_output(['du', '-sk', d]).split()[0])
shared()
base = P(tempfile.mkdtemp(prefix='ccn220-', dir='/private/tmp'))
print(base)
ident = base.stat().st_ino
b, r = (base / 'B', base / 'R')
for d in (b, r):
    (d / 'tmp').mkdir(parents=True)
rc = r / 'crates/codecallnavigator-core'
shutil.copytree(root / 'crates/codecallnavigator-core', rc)
shutil.copytree(root / 'docs', r / 'docs')
shutil.copyfile(root / 'Cargo.lock', rc / 'Cargo.lock')
rust_env = dict(os.environ, CARGO_TARGET_DIR=str(r / 'target'), CARGO_INCREMENTAL='1', TMPDIR=str(r / 'tmp'))
sp.run('cargo tree --offline --depth 0'.split(), cwd=rc, env=rust_env, check=True)
assert packages(rc / 'Cargo.lock') <= packages(root / 'Cargo.lock')
print(len(packages(rc / 'Cargo.lock')))
bc = b / 'probe-workspace'
exe = {b: b / 'probe', r: r / 'target/debug/examples/incident'}

def measure(d):
    stack = [d / 'tmp', d / 'target'] if d == r else [d / 'tmp', d / 'cache', bc / 'engine/native', b / 'probe', bc / '.blood']
    seen = set()
    totals = collections.Counter()
    while stack:
        p = stack.pop()
        try:
            s = p.lstat()
            if stat.S_ISDIR(s.st_mode):
                stack.extend((p / x for x in sorted(os.listdir(p), reverse=True)))
                continue
            key = (s.st_dev, s.st_ino)
            if key in seen:
                continue
            seen.add(key)
            a = str(p.relative_to(d))
            cat = 'other'
            if p == exe[d] or re.fullmatch('target/debug/examples/incident-[a-f0-9]+', a):
                cat = 'exe'
            elif a.startswith('cache/blood/objs/'):
                cat = 'objects'
            elif a.startswith('cache/blood/toolchain/'):
                cat = 'std'
            elif a.startswith(('cache/', 'target/debug/incremental/')):
                cat = 'cache'
            elif a.startswith('probe-workspace/engine/native/') or (a.startswith('target/debug/build/') and p.suffix in ['.a', '.o'] and (not p.name.endswith('.rcgu.o'))):
                cat = 'native'
            elif a.startswith('tmp/'):
                cat = 'tmp'
            totals[cat] += s.st_blocks * 512
            totals['logical'] += s.st_size
        except (FileNotFoundError, NotADirectoryError):
            pass
    totals['disk'] = sum(totals.values()) - totals['logical']
    return totals

def build(d, n):
    stop = threading.Event()
    samples = [measure(d)['disk']]

    def poll():
        while not stop.wait(0.1):
            samples.append(measure(d)['disk'])
    t = threading.Thread(target=poll)
    t.start()
    start = time.monotonic()
    stage = 0
    try:
        if d == b:
            os.environ['TMPDIR'] = str(b / 'tmp')
            if n == 'cold':
                probe_workspace(b)
                stage = time.monotonic() - start
            cmd = ['blood', 'build', 'differential.main', '--frozen', '-o', exe[b]]
            env = blood_environment(b / 'cache')
        else:
            cmd = 'cargo build --frozen --example incident'.split()
            env = rust_env
        sp.run(cmd, cwd=bc if d == b else rc, env=env, check=True)
        elapsed = time.monotonic() - start
    finally:
        stop.set()
        t.join()
    x = measure(d)
    row = dict(tool=d.name, n=n, sec=elapsed, stage=stage, peak=max(*samples, x['disk']), **x)
    print(row)
    with (out / 'data.jsonl').open('a') as f:
        print(json.dumps(row), file=f)

def change(d, i):
    cwd = bc if d == b else rc
    if i % 5:
        p = cwd / ('core/traversal.blood' if d == b else 'src/graph.rs')
        s, k = re.subn('distance >= depth(?: \\|\\| distance >= \\d+)?', f'distance >= depth || distance >= {1000 + i}', p.read_text())
        assert k == 1
        p.write_text(s)
    else:
        for p in cwd.rglob('*.blood' if d == b else '*.rs'):
            s, k = re.subn('\\bmulti_neighborhood(?:_\\d+)?\\b', f'multi_neighborhood_{i}', p.read_text())
            if k:
                p.write_text(s)
for n in ['cold', 'warm', *range(1, 101), 'end']:
    for d in (r, b) if isinstance(n, int) and n % 2 else (b, r):
        if isinstance(n, int):
            change(d, n)
        build(d, n)
shared()
print('before cleanup', measure(b), measure(r))
if base.stat().st_ino != ident or base.is_symlink():
    raise RuntimeError('Ownership changed')
check = sp.run(['lsof', '-nP', '+D', base], capture_output=True)
if check.returncode != 1 or check.stderr or check.stdout:
    raise RuntimeError('Cannot prove inactivity')
shutil.rmtree(base)
print('removed', not base.exists())
```

</details>

### TASK-221 repeat on Blood 0.0.26

Reused the recipe above on macOS 27.2.1 arm64 from develop 3a495ad plus the paused TASK-169 working changes and TASK-221 pins. Blood 0.0.26 (store 33f2e756, packages 5e39bf1df33b) and Rust 1.100.0, frozen builds, 69 Cargo package records. The engine probe now includes process supervision and analysis work. Compare workflows on this revision. Differences from the earlier run cannot be attributed solely to the compiler.

| Wall time | Blood | Rust |
|---|---:|---:|
| Clean | 17.729 s | 14.763 s |
| First unchanged | 0.675 s | 0.090 s |
| Local median | 0.705 s | 2.059 s |
| Shared API median | 1.526 s | 2.235 s |
| All edits median | 0.710 s | 2.069 s |
| 100 edits total | 89.086 s | 209.673 s |
| Final unchanged | 0.405 s | 0.057 s |

Blood clean time includes 13.380 s of preparation. Each tool reused its isolated outputs across 80 local and 20 API edits. Allocated MiB include the executable. Cache uses the original table definitions.

| Checkpoint | Blood | Rust | Blood cache | Rust incremental |
|---|---:|---:|---:|---:|
| Clean | 84.176 | 848.180 | 76.598 | 207.055 |
| Unchanged | 84.180 | 848.180 | 76.602 | 207.055 |
| 10 | 107.816 | 839.512 | 100.238 | 194.000 |
| 25 | 133.629 | 841.953 | 126.051 | 193.242 |
| 50 | 185.031 | 847.785 | 177.453 | 193.742 |
| 75 | 192.113 | 852.805 | 184.535 | 193.430 |
| 100 and final unchanged | 164.480 | 860.250 | 156.902 | 194.254 |
| Peak sampled during build | 211.730 | 874.859 | | |

Growth after warm-up was 80.301 MiB for Blood and 12.070 MiB for Rust, averaging 0.803 and 0.121 MiB per edit. Blood shrank after edit 75. Neither series establishes steady state. Blood retained 159.527 MiB excluding the 4.953 MiB binary, including 2.625 MiB native. Rust retained 821.477 MiB excluding the 38.773 MiB binary, including 15.762 MiB native. Shared inputs stayed unchanged. All 206 builds succeeded. After checking ownership and inactivity, cleanup removed 172,470,272 and 902,037,504 allocated bytes respectively. Raw JSONL and output stay under ignored target/verification/t221/.

### TASK-223 repeat on Blood 0.0.28

macOS 27.2.1 arm64, develop 5a53714 plus TASK-223 SDK changes. Blood 0.0.28 (#43475fb3, store b6a0044a, packages c3b7430d145e), rustc and Cargo 1.100.0, Apple Clang 21. Same paired frozen probe recipe, alternating order for edits, 80 local edits and 20 shared API renames. Use the current probe_workspace and blood_environment helpers. Use a fresh cache outside the checkout. All 206 builds passed. Source and native preparation changed since TASK-221, so this compares current workflows and cannot isolate compiler effects.

| Wall seconds | Blood | Rust |
|---|---:|---:|
| Clean | 21.711 | 16.791 |
| First unchanged | 0.382 | 0.057 |
| Local median | 0.658 | 2.159 |
| Shared API median | 1.644 | 2.340 |
| All edits median | 0.665 | 2.175 |
| All edits combined | 87.098 | 222.492 |
| Final unchanged | 0.381 | 0.058 |

Blood clean includes 15.370 s of native preparation. To collect peak resident memory, launch each build via Popen, reap with os.wait4(pid, 0), set returncode from the exit status and divide Darwin ru_maxrss by 1048576. Command high-water marks in MiB (Blood / Rust) were 991.328 / 1546.969 clean, 272.477 / 741.102 median edit and 857.047 / 773.750 maximum edit. These exclude separate Blood staging and do not measure simultaneous whole-tree RSS.

Allocated MiB with the same hard-link attribution as above.

| Checkpoint | Blood total | Rust total | Blood cache | Rust incremental |
|---|---:|---:|---:|---:|
| Clean | 97.508 | 850.160 | 89.617 | 207.305 |
| First unchanged | 97.512 | 850.160 | 89.621 | 207.305 |
| 10 | 102.422 | 841.320 | 94.531 | 194.062 |
| 25 | 106.164 | 843.898 | 98.273 | 193.430 |
| 50 | 113.773 | 849.312 | 105.883 | 193.492 |
| 75 | 120.246 | 854.789 | 112.355 | 193.617 |
| 100 and final unchanged | 136.469 | 861.227 | 128.578 | 193.410 |
| Peak sampled | 138.004 | 890.098 | | |

Total growth from warm through every fifth edit, each line scaled to its own range.

- Blood ▁▂▂▂▂▃▃▃▄▄▄▄▄▄▅▅▆▇▇▇█ (+38.957 MiB, 0.390 per edit)
- Rust ▅▁▂▂▂▃▃▃▄▄▄▅▅▅▆▆▆▇▇▇█ (+11.066 MiB, 0.111 per edit)

Blood retained 131.203 MiB excluding the 5.266 MiB executable. This includes 2.625 native and 128.578 cache (95.398 compiler data, 27.098 objects, 6.082 standard archive). Rust retained 822.453 MiB excluding the 38.773 MiB executable, including 15.762 native, 193.410 incremental and 613.281 other outputs. Blood grew faster despite staying smaller. No steady state established. Shared Cargo inputs were unchanged. The shared Blood package directory grew by 8 KiB outside the totals. Ownership and inactivity checks passed before cleanup removed 143,097,856 and 903,061,504 allocated bytes respectively. Raw data stays under ignored target/verification/blood-review28/.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The original run and both SDK repeats are recorded here. On 0.0.28 all 206 builds passed. Blood retained 136.469 MiB versus 861.227 MiB for Rust, and took 87.098 s versus 222.492 s for the 100 edits. Rust won clean and unchanged builds and grew more slowly. See TASK-223 for the separate upgrade verification.
<!-- SECTION:FINAL_SUMMARY:END -->
