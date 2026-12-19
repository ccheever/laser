# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localassess237.txt, SHA-256 0cbef56aec95d15da796937e5e5e1f2ddadf62066aebe69f2f9c347199ffb1a6

**Assessment (Draft; no ratification)**

* **Keep:** Checked local W procedures, the paired-view unsigned extent invariant (`Ready`), the atomic 4-word exit, and the separate concrete W leaf refinement (`contractsSound`).
* **Revise:** The requirement that pure helper calls and reloads remain observable trace events.
* **Withdraw:** `Early` as a performance optimization (retain only as a schedule-independence regression).

**Blockers vs. Advice (within the narrow model)**
No concrete correctness blockers remain within the stated scope (symbolic caller walk, concrete W leaf refinement, closed local interval, W/X data registers `0..15`). The earlier epilogue-entry and call-identity gaps are closed by the atomic exit check, `contractsSound`, and linked-image refusal tests.

*Advice:* All post-freeze workloads (`Early`, `Repair`, `Thin`) are same-author development trials; independent-author transfer is still untested. The caller remains symbolic—trusting decoding, UXTW addressing, flags, frame, and ABI—rather than concretely refined like the leaves.

**Challenging the Rust Comparisons**
No shipping baseline exists; these are constructed microkernels. The headline `Lift` gap (12.4–12.9× slower than `fast_lift`, 5.1× slower than `scalar_lift`) is an asymmetric comparison of *specifications*, not code quality. Rust inlines pure helpers, forwards the stored cell, reassociates the reduction, and auto-vectorizes, while K’s strict-trace contract forbids all four. Under matching obligations (`calls_lift`), K ties Rust at 1.000× with smaller code and stack.

**How K Could Beat Rust with the Same Guarantees**
1. **Extensional contracts for pure helpers:** Permit verified inlining, store-to-load forwarding, and frame elimination when no `bl` survives.
2. **Verified vectorization & unrolling:** Prove NEON schedules and associative `u32` multi-accumulators against the scalar source spec.
3. **Exploit ownership proofs:** K’s disjointness and `u32` extent proofs eliminate runtime alias/bounds checks; combining them with branchless/predicated schedules and registers beyond `0..15` can beat LLVM on short inputs and sparse loops like `Repair` (currently 1.33–1.38×), where LLVM stayed scalar.
