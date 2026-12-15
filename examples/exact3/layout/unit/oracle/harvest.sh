source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
d="$TMPDIR/u"
export VECTORS="$d/arithmetic.bin"
: >"$VECTORS"
r="$CARGO_TARGET_DIR/release/libexact_layout_unit.rlib"
rustc -O --edition 2021 --extern r="$r" --crate-name record --crate-type rlib oracle/record.rs -o "$d/librecord.rlib"
rustc -O --edition 2021 --test "$LANE_ROOT/rust/layout/unit/tests/arithmetic.rs" --extern exact_layout_unit="$d/librecord.rlib" -L dependency="$CARGO_TARGET_DIR/release/deps" -o "$d/trace"
"$d/trace" --test-threads=1
rustc -O --edition 2021 --test oracle/record.rs --extern r="$r" -o "$d/extra"
"$d/extra"
# Record the actual example inputs and outputs, including the nested calls.
cat "$LANE_ROOT/rust/layout/unit/examples/seeded_float_sum.rs" >"$d/seed.rs"
python3 - "$d/seed.rs" <<'PY'
import sys
p=sys.argv[1]
s=open(p).read().replace("    assert_eq!(sum as i32, 3);",'''    let a=lengths[0].width;
    let b=lengths[1].width;
    let far=a.hypot(a).sqrt();
    println!("{} {} {} {} {} {}",a.to_bits(),b.to_bits(),(sum as i32),inferred(&lengths[0]),far.to_bits(),gaps(far.into(),2));
    assert_eq!(sum as i32, 3);''')
open(p,'w').write(s)
PY
rustc -O --edition 2021 "$d/seed.rs" -o "$d/seed"
"$d/seed" >"$d/seed.txt"
python3 oracle/vectors.py >"$d/vectors.json"
cat types.lsrk lib.lsrk distribution.lsrk seeded_float_sum.lsrk oracle/replay.lsrk "$d/vectors.lsrk" >"$d/replay.lsrk"
"$LASER" test "$d/replay.lsrk" --target=native64 --json >"$d/replayed.json"
cat "$d/vectors.json" "$d/replayed.json"
