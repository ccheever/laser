# LLP 0047.010.004, Private calls — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/proccode106.txt, SHA-256 6b7a54d73f8abdd34f8cbd676149b425aaa5bacc277a62b19c942d0b19893a1f

### Assessment

No silent wrong code was found in the Rust implementation (`procedure/`, `contract.rs`) for this register-only subset; `carried` and `instanceOK` soundly enforce backward liveness and per-continuation clobbers. However, Lean proof-boundary blockers, evidence gaps, and an Ibex3 regression remain.

### Blockers (Essential Corrections)

1. **No refinement theorem (`linkedImage` vs `image`):** `Private.returnsToCaller` only proves `AllReturn` on a 4-instruction `Links` projection, discarding body instructions, registers, memory, and credits. Nothing in Lean proves `linkedImage` preserves the expanded graph's credit bound, memory safety, or `Placement.OnPaths`. Prove simulation from `Private.valid` or mark the translation unverified.
2. **Concrete counterexample in `Private.summary`:** `summary` constrains `r.defined[to - r.base]` only along predecessor edges. If a routine has an unreachable instruction at offset `k` (e.g., after an unconditional `b`), a forged certificate can set `r.defined[k] := 2^48 - 1`, hiding undeclared reads at `k` from `inferred` and `vectorFits`. (Rust's `contract.rs::infer` rejects unreachable code, so this is a Lean proof-condition hole.) Enforce reachability from `0` in `summary`.
3. **No real-world sharing & missing RFC evidence:** `outlined.lsrm` calls `mergeRow` **once**, regressing code size (`141 -> 145` words) and prepared speed (`mini rows_old` up to `1.0164`) via 4 link/call words inside the `handler` loop. Static credit delta, Lean proof cost, and region-level `x17` saving are unmeasured.

### Future Work

- Formalize the `x17` (IP1) caller-saved leaf ABI assumption at the direct caller.
- Benchmark a multi-call-site real workload (beyond 19-word `shared.lsrm`) and hoist `x30 -> x17` save/restore to region entry/exit.

### Rust Comparisons & Beating Rust

Favorable ratios are weak baselines: `live_original` (~22% win) beats a hooked baseline, and `live_rust`/`rows_rust` (~1–5%) mirror K's fixed dense algorithm. Against independent safe Rust with the **same contract**, K is **32–34% slower** on `rows` (`rows_tuned` `1.32–1.34`) and **3.5–4.6% slower** end-to-end (`live_tuned`), and **37–40% / 12–15% slower** against `uncapped` and `specialized` Rust (`live_specialized`).

To beat Rust with the same guarantees, target algorithmic and boundary costs instead of outlining a single-use helper:
1. **Carry validated construction facts** across build/solve to eliminate the per-call entry `scan` (matching `specialized` safely).
2. **Replace dense full-pass sweeps** with a verified worklist/dirty-block or postorder schedule (closing the 32–34% `rows_tuned` gap).
3. **Avoid per-edge call overhead** in loops; outline only multi-site bodies with region-level link saving.
