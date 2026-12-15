# Sourced in the bench branch after compiling the release oracle.
compile_oracle "$E/oracle/sim.rs" -o "$TMPDIR/rust-sim"
python3 "$E/oracle/adapter/overlay.py" "$TMPDIR/bench-copy"
export CARGO_TARGET_DIR="$TMPDIR/bench-target" RUSTFLAGS="-Lnative=$TMPDIR"
cd "$TMPDIR/bench-copy/game"
cargo build --offline --locked --release -p exact-game-core
mapfile -t libs < <(find "$CARGO_TARGET_DIR/release" -name 'lib*.rlib' -o -name 'lib*.so' |
    sed 's@/[^/]*$@@' |sort -u |sed 's/^/-Ldependency=/')
compile_oracle -Lnative="$TMPDIR" "$E/oracle/sim.rs" -o "$TMPDIR/k-sim"
cd "$TMPDIR"
python3 - <<'PY'
import subprocess
def sample(name):
    return subprocess.check_output(['./'+name+'-sim'],text=True).strip().split(',')
print('pair,rust_ns,adapter_ns,control_ns,rust_calls,adapter_calls,rust_bytes,adapter_bytes,hash')
for i in range(10):
    if i%2:
        k,r=sample('k'),sample('rust')
    else:
        r,k=sample('rust'),sample('k')
    c=sample('rust')
    assert r[3]==c[3]==k[3] and r[1:]==c[1:]
    print(i,r[0],k[0],c[0],r[1],k[1],r[2],k[2],r[3],sep=',')
PY
