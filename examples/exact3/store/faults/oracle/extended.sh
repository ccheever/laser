set -euo pipefail
run() { python3 oracle/evidence.py "$@"; }
run 0 bash oracle/observe.sh
run 0 python3 oracle/observed.py
run 2 "$LASER" test "$S/observed.lsrk"
run 2 "$LASER" test "$S/small.lsrk"
run 2 python3 oracle/mutate.py "$S/small.lsrk" oracle/observed.tsv
run 3 bash oracle/adapter/run.sh
# R9: each route answered wrongly by K must fail the integrated tests.
run 3 bash oracle/adapter/r9.sh
run 3 bash oracle/adapter/results.sh
run 2 bash oracle/driver.sh
run 3 bash oracle/adapter/hourly.sh
run 3 python3 oracle/hourly_totals.py
