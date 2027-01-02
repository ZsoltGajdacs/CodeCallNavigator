#!/bin/bash
set -euo pipefail

root="$(cd -- "$(dirname -- "$0")" && pwd)"
exec "${PYTHON:-python3.13}" "$root/tools/dev_blood.py" "$@"
