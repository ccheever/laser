python3 -B "$group/oracle/adapter/install.py"
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"inline_ffi=$here/libinline_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS" RUST_TEST_THREADS=2
  CS_INLINE_CALLS="$here/invocations" cargo test --offline --locked -p contract-syntax -p contract-validate || exit 1
  test_name=inline::tests::route_screens_and_their_subsections_refuse_visit_owned_pages
  if CS_INLINE_BYPASS_OUTLET=1 cargo test --offline --locked -p contract-syntax --lib "$test_name" -- --exact >"$here/bypass.log" 2>&1; then
    echo "Bypassed outlet was accepted"
    exit 1
  fi
  grep -F "test $test_name ... FAILED" "$here/bypass.log" >/dev/null || exit 1
) >integrated.log 2>&1 || { tail -70 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
