# In the scratch build directory. Each fault is compiled with the same
# fixture as its corresponding unmodified test.
cat views.lsrk "$VIEWS"/oracle/{replay,rig,overlay,private,batches}.lsrk > tests.lsrk
python3 "$VIEWS/oracle/replay.py" vectors --publication >> tests.lsrk
python3 "$VIEWS/oracle/mutations.py" > faults.lsrk
cat faults.lsrk >> tests.lsrk
"$LASER" test tests.lsrk 2>&1 | tee tests.log
sed '/^pub fn test_gc_views_/i @export_abi' tests.lsrk > replay.lsrk
"$LASER" build replay.lsrk --lean --release --target=wasm32 --wasm-ld-arg -zstack-size=2097152 -o replay.wasm > replay.log
node "$VIEWS/oracle/wasm.mjs" | tee wasm.log
