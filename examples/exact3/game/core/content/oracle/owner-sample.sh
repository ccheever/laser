#!/bin/bash
set -euo pipefail
export GROUP="$PWD"
sed 's/|$//' oracle/vectors > vectors
. oracle/owner.sh
