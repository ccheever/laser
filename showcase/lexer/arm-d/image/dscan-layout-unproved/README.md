# dscan layout experiment v2 — historical handoff

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the proved measured v2 layout supersedes the unproved handoff. -->

[observed] **The v2 unproved status is superseded.**
[`Layout/Dscan/Proved.lean`](../../../../../validator-layout/Layout/Dscan/Proved.lean)
proves the universal checker headline and the closed v2 refinement. The
proved export and receipts now live in [`../layout/`](../layout/README.md),
selected by `ARM_D_IMAGE=layout` and `laser audit layout`. This directory,
its byte-identical handoff files and `v1/` are retained as historical evidence.
The original handoff description below records the state before proof.

[observed] These are measurement and proof-lane handoff artifacts, **without
a layout theorem, receipt, audit selection or proved build route**. See
[LAYOUT3.md](../../experiments/LAYOUT3.md) for construction, checks, map format,
commands and unofficial Studio B timings.

[observed] `lexer-image.words` is the `laser-arm64-words-v1` export. The
SHA-256 of its **little-endian word payload**, including the entire suffix, is
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`.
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

[observed] V2 constrains the two blocks containing the input image's 17
undecodable zero/UDF words to remain unchanged and immediately precede their
old fallthrough successors. One literal-word/map evaluation of the frozen
`Layout.Dscan.check` returns `true`; the same evaluation of [v1](v1/README.md)
returns `false`, failing only blocks 927 and 932. These are evaluation results,
not a kernel instance theorem or a refinement proof. V1's words, map and
file hashes remain under `v1/`.

[observed] The tested and timed executable is
`../../experiments/raw/layout3/bin/dscan-layout2`, SHA-256
`6ec55c74d0f9c6bacefd40eb0e111a1354f8956a04053ad8fbe97190d4c62bf8`.
