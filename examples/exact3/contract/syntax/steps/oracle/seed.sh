python3 "$dir/oracle/seed.py" >faults.lsrk
python3 "$dir/oracle/focus.py" seeded.lsrk "$dir/oracle/frames.lsrk" faults.lsrk >seedtests.lsrk
python3 "$dir/oracle/test.py" seedtests.lsrk --pilot-fuel 200000000 >seed.log
python3 "$dir/oracle/seed.py" check
