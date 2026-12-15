#!/usr/bin/env bash
set -euo pipefail
# Run inside kmutate's private copy. Read only the committed corpus.
{ cat $(cat modules) tests/*.lsrk oracle/replay.lsrk; gzip -dc oracle/vectors.lsrk.gz; } | "$GI_SWEEP"
./screen
