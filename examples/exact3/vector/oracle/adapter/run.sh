# Run in a subshell to isolate Cargo environment changes.
(
dir="$src/oracle/adapter"
export PORT_CASES="$src/oracle/regressions.rs" PORT_ANSWERS="$work/answers.txt"
"$work/check" contracts > "$PORT_ANSWERS"
export CARGO_TARGET_DIR="$work/target" CARGO_PROFILE_TEST_DEBUG=0
cd "$RUST_TREE"
python3 "$src/oracle/workspace.py" overlay
cd "$work/overlay"
python3 "$dir/overlay.py"
export PORT_PROBE="$src/oracle/probe.rs" PORT_ORIGINAL="$work/probe.txt"
PORT_HITS=$(mktemp -d "$work/hits.XXXXXXXX")
export PORT_HITS
unset PORT_SKIP
python3 "$src/oracle/trace.py" prepare "$crate" "$abi/$crate.rs"
rustc --edition 2021 --crate-name "port_$crate" --crate-type=rlib "$work/bindings.rs" -L "$abi" -l static=port -o "$work/libport_$crate.rlib"
export RUSTFLAGS="--extern port_$crate=$work/libport_$crate.rlib -L dependency=$work"
export RUSTDOCFLAGS="$RUSTFLAGS"
for package in "exact-$crate" "$DEPENDENT"; do
  cargo test --offline --locked --config 'profile.test.package."*".opt-level=0' -p "$package" 2>&1 | tee "$work/$package.integration"
done
python3 "$src/oracle/trace.py" verify "$crate"
)
