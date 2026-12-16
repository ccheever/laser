# LLP 0038, Walking a borrowed run — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the immutable run experiment and the first timing run. See LLP 0038 for test extensions, controls and dispositions.
**Input:** Laser-RunWalk.7G7SYz/panel/runwalk.txt, SHA-256 d992e6e781680760003dcb0800b7954c2eef7755955f05a884aa49c5595440cb

**Verdict: Keep experimentally (revise draft slightly).** All seven builds match, 969/969 safety sites pass, and `spaced` improves 24.75%/25.59% over prior K with shipping Rust untouched.

**Correctness & ownership:** Borrowing `&'a CachedRun` from immutable `Prepared` makes `Cursor<'a>`'s `ptr::eq` sound against ABA reuse. The gap is the ABI trust boundary: `@export_abi fn intrinsic_walk` assumes strictly increasing clusters without checking them. Portable safety (`no_alloc`, `no_trap`) holds, but semantic correctness relies on an unchecked host precondition (`cache_order`), and Lean's `Rising` proof is unlinked to K or `cache_order`. State this trust contract explicitly in the draft. Also note that `lines.rs` clears `cursor` on refusal even though `Prepared` never mutates, forcing unnecessary rescans.

**Syntax, authoring & RFCs:** No new language RFC is justified. The forward-call diagnostic was clear and trivially fixed by reordering. The 13-argument ABI signature reflects a too-narrow per-segment boundary, not a syntax gap; a parameter record or coarser entry solves it cleanly.

**Rust comparisons & gaps:** Wins over `ship` in `width_captures` (-12.86%) and integrated `captures` (-5.01%) largely stem from earlier allocation reductions, not the walk. Against `matched` Rust, K still loses `segments_spaced` (+9.80% despite zero refusals and 593/727 hint hits) and non-walk controls (`ascii` +17.67%, `marks` +10.72%, `mixed` +7.67%). In `captures`, 3,984 `cache_order` calls scan 160,929 rows for only 11,618 walks (~2.9 walks/check), with 1,812 refusals forcing restarts.

**Next improvement & beating optimized Rust:** Per-segment FFI marshaling, cross-ABI non-inlining, and repeated order rescans explain why K trails `matched` Rust. The data directly supports widening K's boundary to the multi-segment width loop over immutable `Prepared` slices while retaining run-order certification across non-mutating refusals. That amortizes FFI, lets K inline `walk_lower`/`intrinsic_sum` with cursor state in registers, addresses the slow fallback controls (`ascii`/`rtl`/`marks`), and keeps K's portable safety guarantees without machine-code proofs.
