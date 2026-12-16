set -eu
cat "$S/cut.lsrk" driver_tests.lsrk subject_tests.lsrk >"$S/drivertest.lsrk"
# test_sf_view_matches_drive (40,000 request streams) needs more than the 5M
# Pilot steps laser test gives and passes with 10M; the stage allows 200M.
"$LASER" test "$S/drivertest.lsrk" --pilot-fuel 200000000
python3 oracle/mutate.py "$S/drivertest.lsrk" oracle/driver.tsv --pilot-fuel 200000000
