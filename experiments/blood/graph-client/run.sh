#!/bin/bash
set -eu
root="$(cd "$(dirname "$0")" && pwd)"
export PATH="$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CCNAVIGATOR="${CCNAVIGATOR:-$(command -v ccnavigator)}"
export GRAPHVIZ_DOT="${GRAPHVIZ_DOT:-$(command -v dot)}"
if [[ "${1:-}" == --build ]]; then
    cd "$root"
    blood pkg fetch
    blood check
    blood lint
    blood test
    blood build --release -o client
    exit
fi
if [[ $# -gt 0 ]]; then
    GRAPH_PROJECT="$(cd "$1" && pwd -P)"
    export GRAPH_PROJECT
fi
cd "$root"
exec ./client
