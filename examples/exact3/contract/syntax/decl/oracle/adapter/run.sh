python3 "$group/oracle/adapter/install.py"
(
    cd work
    export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"syntax_ffi=$here/libsyntax_ffi.rlib"
    export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
    export RUST_TEST_THREADS=2
    for package in contract-syntax contract-validate; do
        log="$here/$package.log"
        cargo test --offline --locked --no-fail-fast -p "$package" >"$log" 2>&1 || {
            tail -70 "$log" | cut -c1-240
            exit 1
        }
        grep -E 'Running |test result:' "$log"
    done
)
