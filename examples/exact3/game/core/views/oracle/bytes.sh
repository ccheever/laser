cat views.lsrk "$VIEWS/oracle/bytes.lsrk" > bytes.lsrk
"$LASER" build bytes.lsrk --lean --release --target=native64 --emit-abi corpus --static-lib libbytes.a > bytes.log
BYTES_ABI="$TMPDIR/corpus/bytes.rs" rustc --edition 2021 -O -C overflow-checks=yes \
    "$VIEWS/oracle/bytes.rs" -Lnative="$TMPDIR" -lstatic=bytes -o bytes
./bytes | tee generated.log
