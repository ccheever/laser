#!/usr/bin/env bash
# Run from gpu/manifest. Produce a writer module and an independent reader.
set -euo pipefail
: "${VK_DIR:?}"
mkdir -p "$VK_DIR"
while read -r file; do cat "$file.lsrk"; echo; done < order > "$VK_DIR/gm.lsrk"
cat shared/retain.lsrk >> "$VK_DIR/gm.lsrk"
cp shared/baked_vulkan.lsrk "$VK_DIR/"
