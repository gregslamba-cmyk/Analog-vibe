#!/usr/bin/env bash
set -euo pipefail

# Verify ARCHITECTURE.md contains Layout System section
if ! grep -q "## Layout System" ARCHITECTURE.md; then
  echo "FAIL: Missing '## Layout System' section in ARCHITECTURE.md"
  exit 1
fi

# Verify the Option B philosophy is present
if ! grep -q "Decentralized" ARCHITECTURE.md; then
  echo "FAIL: Missing 'Decentralized' in ARCHITECTURE.md"
  exit 1
fi

# Verify the task exists in doit.txt
if ! grep -q "GUI-LAYOUT-ARCH-01" doit.txt; then
  echo "FAIL: Missing task GUI-LAYOUT-ARCH-01 in doit.txt"
  exit 1
fi

# Verify ARCHITECTURE.md size ≤ 2 pages (approx ≤ 200 lines)
LINES=$(wc -l < ARCHITECTURE.md)
if [ "$LINES" -gt 200 ]; then
  echo "FAIL: ARCHITECTURE.md has $LINES lines, expected ≤ 200"
  exit 1
fi

echo "PASS"