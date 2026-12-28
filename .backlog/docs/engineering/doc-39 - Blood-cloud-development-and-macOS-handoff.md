---
id: doc-39
title: Blood cloud development and macOS handoff
type: other
created_date: '2026-12-28T04:53:31Z'
updated_date: '2026-12-28T04:58:10Z'
---
## Start from develop

Clone with Git history and save the starting revision with `git rev-parse HEAD`.
Read AGENTS.md, blood/AGENTS.md and docs 37–38. Run `backlog instructions overview`
and follow the task guides. Start TASK-152 after TASK-217. The five packages
already build. TASK-151 and TASK-216 retain the Mac acceptance work before
TASK-164 qualification.

## Linux setup

On a disposable Linux checkout, build once with network access from the root.

```sh
docker build -t ccn-blood -f tools/cloud/Dockerfile .
docker run --rm -it --network none -v "$PWD:/workspace" ccn-blood bash
git config --global --add safe.directory /workspace
base=$(git rev-parse HEAD)
./verify-changes.sh --phase cloud-unit --run
./verify-changes.sh --phase cloud --base "$base" --run
```

The bind mount is writable. Use a disposable clone, without credentials or
private data. The image contains tools only. For a hosted shell without Docker,
use the packages in tools/cloud/Dockerfile, Python 3.13 and a virtual environment.
Run `python -m pip install --require-hashes -r requirements-verification.txt`,
then `bash tools/setup-blood-environment.sh` and apply its printed PATH export.
The installer verifies Linux arm64 or x86_64 Blood 0.0.25 and Backlog 1.55.3
downloads. Keep the SDK and std-store together. Use a fresh BLOOD_INSTALL_DIR
to reinstall. Network is needed for setup and Git synchronization.

## Verification scope

Cloud-unit selects Blood unit components. Cloud adds Blood integration
components including five frozen compiler builds. Both run on a clean tree.
The workflow uses Ubuntu ARM64. Prefer native ARM64. On x86_64 the CPU must support the Blood binary. An emulated x86_64 CPU on Apple Silicon rejected the SDK with a CPU ISA error. Inspect the selected checks with
`./verify-changes.sh --phase cloud --format json`. This image does not supply
Rust or analyzer SDKs. TASK-152 must extend it for real differential checks.
Use redistributable fixtures. Never upload local stores, raw evidence, SDK
caches, signing keys or private source. See experiments/blood/README.md for
the three independent macOS prototypes.

Record base and head, results and remaining checks. On an unlocked Mac with
doc-21 prerequisites run `./verify-changes.sh --base "$base" --run` against
the original base. Keep the deferred C# desktop, saved flow comparison and
expansion checks on TASK-151 and TASK-216. Run Metal, visual and performance
acceptance on comparable hardware. A Linux pass cannot establish native parity.
