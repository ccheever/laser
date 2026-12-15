#!/bin/bash
set -euo pipefail
export GROUP="$PWD" CONTENT_VECTOR_TEST=1 PYTHONDONTWRITEBYTECODE=1
# Use the exact provider declarations staged before kmutate copied the group.
files=()
while IFS= read -r path; do files+=("$path"); done < join
cat providers.lsrk "${files[@]}" > content-join
mv content-join content.lsrk
sed 's/|$//' oracle/vectors > vectors
python3 oracle/replay.py
