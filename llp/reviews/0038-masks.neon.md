# LLP 0038, Paint windows and mask replay — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of revised evidence and the 0038.001 compiler trial. LLP 0038 and Draft 0038.001 record the outcomes.
**Input:** Laser-Paint-Windows.zqe3Aq/panel/masks.txt, SHA-256 482be723b57f4d45f0948ac87a7e7a8dd4606c9fd1bc3c1b77f66012c73e1981

### Decisions (Experimental Only)
- **Compiler trial (RFC 0038.001):** **Defer.** Keep the explicit `^ 0xffffffff` spelling until general unsigned `BitNot` lowering is justified.
- **Local port (LLP 0038 Paint windows):** **Revise with concrete edits** (keep narrowly as an experiment; no adoption).

### Compiler Trial: Trust, Traps, Value, Traces, Cost
- **Trap sites & trust:** `PureExpr::precise_mask_complement` safely restricts admission to `u32` `BitNot` over tracked `u32` locals, `u32` literals, or a single `BitAnd|BitOr|BitXor` of those leaves. Trapping ops (`Add..Rem`), casts, and deeper trees fall through to `expr_has_trap_site`, preserving trap sites. However, it adds a trusted Pilot↔C↔Lean correspondence and relies on `is_tracked_local` matching `vmap.local_var.contains_key`—a fragile invariant if `is_tracked_local` ever hits its `trace_schedule == None` (`!name.starts_with("__t")`) fallback.
- **Stale traces:** Omitting oracle reads breaks trace interchangeability. Lean’s `o'.step == exp` check catches length mismatches only on non-trapping exits, leaving trapping paths and same-count stale files exposed unless traces are version-stamped and cache-invalidated.
- **Semantic value vs. cost:** Explicit `^ 0xffffffff` already produces identical release objects, bindings, and Lean proofs (`project_correct`). Maintaining a 3-crate, 1-level-deep special case (where `~(a|b|c)` still silently degrades to `opaque u32`) is not worth the trace-coupling and maintenance cost for two kernels.

### Local Port & Challenge to the Rust Comparison
The port’s verification is solid (`prefix_correct`, `compose`, and named-function `project_correct` preventing vacuous passes), and it removes the hidden-line regression (-52.0%/-53.2% vs. `ship`).

However, **`research.md` understates K’s losses and confounds pipeline effects:**
1. **Omitted clear regression vs. Rust (`aligned`):** `research.md` notes only a 1–2% gap on `hidden`, omitting that K is *clearly slower* than `aligned` on `lines,spaces` (+7.7%/+5.3%, clearing floors in both layouts).
2. **Confounded `lines` vs. `project` gains:** Against `isolated` (shipping Rust + mask/grouped work), K’s `project` medians are 5–18% slower on `compact`, `latin`, `long`, `spaces`, and `sparse`, yet K beats `isolated` on `lines,long` (-14.8%/-11.6%, `faster`) and `lines,compact` (-13.7%/-13.1%). This implies K’s `lines` wins over `ship` partly reflect downstream vector/whitespace-branch differences rather than mask projection alone.
3. **Underpowered supplemental controls:** `extra/results/noise.csv` has repeat floors of 5–16%, leaving most `isolated` and `fast` comparisons inconclusive.

**Concrete edits to `research.md`:** Report the clear `lines,spaces` loss vs. `aligned`, separate projection-only from downstream-pipeline attribution via `isolated`, and state the `extra/` noise floors.

### K-Preserving Improvement
Apply the same 32-cell bitmask + `work.uninterrupted().min(31)` chunking to `restore_breaks` (`follow_text` over visible runs and `gap_cell` over omitted runs) and/or batched `hangs` in `project_window`, eliminating per-cell `laser_line` FFI crossings. This directly targets the remaining `spaces` regression (+9% vs. `ship`, +5–8% vs. `aligned`) while preserving K’s semantic authority, `no_alloc`/`no_trap` certification, and exact suspension points.
