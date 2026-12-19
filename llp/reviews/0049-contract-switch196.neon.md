# LLP 0049.017.011, Composition by contract, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/switch196.txt, SHA-256 1942c0e8bec27bf2fbc57c17ccccfe83770e15432502afe3f37b504a2b362ce4

**Verdict:** Meaningful implementation change with a preserved consumer; no soundness blockers or vacuity found. One coverage gap in `switched` and minor hygiene items should precede landing. No ratification.

**Meaningful change & consumer preservation:**
Yes. `_elm_refill` (`switch/feed.lsrm`) genuinely alters control flow by adding a second loop header (`cached`, PC 19) that forwards `w7` to `w8` and skips `ldur w8, [x9, #-4]` after an append. `switch/Cached.lean` proves this via a two-header `splitLoop` with `Bool × Mark` ghost state carrying the `cached` invariant, discharging `runWriter` with the original signature. `stage.py` keeps consumer proof bodies byte-identical across `Elm` and `Fir`; `Joint.lean` (`sameLink`) verifies both callers share `_elm_fare` and identical words except `bl`/`b` relocations. `Joint.log` shows only standard axioms (`transfer` uses none), `wrongID` grounds the `mov w8, w4` mutation in a concrete wrong execution (`pack 3 3 ≠ pack 5 3`), and `replay.sh` confirms `wrong.lsrm` is refused.

**Tractable fixes before landing:**
1. **Hot-path gap in `switched`:** `revisit` only runs `twoPops` (zero appends), so `Switch.switched` never executes the `cached` header. Although `Fir.billed`, `through`, and the 4,608-visit C driver cover it, add a concrete switched-provider witness that appends twice and traverses `cached` on `Elm`-returned memory.
2. **Scope hygiene:** Pin the README/freeze-manifest note, and keep explicit that `stage.py` performs independent semantic replay (duplicating namespaces and `Reusable`), not modular `.olean` reuse or inter-visit host modeling.

**Rust comparisons & how K could beat Rust:**
Comparing hand-tuned Arm64 (`refill`) against shipping Rust is only fair if Rust gets the same top-element register cache and LTO-inlined `fare`; safe Rust already matches `&[u32]` prefix passing and register returns. With identical guarantees, K's credible paths to beat safe Rust are:
- **Verified uninitialized storage:** proving live-prefix initialization without zero-filling or `unsafe` (`MaybeUninit`).
- **Private multi-exit ABIs across replaceable boundaries:** jumping directly from `invalid` to a reject continuation and from `ok` into a guard-free `fare` with `(ptr, count)` in registers, avoiding enum/bounds overhead where LTO cannot inline.
- **Entry-discharged bounds/aliasing:** eliminating residual per-iteration checks in in-place mutating loops via `Loans`/`Areas`.
