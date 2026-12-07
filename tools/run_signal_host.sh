#!/usr/bin/env bash
set -e
cd /home/greg/Documenti/analog\ vibes
for f in ~/.clap/Analog-vibe/libgreg_*.so; do
  echo "== $(basename "$f")"
  cargo run --release -q -p clap-signal-host -- "$f" || { echo "FAIL: $f"; exit 1; }
done
echo "ALL_27_PASS"
