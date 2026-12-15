unset CS_WALK_SKIP
driver probe -C opt-level=1 --cfg reference --extern "walk_ffi=$here/libwalk_ffi.rlib" -L "$here"
./probe >reference.txt 2>spellings.log || { cat spellings.log; exit 1; }
cat spellings.log
python3 -B "$group/oracle/adapter/install.py"
python3 -B "$group/oracle/adapter/bypass.py" inject
rustc --edition 2024 --crate-name walk_ffi --crate-type rlib checked.rs -O -L "$here" -l static=walk -o "$here/libchecked.rlib"
(
  cd work
  export RUSTFLAGS="-L dependency=$here --extern walk_ffi=$here/libchecked.rlib"
  export RUSTDOCFLAGS="$RUSTFLAGS" RUST_TEST_THREADS=2
  cargo test --offline --locked -p contract-syntax -p contract-validate
  mkdir -p contract/syntax/examples
  cp "$group/oracle/probe.rs" contract/syntax/examples/walk_probe.rs
  cargo build --offline --locked -p contract-syntax --example walk_probe --message-format=json >"$here/probe.json"
) >integrated.log 2>&1 || { tail -80 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
python3 -B "$group/oracle/adapter/bypass.py" compare | tee bypass.log
