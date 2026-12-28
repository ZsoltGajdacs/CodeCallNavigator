#!/bin/bash
set -eu
cd "$(dirname "$0")"
case "${1:-open}" in
    build)
        blood pkg fetch
        blood check
        blood lint
        blood test
        blood build --release -o graph
        ;;
    benchmark)
        for i in 1 2 3 4 5; do
            GRAPH_BENCH=1 ./graph > "run$i.csv"
        done
        python3 report.py
        ;;
    smoke) GRAPH_SMOKE=1 ./graph ;;
    open) exec ./graph ;;
    *) echo "Use open, build, smoke or benchmark" >&2; exit 2 ;;
esac
