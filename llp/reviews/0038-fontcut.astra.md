# LLP 0038, Rejecting a split grapheme — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first recovery patch and preliminary measurements. See LLP 0038 for revisions and retests.
**Input:** Laser-CoreText.vlNTwR/panel/fontcut.txt, SHA-256 4a2884b76c3065ecdd8d5a3975dba7070107b752a7b2be9551c070f45e072445

**REVISE. Keep the experimental rejection and rollback. Withhold adoption and production changes.**

### Correctness and error propagation

- A single short reply enters `ITEM_REQUEST` without necessarily constructing bounds. An interior scalar-aligned endpoint then receives the sentinel and can produce `ITEM_SPLIT` instead of `ITEM_SHORT`. Both map to `InvalidReply`, but the claimed diagnostic distinction needs qualification or repair.
- `project` calls `flow.index` before K rejects continuation-byte endpoints, including speculative lookahead. Establish that this lookup is total for every in-range byte. Test malformed endpoints in slots 1, 16 and 17, oversized `usize` values, gaps, overlaps, empty replies and trailing replies after complete coverage.
- Exercise credit exhaustion immediately after acceptance and descriptor exhaustion during emission. Require identical errors, accounting and successful output across forced and shortcut paths. Preserve `Unavailable` and internal invariant failures separately.

### Atomicity

The shown rollback appears sound for returned preparation errors. Existing edit tests fail on request one. Force refusal during a geometrically expanded second window after successful provisional layout. Cover styled markers, changed exclusions, balance and multibyte deletion. Verify cache-dependent retry metrics, environment, epoch and fresh-layout equivalence. Document that failed growth may retain string capacity.

### K and TypeScript

The explicit bounds branch is reasonable. Preserve both equivalent guard forms as a verifier regression and isolate the sibling-import record limitation before proposing syntax changes. The generated TypeScript casts provide no runtime validation. Test fractional, negative, overflowing and nonfinite fields, sliced arrays with nonzero offsets, and loan lifetime across reentry. Include an independent boundary oracle. Agreement across wrappers sharing one kernel cannot establish semantics.

### Rust and performance

Add optimized Rust implementing identical refusal and rollback guarantees alongside shipping Rust. Compare isolated validation and integrated costs. Finish forced suites and paired timings before drawing conclusions.

Replacement adds 96 allocations per 96 edits. Styled peak rises 16,385 bytes despite unchanged net allocation. Investigate simultaneous piece storage separately from deleted-byte backup. Benchmark large deletions, interior insertions and fragmented styles.

Prioritize whole-run requests, preserving validation, ownership and bounded polling. Zero observed shortcut hits provides no evidence of a production speedup.
