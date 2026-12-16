#!/usr/bin/env bash
# Keep the vendor helpers in the existing source join. Check the real
# import and editable record loan separately at the consuming end.
set -euo pipefail
mkdir -p "$CC_WORK/graph"
cp requests.lsrk "$CC_WORK/graph/"
{
    names=$(sed -n 's/^from "requests.lsrk" import //p' $(cat modules) | paste -sd, -)
    printf 'from "requests.lsrk" import %s\n' "$names"
    grep -hv '^from ' $(grep -v '^requests.lsrk$' modules)
} > "$CC_WORK/graph/app.lsrk"
"$LASER" check "$CC_WORK/graph/app.lsrk" 2>&1 | tee "$CC_WORK/graph/check"
grep -q '(2 modules): OK' "$CC_WORK/graph/check"
