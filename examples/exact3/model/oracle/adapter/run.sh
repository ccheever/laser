source "$(dirname "$0")/../env.sh"
python3 oracle/adapter/faults.py
"$LASER" build "$S/faults.lsrk" --target=native64 --release --lean --emit-abi "$S/faultabi" >"$S/fault-build.log"
clang -std=c11 -ffp-contract=off -O3 -c "$S/faultabi/faults.c" -o "$S/faults.o"
python3 oracle/adapter/prepare.py
cp oracle/adapter/Cargo.lock "$S/integrated/"
cd "$S/integrated"
export CARGO_TARGET_DIR="$S/integrated-target"
RUSTFLAGS="-C link-arg=$S/faults.o" cargo test --release --offline --locked -p exact-model -- --test-threads=1 --nocapture >"$S/integrated.log" 2>&1
RUSTFLAGS="-C link-arg=$S/model.o" cargo test --release --offline --locked -p exact-explore >"$S/dependent.log" 2>&1
grep -h 'test result:' "$S/integrated.log" "$S/dependent.log"
