set -euo pipefail
export CARGO_TARGET_DIR="$D/integrated-target" CARGO_PROFILE_TEST_DEBUG=0
export OVERLAY=$(mktemp -d "$D/integration.XXXXXX")
python3 - "$R" "$OVERLAY/tree" <<'PYTHON'
from pathlib import Path
import shutil, sys
src,dest=map(Path,sys.argv[1:])
if src.resolve() in dest.resolve().parents:
    raise SystemExit("set CARGO_TARGET_DIR outside the Rust tree")
shutil.copytree(src,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
PYTHON
export OVERLAY="$OVERLAY/tree"
clang -O3 -ffp-contract=off -c "$D/k/md.c" -o "$D/k/md.o"
ar rcs "$D/k/libmd.a" "$D/k/md.o"
python3 oracle/adapter/install.py
cd "$OVERLAY"
export MD_RUNTIME_PROBE="$OVERLAY/markdown.probe"
cargo test --offline --locked -p exact-markdown -j 2 -- --test-threads=1 --include-ignored
test -s "$MD_RUNTIME_PROBE"
echo "matched exact-markdown runtime request $(cat "$MD_RUNTIME_PROBE")"
export MD_RUNTIME_PROBE="$OVERLAY/terminal.probe"
cargo test --offline --locked -p llp-terminal -j 2 -- --test-threads=1
test -s "$MD_RUNTIME_PROBE"
echo "matched llp-terminal runtime request $(cat "$MD_RUNTIME_PROBE")"
unset MD_RUNTIME_PROBE
cargo build --offline --locked -p exact-markdown --lib --message-format=json > "$D/port.jsonl"
cd "$OLDPWD"
python3 oracle/artifact.py "$D" port
rustc --edition 2021 --test --cfg k_adapter oracle/refusals.rs \
    --extern exact_markdown="$(cat "$D/port")" -L "native=$D/k" -o "$D/refusals-k"
"$D/refusals-k"
# Give the optimized adapter a distinct crate identity for the paired probe.
rustc --edition 2021 -O --crate-type rlib --crate-name port "$OVERLAY/markdown/src/lib.rs" \
    -L "native=$D/k" -lstatic=md -o "$D/libport.rlib"
rustc --edition 2021 -O oracle/stress.rs --extern stock="$(cat "$D/rlib")" \
    --extern port="$D/libport.rlib" -L "native=$D/k" -o "$D/stress"
"$D/stress" time
rustc --edition 2021 -O --test oracle/large.rs --extern stock="$(cat "$D/rlib")" \
    --extern port="$D/libport.rlib" -L "native=$D/k" -o "$D/large"
"$D/large" --test-threads=1 --show-output
rustc --edition 2021 -O --test oracle/ceiling.rs --extern stock="$(cat "$D/rlib")" \
    --extern port="$D/libport.rlib" -L "native=$D/k" -o "$D/ceiling"
"$D/ceiling" --test-threads=1 --show-output
rustc --edition 2021 -O oracle/snapshot.rs -L "native=$D/k" -lstatic=md -o "$D/snapshot"
"$D/snapshot"
bash oracle/staged.sh
python3 oracle/bypass.py
rustc --edition 2021 -O oracle/million.rs --extern stock="$(cat "$D/rlib")" \
    --extern port="$D/libport.rlib" -L "native=$D/k" -o "$D/million"
"$D/million"
