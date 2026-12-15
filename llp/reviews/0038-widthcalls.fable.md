# LLP 0038, Short run searches and native calls — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the same experiment, Lean model, code, initial findings and primary timings. See LLP 0038 for decisions and follow-up checks.
**Input:** Laser-WidthCalls.UuDnrl/panel/widthcalls.txt, SHA-256 d7643c6966609a7d9b045030095cda008950264859905a964ec236d9b75ef13f

**Verdicts**

- **K short scan: withdraw.** Open against `initial` on all nine cases. It swaps ≤4 paired probes for ≤8 two-sided compares, so a win was never likely; `smallrust` shows none over `matched`, a pair never run directly. Keep the test, revised.
- **Policy split: withdraw.** Open, leaning toward `initial` on segments_captures (−4.72) and both integrated primaries despite a shorter call graph and smaller frame. Same-sized `plan` flips sign on integrated ascii, so sub-5% deltas are unreadable.
- **Inlining/link trials: keep as diagnostics, revise.** `both` beats `object` only on segments_spaced and segments_ascii; segments_captures (which the draft omits), widths and integrated are open, and hint-free `thin` resolves nothing. Add Rust arms and separate the Armv8-A, LLD and LLVM 23-versus-Clang 22 changes.

**Rust comparisons**

Wins over `ship` reflect its algorithm and allocations, not language. K is 19.2% slower than `matched` on segments_ascii and trails on medians in all six section cases. Its integrated lead coincides with 8,611 extra `matched` allocator calls on captures, so that control is not equivalent. Parity is unresolved at both levels.

**Beating Rust**

Target `intrinsic_walk`: 11,618 captures calls and all 727 spaced segments, against 132 scan-eligible spaced requests. Fuse the range check into the summation pass, or batch segments per call; both keep every row check.

**Correctness**

Sound by inspection: the scan follows the policy refusal, empty rows and `lo>=hi` behave as before, RTL yields 0..len, and unchanged `intrinsic_sum` keeps f64 order. Every row is re-checked inside one borrow; ownership is unchanged.

**Verification**

979/979 proves trap-freedom, not equivalence. The Lean theorem is a Nat model resting on an unshown `rank` lemma, without `+%` or `half>n`. Test, model and traces are unchecked. Skip counts are caller-side and identical for `initial`, so nothing shows the shortcut executed.

**Test gaps**

- Oracle is `partition_point` on unpartitioned rows: unspecified, toolchain-pinned.
- One interval (5,6): no `lo>=hi`, no extremes.
- One cell, integer advances: f64 order unobservable.
- Only `safe()` edges and `valid` results: no refusals or fallback.
- No empty cells, mutation between queries, or failed-scan cost.

**Authoring and RFC**

Nine K lines with a manual flag loop against three in Rust. The "260 bytes" mixes split (+160) and scan (+100). No RFC: the only resolved gains need forced, diagnostic-only annotations and vanish above segment level.
