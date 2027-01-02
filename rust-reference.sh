#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")"
"${PYTHON:-python3.13}" tools/bootstrap.py
cargo build --locked -p codecallnavigator-engine --bin codecallnavigator-engine
exec cargo run --locked --bin codecallnavigator -- "$@"
