(
  flags=$(printf '%s\037%s\037%s\037%s\037%s' -L "dependency=$here" --extern "steps_ffi=$here/libsteps_ffi.rlib" '--check-cfg=cfg(steps_trace)')
  export CARGO_ENCODED_RUSTFLAGS="$flags" CARGO_ENCODED_RUSTDOCFLAGS="$flags"
  cd work
  cargo test --offline --locked -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -70 integrated.log | cut -c1-240; exit 1; }
grep -E 'Running |test result:' integrated.log
