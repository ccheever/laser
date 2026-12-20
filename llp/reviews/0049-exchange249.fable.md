# LLP 0049.017.014, Machine control across Laser languages — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchange249.txt, SHA-256 87c0d2c3a67a78336813a13b4481389be92a8cee5191f0c1c27c4edf1539d5ec

**Verdict:** not publishable as research fixtures until blockers 1–3 are fixed, and then only as labelled development fixtures. This is no selection and earns no qualification credit. Reviewed from the packet only; nothing was run.

## Blockers

1. **Cost is self-declared.** `Edge.cost` is provider-filled, and `Prefix.contract.allowed` ties neither `reads` nor `after.rest` to consumed input. The oracle `⟨⟨[], cat s.acc (scan s.rest)⟩, true, ⟨0,0,0⟩⟩` satisfies `Provides` at charge 1. So `3p+18` bounds tickets, not reads, and 0057.000's excess-read counterexample survives.
   - Fix: require `after.rest = s.rest.drop reads` and an answer that depends only on the read prefix.
   - Test: the oracle is rejected.
2. **The timing instrument lacks power.** The same-binary repeat spans [0.82, 1.18]. Shipping appears to have one layout (13 images), so placement varies numerators only. Latin-1 K/matched flips from 1.059 [1.008, 1.238] to 0.964. "No entry cleared" and K≈matched are nulls, not ties.
   - Fix: add shipping placements and pre-register a minimum detectable effect.
3. **`Return` overstates its denominators and has a soundness hole.**
   - The 24 sites and 128 rejections are 6 distinct windows and 31 mutants, since k≡matched and mixed≡expert≡tuned.
   - `mov xzr,x0; cmp xzr,x22` is accepted, because register 31 becomes tainted.
   - Untested: partial slot overlap, CBNZ into the window, external branch-in.
4. **Some claims are uncheckable here.** "K beat … repeated escapes and array16" has no rows in the packet and is post hoc. `compare`, `run`, `cases` and `edits` are absent, and tuned Rust has no digest.

## Rust controls

- **Hidden ABI cost:** matched Rust copies K's out-slot/status ABI, so the ratio hides that cost.
- **Missing arms:** register-return Rust, safe inlined scalar, shipping's algorithm behind the same noinline boundary, and LTO.
- **Guarantee parity:** safe `for &b in bytes` already equals K's guarantee (one bounds obligation, `lean_ensures: []`, no termination). It needs no unsafe bridge or `assert_eq!` trap.

## How K could beat Rust

- Implement the width-16 step `Prefix` already specifies, with a source-to-`issue` refinement. That gives vector speed where Rust needs `unsafe`.
- License full-chunk reads into granted padding, removing the scalar tail.
- Use `no_trap` to export an infallible register-return ABI.
- Discharge the 2³¹ guard from the VM length invariant.

## Allocation

Keep the weights. Spend the next unit connecting one path end to end: source → `issue` → linked words → both continuations. The transfer gate against O should be an O-authored provider that discharges `Provides` and passes `Return` with no checker edit. The 306–332 ms edit latencies measure Lean startup, not language evidence.
