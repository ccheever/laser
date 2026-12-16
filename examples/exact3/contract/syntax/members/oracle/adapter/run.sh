python3 -B "$src/oracle/adapter/install.py"
(
  cd work || exit 1
  printf -v CARGO_ENCODED_RUSTFLAGS '%s\037%s\037%s\037%s' -L "dependency=$here" --extern "members_ffi=$here/libmembers.rlib"
  export CARGO_ENCODED_RUSTFLAGS CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS" RUST_TEST_THREADS=2
  (
    # Exercise the checked profile with the unchanged tests. The answer
    # driver below uses the release reference's unchecked addition.
    export CARGO_PROFILE_TEST_OVERFLOW_CHECKS=true
    CARGO_ENCODED_RUSTFLAGS+=$'\037--cfg\037cs_checked'
    export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
    cargo test --offline --locked -p contract-syntax -p contract-validate
  ) || exit 1
  cargo rustc --offline --locked -p contract-syntax --message-format=json -- -C overflow-checks=no > "$here/debug.json"
) > integrated.log 2>&1 || { tail -65 integrated.log | cut -c1-260; exit 1; }
grep -E 'Running |test result:' integrated.log
python3 "$src/oracle/driver.py" debug vectors adapted --cfg adapted --cfg trace --extern "members_ffi=$here/libmembers.rlib" -L "dependency=$here"
CS_ROUTES=adapted.routes ./adapted > adapted.tsv 2>adapted.log || { cat adapted.log; exit 1; }
cmp layouts.log adapted.log
cmp answers.tsv adapted.tsv
python3 "$src/oracle/routes.py" verify | tee routes.log
python3 "$src/oracle/panics.py" | tee panics.log
source "$src/oracle/limits.sh"
source "$src/oracle/adapter/controls.sh"
