After the native build, run these commands from the crate with the same environment as check.sh.

```sh
work="$CARGO_TARGET_DIR/k-intl-collator"
cat "$work/jc.lsrk" repro/typed_index.lsrk > "$work/typed_index.lsrk"
"$LASER" run "$work/typed_index.lsrk" --entry typed_index
```

The current reader returns 1. The expected result is 0 for a decoding failure. This isolates the internal typed-record reader. The public open operation checks the outer framing, then a cache miss selects and loads individual marker payloads. A complete fix needs the typed validation and error propagation of all such payloads before insertion. The short reader input here is not a complete catalogue.
