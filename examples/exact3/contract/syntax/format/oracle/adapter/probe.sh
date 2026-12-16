cp "$group/oracle/adapter/probe.rs" work/contract/syntax/tests/formatter_probe.rs
(
 cd work
 export FMT_VECTORS="$TMPDIR/vectors.tsv" FMT_LOANS="$TMPDIR/loans.bin"
 export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$TMPDIR"$'\x1f--extern\x1f'"format_ffi=$TMPDIR/libformat_ffi.rlib"
 cargo test --offline --locked -p contract-syntax --test formatter_probe
) >probe.log 2>&1 || { tail -45 probe.log; exit 1; }
grep 'test result:' probe.log
