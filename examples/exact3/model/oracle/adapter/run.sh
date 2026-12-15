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
rustc --edition=2024 -O oracle/cap.rs --extern exact_model="$CARGO_TARGET_DIR/release/libexact_model.rlib" -L "$CARGO_TARGET_DIR/release/deps" -o "$S/reference-cap"
"$S/reference-cap" >"$S/reference-cap.log"
cp oracle/cap.rs "$S/cap.rs"
cd "$S/integrated"
export CARGO_TARGET_DIR="$S/integrated-target"
export RUSTFLAGS="-C link-arg=$S/model.o -C link-arg=$S/packed.o"
cargo build --release --offline --locked -p exact-model
d="$CARGO_TARGET_DIR/release"
rustc --edition=2024 -O "$S/cap.rs" --extern exact_model="$d/libexact_model.rlib" -L "$d/deps" -C "link-arg=$S/model.o" -C "link-arg=$S/packed.o" -o "$S/integrated-cap"
"$S/integrated-cap" >"$S/integrated-cap.log"
diff -u "$S/reference-cap.log" "$S/integrated-cap.log"
cargo test --release --offline --locked -p exact-explore >"$S/dependent.log" 2>&1
# Only tests that explicitly set fault use the separate model_fault_session.
RUSTFLAGS="$RUSTFLAGS -C link-arg=$S/faults.o" cargo test --release --offline --locked -p exact-model -- --test-threads=1 --nocapture >"$S/integrated.log" 2>&1
grep -h 'test result:' "$S/integrated.log" "$S/dependent.log"
