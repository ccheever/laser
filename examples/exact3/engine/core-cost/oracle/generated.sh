#!/usr/bin/env bash
set -eu
w=$CC_WORK
cp oracle/generated.rs "$w/"
sed -n '/^fn count_rows/,/^}/p' oracle/adapter/example.rs.inc > "$w/counts.rs"
sed -n '/^pub(crate) fn edit_windows/,/^}/p' oracle/adapter/src/sources.rs > "$w/windows.rs"
rustc -O --edition 2021 "$w/generated.rs" -L "$w" -l static=ccost -o "$w/generated"
"$w/generated"
rustc -O --edition 2021 oracle/limits.rs -L "$w" -l static=ccost -o "$w/limits"
"$w/limits"
python3 oracle/reading.py
