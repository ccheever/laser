cat views.lsrk "$VIEWS/oracle/bytes.lsrk" > bytes.lsrk
"$LASER" build bytes.lsrk --lean --release --target=native64 --emit-abi corpus --static-lib libbytes.a > bytes.log
# Compare against the actual public operations and the private method
# verbatim on its two input fields. Use the same release crate as record.
{ echo "impl Geometry {"; sed -n '/^    fn rig_tick(/,/^    }/p' "$RUST_TREE/game/core/src/view.rs"; echo "}"; } > rig_tick.rs
BYTES_ABI="$TMPDIR/corpus/bytes.rs" rustc --edition 2021 -O -C overflow-checks=yes \
    "$VIEWS/oracle/bytes.rs" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}" -Lnative="$TMPDIR" -lstatic=bytes -o bytes
./bytes | tee generated.log
