# LLP 0036 grapheme boundaries — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.
**Input:** Laser-Text.d2IiQh/panel/table.txt, SHA-256 7cf88be09fe1d2651983b26e999929638d3d3678e7ec5316d4af7b48d4a86a60

**Verdict: proceed with both RFCs and the second experiment, with no adoption. I expect the gate to fail and Rust to stay.**

**Direction.** The private ROM literal removes the table from the trust interface and the frame copy. That resolves my earlier reason to defer the script path.

**Correctness**
- **Splice (0036.001):** mixed builds reject imported ROMs, so the literal must live in the kernel file. Specify the splice step, and generate the class constants with it so the mapping cannot drift.
- **Lexing:** the `const` pattern binds one type token, and the table is a ~132 KB single-line literal. Emit only `\xNN`; test `//`, `"` and `\\` inside literals, and the empty literal.
- **Provenance:** the untracked generated source determines answers, so commit its digest.
- **Visibility (0036.000):** sound, but `pub` now means both K-shared and script-exported. That holds only while kernels must be closed; say so, and hint when a script imports a hidden `@export_abi fn`.

**Measurement**
- **Hint diagnostic:** it fails your own drift rule. Early and late differ by 6–10 points on offsets, and its unmodified-K baseline runs 16–20% slower than the same build in the first table. Rerun it.
- **Size of the gain:** even at face value, 9–17% does not close a 26–50% gap.
- **Validating control:** keep it diagnostic. Exact3 callers hold `&str`, so the gate stays against that.

**Ownership.** The single mutable loan is right. `truncate` keeps capacity, so the 80 KB stays live with the result; size scratch from a non-continuation-byte count in both languages.

**Beating Rust**
- **Real edge:** ROM contents are known at build time. Certify that directory entries are below 112, then drop the `flags==256` path and the length check. Give the Rust control the same.
- **Bounds checks:** name the 11 unapproved sites; `n ≤ i < text.len < offsets.len` should discharge the store.
- **ASCII:** shipping Rust wins through bulk range extension, so K needs a vectorizable fill to reach parity.
- **Non-ASCII:** K re-validates what `&str` already proves. Pre-register a narrowed loss as "keep Rust", not grounds for unchecked decoding.
