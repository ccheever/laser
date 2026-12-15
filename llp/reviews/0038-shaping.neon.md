# LLP 0038, Shaping run boundaries — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ShapingRuns.zTaJyt/panel/shaping.txt, SHA-256 bb19bd7a3ae18e860e8dfea6aaca374e5cd0d4d0e5a0efcb21de1299501055e0

**Recommendation: Defer.** Do not adopt this port or freeze LLP 0038#shaping-run-boundaries yet; revise the Rust baseline and cursor design before the main study.

**Authoring, Syntax, and Correctness.** `shaping.lsrk.in` is concise and certified on the first try (`facets no_gc, fuel`; `certify no_alloc, no_trap`), though magic bitmasks (`511`, `3584`, `4095`, `129`) need named constants. Net authoring cost is still negative: the 95-line Rust adapter and bit-packing are harder to audit than the original loop or `fused.rs`. Correctness is well-tested—all six suites and 12 dumps match, covering NaN, `-0.0`, and window joins—confirming adjacent `same_metrics` matches head-of-run checks. Still, Lean’s 628 safety sites prove trap-freedom, not functional equivalence, ABI, or machine code.

**Ownership, Scheduling, and Refusal.** Ownership is sound: `Cursor` owns `[u32; 128]` and lends `&mut [u32]` synchronously to K, keeping exclusive loans off `.await` points. However, removing one heap `Vec<u8>` (2–5400 B) bloats the `itemize_steps` future by +496 B over `ship`/`prior` (1736 vs. 1240 B) and +536 B over `fused` (1200 B). Scheduling cleanly charges once per cell without crossing a 256-step boundary, though dropping the upfront level pass shifts suspension points. On refusal, the host assert gates K’s partial-prefix mutation on `count: 129`, but `pack`’s lookahead can panic on an invalid style or short `levels` before an earlier shaper refusal. To preserve refusal order, use checked `.get()` in `pack`, truncate the window before the first invalid cell, record a deferred failure in `Cursor`, and panic only after preceding runs clear `fallback_runs`.

**Performance and the Rust Comparison.** The survey does not justify K. Against `aligned` (checked Rust `compact`) and `forced` (all checks kept), K falls within duplicate noise—its 399 elided checks buy nothing measurable. Worse, `fused` is an unfair Rust baseline: it pays a per-cell async `charge!` and re-reads `special(head)` and `styles[head]` every step. K only beats `fused` on long-run sections (`prose`, `overflow`, `marks`, `late`, -12% to -23%) via synchronous `due_chunk` batching, while losing on `short` (+86.5%), `early` (+57.5%), and `brackets` (+38.9%) from double-pass packing and un-short-circuited `binary_search`. In `prepare`/`full`, gains largely vanish. Both planned revisions—shorter windows and skipping reflexive same-style `same_metrics`—help, but equally benefit batched Rust.

**How K Could Outperform Rust.** Without language changes, K cannot beat a fair batched safe-Rust loop while Rust still scans every cell to pack `u32`s. K must own the hot scan over flat slices (cell flags, style IDs, levels) and replace per-cell `binary_search` with a monotonic two-pointer merge over `splits`, eliminating packing so check elision targets hot multi-slice indexing. Add a batched direct-Rust arm to the main study; without parity there, withdraw.
