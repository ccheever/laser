#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export VK_DIR=${VK_DIR:-"$CARGO_TARGET_DIR/gpu-manifest-shared"}
test -s "$VK_DIR/cases.lsrk"
while read -r file; do cat "$file.lsrk"; echo; done < order > "$VK_DIR/core.lsrk"
clang -x c -c -o "$VK_DIR/main.o" - <<'C'
#include <stdbool.h>
#include <stdint.h>
extern uint32_t laser_gm_vk_suite(bool *answer);
int main(void) {
    bool answer = false;
    return laser_gm_vk_suite(&answer) || !answer;
}
C
for f in retain baked_vulkan; do
    kmutate "shared/$f.lsrk" --root shared --timeout 240 --jobs "${MUTATION_JOBS:-1}" \
        --run 'bash mutant.sh' --out "$VK_DIR/$f.tsv" >"$VK_DIR/$f.log" 2>&1 || test -s "$VK_DIR/$f.tsv"
    head -2 "$VK_DIR/$f.log"
done
