python3 "$dir/oracle/seed.py" >faults.lsrk
python3 "$dir/oracle/focus.py" seeded.lsrk "$dir/oracle/frames.lsrk" faults.lsrk >seedtests.lsrk
if "$LASER" test seedtests.lsrk --pilot-fuel 200000000 >seed.log 2>&1; then exit 1; fi
python3 "$dir/oracle/seed.py" check
