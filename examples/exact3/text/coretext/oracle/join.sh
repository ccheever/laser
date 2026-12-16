#!/bin/bash
set -euo pipefail
# Shared models are unedited. Resolve two sibling imports in the joined unit.
cat vendor/base/text.lsrk vendor/layout/unit/{types,lib}.lsrk vendor/layout/api/shared.lsrk vendor/layout/api/text/{paragraph,shaper}.lsrk vendor/text/engine/shared.lsrk
sed '/^from /d' vendor/text/engine/flow/whitespace.lsrk
cat vendor/text/tables/{trie,gen_script}.lsrk vendor/text/engine/{itemize/shaping,selection/hyphen}.lsrk
sed '/^from /d' vendor/text/typeset/{types,paragraph}.lsrk state_rows.lsrk
sed '/^from /d' shared/coretext.lsrk shared/measure.lsrk
for unit in *.lsrk; do
    if [[ $unit != state_rows.lsrk ]]; then sed '/^from /d' "$unit"; fi
done
