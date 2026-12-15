# Run in a subshell to isolate Cargo environment changes.
(
dir="$src/oracle/adapter"
export CARGO_TARGET_DIR="$work/target" CARGO_PROFILE_TEST_DEBUG=0
cd "$RUST_TREE"
mkdir -p "$work/overlay"
cp -a --reflink=auto . "$work/overlay/"
cd "$work/overlay"
rustc --edition 2021 --crate-name "port_$crate" --crate-type=rlib "$abi/$crate.rs" -L "$abi" -l static=port -o "$work/libport_$crate.rlib"
python3 "$dir/overlay.py"
export RUSTFLAGS="--extern port_$crate=$work/libport_$crate.rlib -L dependency=$work"
export RUSTDOCFLAGS="$RUSTFLAGS"
for package in "exact-$crate" "$DEPENDENT"; do
  cargo test --offline --locked -p "$package" 2>&1 | tee "$work/$package.integration"
done
)
