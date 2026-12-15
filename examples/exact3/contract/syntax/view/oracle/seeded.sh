python3 "$view/oracle/seeds.py"
python3 "$view/oracle/focus.py" seeded.lsrk faults.lsrk frames.lsrk > changes.lsrk
if "$LASER" test changes.lsrk > changes.log 2>&1; then
    echo "Expected the parity test to reject the seeded changes"
    exit 1
fi
python3 "$view/oracle/seeds.py" changes.log
