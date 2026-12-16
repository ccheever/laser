# LLP 0038, Paragraph widths and trimming — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of paragraph preparation, Rust controls, verification limits, tests and measured costs. LLP 0038 records the outcomes.
**Input:** Laser-Paragraph.HZ1Fhf/panel/paragraph.txt, SHA-256 c84fccfa5b2b7f7201e44dbe08e2e8c7695d06dd078a30b26a2d111ee7974a2c

**Verdict: Revise.** Keep this path on the experimental branch, but block the next experimental section until performance, verifier ergonomics, and measurement gaps are resolved.

### Actionable Objections (Priority Order)

1. **Performance & flawed Rust baseline.** Comparing K against unbatched `ship`/`prior` credits K for batching (amortized `charge!(work)` and fewer `Vec::push` checks). Against `aligned`—which mirrors K's 64-cell batching and 1,280-byte scratch—K is slower on *all 19* `columns` inputs in the default layout (+0.8% to +15.1%; `churn` +15.1%, `kana`/`thai` +11.1%, `unbroken`/`gap`/`hidden` +10.4%), masked as "18 open" by 7–16% noise floors. Against `ship`, K regresses badly on `churn` (+203.5%), `shy` (+59.1%), and `short` (+32.6%). Even `aligned` is suboptimal Rust: it still copies `edge_width` into stack scratch and mimics K's 15-argument boundary.
   *Faster K without weakening `certify no_trap`:*
   - Propagate pre-loop slice-length facts into guarded loop branches in K's VC generator, deleting the 6 per-iteration guards in `measure_cells` (`if i>=left.len or i>=right.len`, `if next>=edges.len or next>=removed.len`, `if next>=ends.len or i>=starts.len`).
   - Specialize kernels by `(decorated, indexed)` to eliminate in-loop branches and shrink the 15-argument ABI.
   - In `WidthPlan::append` (`paragraph.rs.in`), batch consecutive styles sharing `(mode, letter_spacing, word_spacing)`, skip zero-initializing `left`/`right` when `edge_width.is_empty()`, and avoid `extend_prefix` zero-filling (`resize_with`) before K overwrites.

2. **Ergonomics & syntax.** `measure_cells` takes 15 positional arguments (9 slices, 6 scalars) using empty slices as `Option` sentinels. Repeating redundant bounds guards inside hot loops and rewriting indexing as `limit-(n-next)` solely to satisfy Lean degrades maintainability. No new syntax is needed, but a checked slice-bundle/struct ABI and path-sensitive VC propagation are.

3. **Ownership & memory overhead.** Loan discipline is sound—all six `&mut` loans end before `.await`, simplifying cancellation. However, the isolated future grew +128 bytes (`400 -> 528`), `job` peak heap grew +112 bytes on every input (`prior` vs `k`), and total stack depth (including 1,280-byte scratch in `append`) is unmeasured.

4. **Correctness scope.** Differential testing (556 schedules, 19,346 corpus, bit-exact `f64`, cancellation) is strong, but Lean's 147 discharged sites leave numerical equality, flag semantics, and FFI `&mut` aliasing unproved.

### Blockers Before Next Experimental Section
- **Performance:** Eliminate `churn`/`shy`/`short` regressions vs `ship` and achieve parity against an idiomatic batched Rust baseline (not just `aligned`), tightening benchmark noise floors (currently up to 20%) so integrated `job`/`editable` effects are observable.
- **Compiler/Verifier:** Add loop-invariant slice-length propagation so authors need not write redundant runtime guards inside verified loops.
- **Evidence:** Measure total stack depth and explain or reclaim the +128B future / +112B `job` peak heap growth.
