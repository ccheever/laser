# The ordinary comparison has finished. Restore the clean adapter on exit.
(
    trap 'cd "$here"; python3 "$src/oracle/adapter/install.py"' EXIT
    python3 "$src/oracle/adapter/controls.py" seed
    printf -v CARGO_ENCODED_RUSTFLAGS '%s\037%s\037%s\037%s' -L "dependency=$here" --extern "members_ffi=$here/libmembers.rlib"
    export CARGO_ENCODED_RUSTFLAGS
    cd work
    cargo rustc --offline --locked -p contract-syntax --message-format=json -- -C overflow-checks=no > "$here/control.json"
    cd "$here"
    python3 "$src/oracle/driver.py" control vectors fallback --cfg adapted --extern "members_ffi=$here/libmembers.rlib" -L "dependency=$here"
    python3 "$src/oracle/driver.py" control vectors fallback-probe --cfg adapted --cfg trace --extern "members_ffi=$here/libmembers.rlib" -L "dependency=$here"
    python3 "$src/oracle/adapter/controls.py" verify | tee controls.log
)
