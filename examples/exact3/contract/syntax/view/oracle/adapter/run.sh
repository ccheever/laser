(
  flags=$(printf '%s\037%s\037%s\037%s\037%s' -L "dependency=$here" --extern "view_ffi=$here/libview_ffi.rlib" '--check-cfg=cfg(cs_view_audit)')
  export CARGO_ENCODED_RUSTFLAGS="$flags"
  export CARGO_ENCODED_RUSTDOCFLAGS="$flags"
  cd work
  cargo test --offline --locked -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -70 integrated.log | cut -c1-240; exit 1; }
grep -E 'Running |test result:' integrated.log
