#!/usr/bin/env bash
# Run inside the shared/ copy that kmutate changes.
set -euo pipefail
ulimit -c 0
cat "$VK_DIR/core.lsrk" retain.lsrk baked_vulkan.lsrk "$VK_DIR/cases.lsrk" > probe.lsrk
"$LASER" build probe.lsrk --target=native64 --dev --lean --static-lib probe.a > probe.log
clang "$VK_DIR/main.o" probe.a -o probe
./probe
