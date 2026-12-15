#!/usr/bin/env bash
set -euo pipefail
dir=$(cd "$(dirname "$0")" && pwd)
X=$(cd "$dir/../.." && pwd)
id=sapi
source "$X/store/api/oracle/check.sh" "${1:-check}"
