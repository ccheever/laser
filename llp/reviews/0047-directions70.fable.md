# LLP 0047, Compiler alternatives — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/directions70.txt, SHA-256 c4cf0e854f1859c93adb7e0280f1d55cd74537f4a7baaea4f26c73a65b3d5ff9

**Read-only review from the packet alone. Nothing here ratifies LLP 0047.**

## Framing challenges

- **Missing axis.** The three questions (who discovers, where facts come from, what is checked) omit the one the data favours: which work exists at all. The hand leaf leads scheduled Rust by 0.3–4% yet loses the integrated comparison by 2–5%.
- **Unpriced facts.** Schedule and direct proof both presume the 17 spans are worth proving. No unchecked control prices them.
- **Misattributed gap.** The 20–23% is K against its own compiler; safe Rust closes it from ordinary source. That is a backend finding, not a control finding.

## Rust comparisons

- **Shipping Rust** is a different algorithm and allocation profile (120,560 vs 98,400 bytes). Its 24–25% is not compiler evidence.
- **Scheduled Rust** was written after the hand schedule by the same author, panics instead of returning a sentinel, carries no fuel, and its addresses never moved between link orders. The fixture pays a wrapper and five stack arguments. Guarantees and boundaries differ in both directions.
- **Beating Rust.** K can win only where safe Rust cannot follow: content facts surviving a loan, total failure without panic paths, and Lean-checked refinements of one source. Elsewhere expect a tie.

## Approaches (★ should surprise both camps)

1. ★ **Skip the confirmation pass.**
   - Bet: if no row read through a non-forward edge (target index ≤ reader) changed in pass k, pass k+1 is a no-op. Return k+1 unexecuted, with limit and fuel still honoured. This needs one Lean theorem over the portable semantics.
   - Test: count removable passes in the existing snapshots; at most 113 of 249.
   - Kill: under 15% of row visits removed on either app.

2. ★ **Stage against the immutable loan.**
   - Bet: all control flow depends only on graph and edges, so binding-time analysis derives a run-length plan from the single source.
   - Test: measure fast-path run lengths over the 3,808 and 3,133 rows, then hand-stage K and Rust.
   - Kill: plan cost not repaid within observed pass counts.

3. ★ **Derivation-carrying code.**
   - Bet: the agent submits a chain of Lean-proved local rewrites from the compiler's own output. Guards are transported, never re-inferred.
   - Test: encode the three-word decrement move, accept the legal edit, reject the flag-setting one, then derive the row loop.
   - Kill: a nonlocal rule is needed, or more than about 12 rule kinds.

4. ★ **Total data, no facts.**
   - Bet: a zero sentinel row replaces NONE and clamps replace guards, so no witness is needed.
   - Test: unchecked (diagnostic only), checked and clamped Rust at one schedule.
   - Kill: the checked–unchecked gap sits inside `rows_noise`. That also kills the speed case for validated indices.

5. **Static fuel.**
   - Bet: pass cost is a function of the validated graph. Charge once per pass and fall back to stepwise when fuel is short.
   - Test: confirm identical per-pass budgets across the 521 replays, and time K without fuel.
   - Kill: any pass-variant count, or fuel under 2% of solve time.

6. **Construction is validation.**
   - Bet: a private entry typed by a sealed constructor result deletes both validation loops and the scratch scan. Those are three traversals of up to about 550 KB before pass one.
   - Test: time the prelude against the passes on each app.
   - Kill: prelude under 5% of solve time.

7. **Backend ledger.**
   - Bet: K's deficit is a few general codegen faults.
   - Test: transliterate `carry.lsrk` to C with identical checks and fuel, compile with Clang, and diff the row loop on the Arm64 graph.
   - Kill: the transliteration is still over 10% behind scheduled Rust, which blames source semantics. Within 5%, machine regions lose their speed motive here.

## Top two

**1 and 6.** Both delete work instead of accelerating it, and both sit where the integrated evidence points. They need only existing snapshots and timers this round, and neither adds trusted native code. Give Rust the same changes. K's claim then becomes one readable source with a checked refinement, not raw speed.

- **Combine** 1, 5 and 6 under one sealed-graph witness. The constructor yields extents, the non-forward target set and pass cost. Skipped passes need the static fuel charge to preserve trap behaviour.
- **Run first:** 7, as the control.
- **Don't combine** 3 with 7 in one trial, because attribution confounds.
- **Don't combine** 4 with witness-based check removal. They are substitutes, and 4 prices the other.
- **Keep 2 apart from 1.** Fewer passes shrink staging's payback window.

The 113-of-249 bound and the prelude share are my inferences from packet counts, not measurements.
