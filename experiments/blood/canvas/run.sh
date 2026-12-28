#!/bin/bash
set -eu
cd "$(dirname "$0")"
blood check
blood test
blood lint
blood build prototype.scene --release --emit staticlib -o libscene.a
clang -O3 -fobjc-arc driver.m libscene.a -framework AppKit -framework Metal -o bench
for i in 1 2 3 4 5; do
    ./bench > "run$i.csv"
done
python3 report.py
