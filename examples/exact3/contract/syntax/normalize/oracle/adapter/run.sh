unset NORM_SKIP NORM_CHALLENGE
python3 -B "$group/oracle/adapter/install.py"
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"norm_ffi=$here/libnorm_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
  cargo test --offline --locked -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -50 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
{
  echo '#![allow(dead_code,unused)]'
  cat codec.rs "$group/oracle/fixtures.rs" "$group/oracle/adapter/probe.rs"
} >work/contract/syntax/tests/norm_probe.rs
(
  cd work
  export NORM_ANSWERS="$here/answers.bin"
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"norm_ffi=$here/libnorm_ffi.rlib"
  cargo test --offline --locked -p contract-syntax --test norm_probe -- --nocapture || exit 1
  if NORM_SKIP=1 cargo test --offline --locked -p contract-syntax --test norm_probe >"$here/skip.log" 2>&1; then exit 1; fi
  grep 'normalization not observed' "$here/skip.log"
) >probe.log 2>&1 || { tail -40 probe.log; exit 1; }
python3 -B "$group/oracle/adapter/control.py"
