source "$(dirname "$0")/../env.sh"
# The only public export of the test marshaller is model_encode.
sed 's/^pub fn /fn /' "$S/model.lsrk" > "$S/packed.lsrk"
cat oracle/adapter/encode.lsrk >> "$S/packed.lsrk"
"$LASER" build "$S/packed.lsrk" --target=native64 --release --lean --emit-abi "$S/packabi" >"$S/packed.log"
clang -std=c11 -ffp-contract=off -O3 -c "$S/packabi/packed.c" -o "$S/packed.o"
python3 oracle/adapter/faults.py
"$LASER" build "$S/faults.lsrk" --target=native64 --release --lean --emit-abi "$S/faultabi" >"$S/fault-build.log"
clang -std=c11 -ffp-contract=off -O3 -c "$S/faultabi/faults.c" -o "$S/faults.o"
python3 oracle/adapter/prepare.py
cp oracle/adapter/Cargo.lock "$S/integrated/"
cp oracle/cap.rs "$S/cap.rs"
cp oracle/protocol.rs "$S/protocol.rs"
crate="$PWD"
link="$PWD/oracle/link.py"
cd "$S/integrated"
export CARGO_TARGET_DIR="$S/integrated-target"
export CARGO_ENCODED_RUSTFLAGS="-Clink-arg=$S/model.o"$'\x1f'"-Clink-arg=$S/packed.o"
cargo build --release --offline --locked -p exact-model --message-format=json > "$S/adapter-artifacts"
python3 "$link" "$S/adapter-artifacts" "$S/cap.rs" "$S/integrated-cap" "$S/model.o" "$S/packed.o"
"$S/integrated-cap" >"$S/integrated-cap.log"
diff -u "$S/reference-cap.log" "$S/integrated-cap.log"
python3 "$link" "$S/adapter-artifacts" "$S/protocol.rs" "$S/integrated-protocol" "$S/model.o" "$S/packed.o"
"$S/integrated-protocol" >"$S/integrated-protocol.log"
diff -u "$S/reference-protocol.log" "$S/integrated-protocol.log"
cargo test --release --offline --locked -p exact-explore >"$S/dependent.log" 2>&1
# Only tests that explicitly set fault use the separate model_fault_session.
CARGO_ENCODED_RUSTFLAGS="$CARGO_ENCODED_RUSTFLAGS"$'\x1f'"-Clink-arg=$S/faults.o" cargo test --release --offline --locked -p exact-model -- --test-threads=1 --nocapture >"$S/integrated.log" 2>&1
grep -h 'test result:' "$S/integrated.log" "$S/dependent.log"
cd "$crate"
export PYTHONDONTWRITEBYTECODE=1
python3 oracle/adapter/skip.py > "$S/skip.log"
