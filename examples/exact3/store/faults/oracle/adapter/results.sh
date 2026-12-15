# Compare every coverage counter, finding and successful replay, preserving
# order. The original test bodies were already run without recording.
set -euo pipefail
export OBSERVED="$S/actual-active.bin"
: >"$OBSERVED"
dest="$S/faults-integrated/faults/tests/answers.rs"
sed 's/{explore, replay, /{/' "$RUST_TREE/store/faults/tests/explorer.rs" >"$dest"
sed -e 's/record_prefixes, record_result, //' -e '/record_prefixes(script);/d' oracle/visits.rs >>"$dest"
sed -n '/^fn field(/,$p' oracle/observe.rs >>"$dest"
cargo test --offline --locked --release --target-dir "$S/target-integrated" --manifest-path "$S/faults-integrated/Cargo.toml" -p exact-store-faults --test answers -- --test-threads=1
python3 - <<'PY'
import os, pathlib
root=pathlib.Path(os.environ['S'])
def results(name):
 with (root/name).open('rb') as f:
  def field():
   n=int.from_bytes(f.read(4),'little')
   b=f.read(n)
   assert len(b)==n
   return b
  while tag:=f.read(1):
   row=(tag,field(),field())
   if tag!=bytes([0]):yield row
expected=list(results('observed-active.bin'))
actual=list(results('actual-active.bin'))
assert len(expected)==len(actual)>0,(len(expected),len(actual))
for i,(x,y) in enumerate(zip(expected,actual)):
 assert x==y,(i,x,y)
print(len(expected),'report and replay vectors matched')
PY
