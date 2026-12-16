# LLP 0038, Font fallback runs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Fallback.gjaHUf/panel/fontruns.txt, SHA-256 efdfd1c3bc4dfbf110e87e43975707c849f206561edbac6cf87f38c633bef5b5

**Recommendation: Revise** before the two-link measurements and LLP 0038 addition. No language change is proposed, and the ownership and scheduling mechanics are sound, but the Rust comparison is incomplete and K’s 64-cell ABI cap costs heavily on uniform text. No adoption is justified without affirmative two-link parity.

**Correctness, Budget, Boundaries, and Mask Arithmetic**
`fallback_octet` is sound and Lean-verified for 8-byte groups. Pre-setting bit 0 when `prior > 255` (`NEW_RUN`) correctly handles both the 8-byte path (where `prior & 255` could otherwise match byte 0) and `< 8` tails. In `append`, `mask == 0` clamps `trailing_zeros()` via `.min(bytes.len())`, and `flow.byte` maps `cells.len()` to `text.len()`, preserving exact span ends. Because `stitch_first` requires `at != 0 && range.start == 0`, `runs.last()` always belongs to the current call, making `scripts[cell_cursor - 1]` safe to stitch.

Budget order matches Exact3: `charge!(work)` bills the first cell, `uninterrupted().saturating_add(1)` caps `n` before wrap, and `due_chunk(n - 1)` advances `steps` without crossing a yield. No K borrow spans an `.await`. Rust still validates replies before K, preserving Exact3’s panic order (including `font_short_single_reply_checks_boundary_first`).

**Authoring, Syntax, and Ownership**
Ownership is a clear win: keeping `scripts` as `Vec<u8>` removes staging copies and trims the itemization future by 24 bytes versus `prior` (1,464 vs. 1,488). Explicit loops and named arguments work without syntax changes, though `fallback_starts` requires redundant in-loop bounds guards returning `0` solely to satisfy `certify no_trap`.

**Speed and Challenging the Rust Comparison**
The five-pair single-link survey is too noisy (duplicate swings reach ~25%) to establish parity. Crucially, the 50–91% `section`/`paid` gains over `ship` and `prior` stem from the `u8` layout, `flow.index`, and `due_chunk`, not K: safe Rust `aligned` ties K across workloads. Worse, `fused` beats K by +122.4% (`overflow section`) and +57.9% (`overflow paid`) by avoiding K’s 64-cell cap; `fused` only trails on mixed scripts because its naive 16-byte equality check stalls on short runs. A stronger Rust control combining SWAR over the full 256-cell budget would likely beat K on both.

To beat Rust while preserving `no_alloc`/`no_trap`, K must amortize ABI transitions—scanning up to 256 cells into a `[u64; 4]` mask or fast-skipping uniform spans—eliminate redundant in-loop bailouts through tighter static range proofs, and rely on cross-language inlining for short spans (`short`, `early`).

**High-Value Changes and Tests**
1. Prototype a 256-cell or uniform-skipping K kernel and add an unbounded SWAR Rust control before running the two-link benchmark.
2. Revise `research.md` to separate layout/budget gains from K-vs-Rust parity and report the `overflow` deficit.
3. Expand `fallback_tests.rs.in` for non-zero `cells.start`/`run.bytes.start` slices and invalid replies (empty vectors, overlapping ranges, out-of-bounds ends, and mid-scalar UTF-8 splits).
