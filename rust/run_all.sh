#!/bin/bash
# Runs the Rust ports of the solver-based tests, 4 low-priority processes at a time, one program after another.
# Usage (from D:/v_manuscript/analysis): bash ../rust/run_all.sh <data_dir> prog1 prog2 ...
D=$1; shift
for prog in "$@"; do
  for k in 0 1 2 3; do
    cmd //c "start /B /LOW /WAIT D:\\rust\\target\\release\\$prog.exe $D $k/4 > results\\${prog}_rust_$k.txt 2>&1" &
  done
  wait
  { head -n 100000 results/${prog}_rust_0.txt; for k in 1 2 3; do cat results/${prog}_rust_$k.txt; done; } > results/${prog}_rust_runs.txt
  rm results/${prog}_rust_[0-3].txt
  echo "$prog done $(date +%H:%M)"
done
