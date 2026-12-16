#!/usr/bin/env bash
set -euo pipefail
: "${VK_DIR:?}"
consumer="$VK_DIR/consumer.lsrk"
(cd "$VK_DIR" && "$LASER" build "$consumer" --target=native64 --release --lean) > "$VK_DIR/native.log"
head -5 "$VK_DIR/native.log"
(cd "$VK_DIR" && "$LASER" build "$consumer" --target=wasm32 --release --lean --wasm-export laser_gm_vk_suite) > "$VK_DIR/wasm.log"
head -5 "$VK_DIR/wasm.log"
node shared/wasm.js "$VK_DIR/consumer.wasm" | tee "$VK_DIR/node.log"
