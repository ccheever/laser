# LLP 0038, Refitting a shaped line — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the refit port and Rust comparison. LLP 0038 records the outcomes.
**Input:** Laser-Refit.nYLaVh/panel/refit.txt, SHA-256 587384e1f694c105e7fb2a3a02bf1882458cd2eedf0241e00f8d3326c7eb7013

**Verdict:** **Revise** for experimental work; keep Rust in production. The port proves functional feasibility across an ownership boundary, but its API regresses ergonomics and loses decisively on isolated decision speed.

**Ergonomics & Syntax:** Named records, field forwarding, and `no_gc`/`no_alloc, no_trap` annotations read cleanly. However, replacing Rust’s `Attempt` enum with sentinel bounds (`high=0`, `high=1`, `low>0` implying a cached line), six positional scalars, raw `u32` action codes, and explicit wrapping operators (`-%`, `+%`) makes invalid states easier to construct and adds defensive panics and casts in Rust.

**Correctness, Ownership & Proofs:** Keeping `PaintJob`, `best_line`, and buffers in Rust—and storing `attempt.index` across `Poll::Pending`—cleanly preserves ownership, suspension, and cancellation (all 401 first-line drops, 70 cached, released all heap). Collapsing `Attempt::Best` into `REFIT_WIN`/`REFIT_REUSE` preserves the cursor rule and handles non-monotone fits identically to Rust. Crucially, `Refit.lean` is a detached natural-number model of one choice list; it verifies neither `u64` wrapping, `f64`/NaN `within_offer`, emergency switching, nor the K/Rust implementation. Implementation confidence rests solely on testing (259,842 small tables, edge tests, differential traces), not machine-checked code proofs.

**Performance & Challenging Rust Comparisons:** K loses 12/12 `section` cases to `ship` (+145–238%), `prior` (+146–243%), and `aligned` (+54–120%), while all 36 integrated comparisons against those arms stay open. Both Rust comparisons have blind spots:
1. `ship`/`aligned` inline the decision, letting LLVM constant-fold checks and eliminate record traffic—exposing both C-ABI overhead and extra validation/marshaling in K. Meanwhile `section` uses monotone synthetic `paint()` inputs, under-testing branch misprediction.
2. `call` (no-inline) still avoids full C-ABI/`Result`/cast overhead, yet beats K on `single` in `layout` (+19%) and `one` (+16%). Integrated timings largely mask per-decision overhead behind shaping, except on tiny `single`.

**How K Could Beat Optimized Rust:** Enable cross-language LTO/inlining to erase the FFI boundary; coarsen the boundary to keep the search/scan loop inside K; return compact register-passed tagged enums; and add compiler range analysis so K proves `no_trap` without `-%`/`+%` or redundant checks.

**Blockers & Language Experiment:**
- *Continuing experiment:* No hard blockers; replace sentinel state with a tagged enum and diagnose the `single` loss vs `call`.
- *Replacing Rust:* Blocked by zero positive parity evidence (all integrated open, all `section` lost), `single` regressions, unverified model-to-code gap, and weaker state typing.
- *Distinct language experiment now?* **No.** Bottlenecks stem from FFI granularity and compiler optimization, not language gaps established across multiple callers.
