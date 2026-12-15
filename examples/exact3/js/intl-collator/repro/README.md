Run from the collator directory with the environment used for check.sh after the full check has built the native reference and library.

```sh
python3 repro/compare.py
python3 repro/probe.py
python3 repro/probe.py further
python3 repro/probe.py tailorings
```

The first command reduces the length of the root trie index by one byte. Rust prints the exact CollationRootV1 postcard error. The reduced K reader must return 0 for rejection, the full miss must return 901 without publishing a cache slot, and the diagnostic must occupy 150 bytes. The native oracle also compares the complete message. The other commands compare the two public APIs on unmodified data. They cover 748 mixed pairs, 32,364 default-option comparisons across 31 locale settings and 20,996 comparisons across four strengths and 19 settings. These exploratory runs report differences separately from the fixed acceptance corpus.

The small K reader and formatter can also be run without generating the damaged catalogue.

```sh
work="$CARGO_TARGET_DIR/k-intl-collator"
cat "$work/jc.lsrk" repro/typed_index.lsrk > "$work/typed_index.lsrk"
"$LASER" run "$work/typed_index.lsrk" --entry typed_index
"$LASER" run "$work/typed_index.lsrk" --entry typed_diagnostic
```
