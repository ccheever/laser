# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode269.txt, SHA-256 81543904e9cf73aac6a7dab1dc794d3d576f72e5462ad90588e228f560092ff3

**Material Issues & Regressions**
1. **Pilot `RowEdit` view trap (`eval_builtins.rs`)**: `cross_record` for `(Ty::RowEdit, Ty::RowEdit)` matches only `Val::Slice(items)` without `make_owned()`. *Counterexample*: passing a `Val::View` (e.g., from `take`/`tail`) to an `edit Slice[Row]` sibling parameter traps with `Unsupported`.
2. **Pilot O(N) copy & missing cost test (`slice_views.rs`, `row_calls.rs`)**: `share_inputs` only shares `Ty::Slice | Ty::SlabView`, omitting `Ty::RowEdit` locals passed as `In`, causing an O(N) clone in `eval_pure` before `v.share()`. Additionally, `row_calls.rs` omits the RFC-required regression proving access cost is independent of unvisited world size (only a 2-element bad-tag check exists) and tests preconditions rather than direct bounds traps.
3. **Design choices (not bugs)**: `check_row` validates `(origin, name, size, align)` and defers nested field checks to load-time `cross_record`; `hash_aggregates`/`public_type` and `both.c` properly cover same-size cache invalidation, import-order invariance, and combined headers; implicit `export_abi` on `pub fn` is retained by design.

**Challenging Rust Comparisons & K Speedups**
Comparing against a checked Rust loop understates idiomatic Rust, which elides bounds checks via iterators, monomorphization, and LTO. K can surpass checked Rust while preserving guarantees by:
- Lowering verified `requires` and exclusive-edit (`InOut`) proofs to LLVM `assume`/`noalias`, eliminating redundant bounds checks and unlocking SIMD.
- Separating internal sibling calls from `export_abi` boundary guards so sibling calls inline and pass `(ptr, len)` in registers.
