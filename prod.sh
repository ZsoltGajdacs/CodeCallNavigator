#!/bin/bash
set -euo pipefail

exec "$(dirname "$0")/optimized-dev.sh" --build-only "$@"
