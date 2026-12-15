source "$LANE_ROOT/lane-env.sh"
set -eu
cat "$S/cut.lsrk" driver_tests.lsrk >"$S/drivertest.lsrk"
"$LASER" test "$S/drivertest.lsrk"
python3 oracle/mutate.py "$S/drivertest.lsrk" oracle/driver.tsv
