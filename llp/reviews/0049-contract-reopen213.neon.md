# LLP 0049.017.011, restoring room after a pop, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions to Rust, timing order and paired-path checks. One placement and register convention completed.
**Input:** Laser-Ibex3.M7rKdG/panel/reopen213.txt, SHA-256 7c7d8653ab5b44c85df8f0fc754302ec799dbc479157146c698245e3156d332b

**Soundness**
The `reopen` proof architecture is sound. `Window.lean` ranks `batches` by remaining input (`a.len - i`) rather than `limit - i`, correctly handling `limit` growth after pops. `openWindow` and `fastPath` establish exact window bounds (`min(cap - n + i, len)`), while `resumeGroup` rules out zero-consumption back edges by requiring `scalar` to either publish or consume an edge before returning to `test`. `Reschedule.lean` transfers `ElmLoop`'s proof to `FirLoop` via `Region.transfer` (`align_blocks 16`) across six named ports. `audit.py --replace-writers` enforces SHA-256/inode identity for inherited `.olean`s and prevents shadowing. `Recovery.lean` properly witnesses that the exact linked writers reach `pair` after two pops on a full buffer, whereas the `stuck` mutation misses `pair` despite identical final edits. All checked theorems use standard axioms only.

**Authored Scope**
Scope boundaries held: the author supplied only `feed.lsrm`, `refill.lsrm`, `Scalar.lean`, `Window.lean`, and `Reschedule.lean` without modifying the compiler, model, portable source, callers, or compiled proof library. Integration separately added `Recovery.lean`, `renew.rs`, `tasks.h`, and harness wiring.

**Comparison Fairness & Rust Challenge**
There is no shipping Rust implementation for Trail; no production Rust claim applies. Comparisons against `gale.rs` (Tuned Rust) are structurally unfair: `gale.rs` processes four inputs with NEON (`vst1q_u32`), inlines `feed` and `fare`, and omits the first store on double cancellation, violating K's exact intermediate write-log contract. Even `renew.rs` (Matched Rust) allows inlining and store combining without machine-level store-order guarantees. The `tight_task` suite fairly isolates full-buffer recovery, and Williams-design ordering mitigates sequence bias.

**Claims & Blockers**
- **Blocker:** Only the first `x6` link is complete; full four-link replay (`front`/`back` × `x6`/`x7`) and `reopen` timings are still in progress. Do not claim runtime wins until all four images and paired timings finish; enforce the stated "retain transfer only if it loses" gate.
- No soundness blockers found.

**How K Could Beat Rust With the Same Guarantees**
Under identical guarantees (exact write log, no store elision):
1. **Cache top-of-stack in a register** across `batch` iterations to eliminate the repeated `ldur [x9,#-4]` per pair.
2. **Widen to 4-input NEON batching** (`ldp`/`stp` or `ld1`/`st1`) while preserving all cancellation stores.
3. **Fuse `feed` and `fare`** by maintaining a running fare accumulator in a register, eliminating the second memory pass over `trail` (requires a new prefix-sum invariant).
