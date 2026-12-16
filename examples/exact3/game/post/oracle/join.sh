set -euo pipefail
# Inline shared definitions once. Only publish the renderer calls we use.
sed -e '/^from "fields.lsrk" import /d' -e '/^@export_abi$/d' \
  vendor/base/{fields,number,text}.lsrk vendor/game/data/{types,text,codec}.lsrk
grep '^const RC_KEYS_FULL:' vendor/game/render-core/keys/builder.lsrk
cat vendor/game/render-core/keys/{snippet,tokens,scope}.lsrk
cat vendor/base/libm/*.lsrk $(cat modules) passes.lsrk
# The baked probe cannot link the stage strings. Select just the number
# writer from the same source, with private names for this archive.
sed -n '/^fn gp_append/,/^@export_abi$/p; /^pub fn gp_numbered/,/^$/p' stage.lsrk |
    sed 's/gp_append/gp_name_append/g;s/gp_numbered/gp_baked_numbered/g'
