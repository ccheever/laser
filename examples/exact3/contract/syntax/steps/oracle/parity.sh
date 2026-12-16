python3 "$dir/oracle/traces.py" >frames.lsrk
(cd extra; python3 "$dir/oracle/traces.py" extra) >>frames.lsrk
python3 "$dir/oracle/focus.py" joined.lsrk "$dir/oracle/frames.lsrk" "$dir/oracle/guards.lsrk" frames.lsrk >checkframes.lsrk
python3 "$dir/oracle/test.py" checkframes.lsrk --pilot-fuel 200000000 >frames.log 2>&1 || { head -c 1500 frames.log;exit 1; }
cat frames.log
