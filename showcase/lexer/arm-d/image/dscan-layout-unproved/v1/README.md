# dscan layout experiment v1 — UNPROVED

[observed] These are measurement and proof-lane handoff artifacts, **without
a layout theorem, receipt, audit selection or proved build route**. See
[LAYOUT3.md](../../../experiments/LAYOUT3.md) for construction, checks, map format,
commands and unofficial Studio B timings.

[observed] `lexer-image.words` is the `laser-arm64-words-v1` export. The
SHA-256 of its **little-endian word payload**, including the entire suffix, is
`2b1b38e8147741a42ee72152fb109e4d3f5b09f032a14fe66e081fd00b5a816c`.
The old dscan payload SHA-256 is
`15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806`.

[observed] `block-map.json` is the checker input, with word-index addresses,
940 old blocks, a new-order permutation and its inverse. Its four normative
block fields map directly to `Layout.Block`; diagnostic assembly strings and
dev visits carry no correctness authority. The old code has 4,423 words;
the new code has 4,266. The complete 6,728-byte pool/padding suffix is unchanged
and follows the shorter code; the threshold pool moves from byte 24,108 to
23,480, with its ADR relocated accordingly.

[observed] `SHA256SUMS` hashes the **files themselves**, distinct from the
payload hashes above. Verify from this directory with:

```sh
shasum -a 256 -c SHA256SUMS
```

[observed] The current structural `Layout.check` rejects the two blocks
containing the input image's 17 zero/UDF words. Partition checking passes;
all other 938 blocks, including the NEON instructions and ADR, pass that
structural check. This artifact remains unproved regardless of these results.
