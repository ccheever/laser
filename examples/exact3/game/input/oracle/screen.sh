#!/usr/bin/env bash
set -euo pipefail
# Run inside kmutate's private copy. Read only the committed corpus.
{ cat $(cat modules) tests/*.lsrk oracle/replay.lsrk; gzip -dc oracle/vectors.lsrk.gz; } | "$GI_SWEEP"
# A changed decimal loop may stop making progress.
python3 -c 'import subprocess, sys; sys.exit(subprocess.run(["./screen"], timeout=10).returncode)'
