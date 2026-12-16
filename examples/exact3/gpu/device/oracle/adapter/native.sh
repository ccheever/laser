#!/usr/bin/env bash
set -euo pipefail
rustc --edition=2021 oracle/native.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/debug/libexact_gpu_device.rlib" -o "$S/native-stock"
"$S/native-stock" >"$S/native-stock.txt"
CARGO_MANIFEST_DIR="$S/integrated/device" rustc --edition=2024 --crate-name=exact_gpu_device --crate-type=rlib --extern gd_api="$S/libgd_api.rlib" -L native="$S" -A dead_code -A unused_imports "$S/integrated/device/src/lib.rs" -o "$S/libintegrated.rlib"
rustc --edition=2021 oracle/native.rs --extern exact_gpu_device="$S/libintegrated.rlib" -L dependency="$S" -L native="$S" -o "$S/native-adapted"
"$S/native-adapted" >"$S/native-adapted.txt"
diff -u "$S/native-stock.txt" "$S/native-adapted.txt"
# R12: one frame past where the adapter's old word estimate overflowed a
# u32 slice length. Built once against each crate; outputs must be equal.
rustc --edition=2021 oracle/large.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/debug/libexact_gpu_device.rlib" -o "$S/large-stock"
rustc --edition=2021 oracle/large.rs --extern exact_gpu_device="$S/libintegrated.rlib" -L dependency="$S" -L native="$S" -o "$S/large-adapted"
"$S/large-stock" >"$S/large-stock.txt"
"$S/large-adapted" >"$S/large-adapted.txt"
diff -u "$S/large-stock.txt" "$S/large-adapted.txt"
cut -c1-160 "$S/large-adapted.txt"
