set -euo pipefail
# Inline shared definitions once. Only publish the renderer calls we use.
sed -e '/^from "fields.lsrk" import /d' -e '/^@export_abi$/d' \
  vendor/base/{fields,number,text}.lsrk vendor/game/data/{types,text,codec}.lsrk
cat vendor/game/render-core/keys/{snippet,tokens,scope}.lsrk
cat vendor/base/libm/*.lsrk $(cat modules)
