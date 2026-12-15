cmp vectors.txt "$group/oracle/roots.txt"
python3 "$group/oracle/root.py" >roots.lsrk
cat "$group/../shared.lsrk" "$group/store.lsrk" "$group/root.lsrk" roots.lsrk >cases.lsrk
"$LASER" test cases.lsrk | tee parity.log
sed 's/return i$/return i+1/' cases.lsrk >mutant.lsrk
if "$LASER" test mutant.lsrk >seed.log 2>&1; then exit 1; fi
grep -i 'passed' seed.log
python3 "$group/oracle/evidence.py"
