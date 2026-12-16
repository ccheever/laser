#!/usr/bin/env bash
# Skip and replace controls for the journal adapter. Each control changes
# one K call in the installed adapter, and the exact-core suite must then
# fail. Needs the uninstrumented bridge that bench/build-k.sh makes.
# Arguments name the controls to run (all when none). A suite that does
# not finish within 15 minutes of its build is reported as timed out: it
# did not pass.
set -uo pipefail
ONLY="$*"
source $LANE_ROOT/lane-env.sh >/dev/null
CORE=$LANE_ROOT/laser/examples/exact3/engine/core
D=$LANE_ROOT/scratch/protocol-controls
mkdir -p $D
K=$LANE_ROOT/scratch/protocol-bench/k
cd $D
rm -rf workspace bridge; mkdir bridge
cp $K/libcore_k.rlib $K/libbridge.a bridge/
cp -a $LANE_ROOT/rust/. workspace/
python3 $CORE/protocol/oracle/adapter/setup.py
export BRIDGE=$D/bridge CORE_RUSTC="$(rustup which rustc)"
export RUSTC="$CORE/oracle/adapter/rustc.sh" CARGO_TARGET_DIR=$D/target CARGO_PROFILE_DEV_DEBUG=0
F=workspace/engine/core/src/journal.rs
cp $F $D/journal.rs.orig
control() {
    name=$1 before=$2 after=$3
    if [[ -n "$ONLY" && " $ONLY " != *" $name "* ]]; then return; fi
    cp $D/journal.rs.orig $F
    python3 - "$F" "$before" "$after" <<'PY' || { echo "$name: anchor missing"; return; }
import sys
p,b,a=sys.argv[1:]
t=open(p).read()
assert t.count(b)==1,(b,t.count(b))
open(p,"w").write(t.replace(b,a))
PY
    (cd workspace && cargo test --offline --locked -p exact-core --no-run) > $D/$name.build.log 2>&1
    # Its own session, so a test that never returns dies with the suite.
    (cd workspace && exec setsid cargo test --offline --locked --no-fail-fast -p exact-core) > $D/$name.log 2>&1 &
    pid=$!
    for _ in $(seq 900); do kill -0 $pid 2>/dev/null || break; sleep 1; done
    if kill -0 $pid 2>/dev/null; then kill -- -$pid; wait $pid; code=124; else wait $pid; code=$?; fi
    python3 - "$name" "$code" "$D/$name.log" <<'PY'
import re,sys
name,code,log=sys.argv[1],sys.argv[2],open(sys.argv[3]).read()
rows=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed;",log)
p=sum(int(a) for a,b in rows); f=sum(int(b) for a,b in rows)
print(f"{name}: exit {code}{' (timed out)' if code=='124' else ''}, {p} passed, {f} failed, compile errors {len(re.findall(r'^error\[E\d+\]',log,re.M))}")
PY
}
control none "pub(crate) fn begin(&mut self, turn: DedupStamp) {" "pub(crate) fn begin(&mut self, turn: DedupStamp) {"
control first_touch_false "let first = core_k::core_journal_first_touch(k, &mark.k3(), tag).unwrap();" "let first = { let _ = core_k::core_journal_first_touch(k, &mark.k3(), tag).unwrap(); false };"
control note_skipped "assert!(core_k::core_journal_note(k, &mut mark, tag, key, image, &mut record).unwrap());" "let _ = (&k, tag, key, image);"
control work_zero "let work = core_k::core_journal_work(len as u64, start as u64, limit as u64).unwrap();" "let work = { let _ = core_k::core_journal_work(len as u64, start as u64, limit as u64).unwrap(); 0u64 };"
control begin_skipped "assert!(core_k::core_journal_begin(&mut self.k, turn.0).unwrap());" "let _ = turn;"
control undo_mark_zero "let previous = TouchStamp::from_k3(mark);" "let previous = { let _ = mark; TouchStamp::from_k3([0; 3]) };"
cp $D/journal.rs.orig $F
