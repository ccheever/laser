After the native build, run these commands from the crate with the same environment as check.sh.

```sh
work="$CARGO_TARGET_DIR/k-intl-collator"
cat "$work/jc.lsrk" repro/typed_index.lsrk > "$work/typed_index.lsrk"
"$LASER" run "$work/typed_index.lsrk" --entry typed_index
"$LASER" run "$work/typed_index.lsrk" --entry typed_diagnostic
```

The original reader returned 1 for the one-byte u16 index. It must now return 0 for rejection, also checked by test_jc_bad_index. This short input isolates the nested decoder, not a complete catalogue.

The remaining limitation is visible in typed_diagnostic. A malformed payload maps to status 6 regardless of which marker or internal field failed. The K formatter returns length zero for that status and the adapter supplies a generic error. It cannot reproduce ICU4X's typed deserialization error for that request. The public open operation checks the outer framing. A cache miss selects and loads individual marker payloads, and failure needs to retain the marker and detailed decoding reason before publication.

For the public-path comparison, run `python3 repro/compare.py` from the crate after check.sh. The script runs a Rust example in the staged reference workspace and appends the same damaged catalogue to the K program under CARGO_TARGET_DIR. It changes only the low byte of the CollationRootV1 index length. Both operations should refuse the miss without inserting a slot or counting a build.
