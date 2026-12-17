# LLP 0047.010.000, Window permissions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/permission102.txt, SHA-256 e5480df501b2d2abb60ccbb1c06ca89587790970e20906f3e914c34cc748ea42

### Step-1 Experiment & Diagnostic Review

**Decisive fairness issue.** `oracle.py` emits only raw Arm64 hex words. Forcing the Pilot-based candidate to decode mutated binaries and verify graph-to-word correspondence neutralizes its compiler-internal role and biases line-count and TCB metrics toward the independent decoder. The RFC also conflates an untrusted IR-level diagnostic with a word-level TCB checker; evaluate IR diagnostics on Pilot IR and TCB checkers on words.

**Decisive correctness & coverage gaps.**
- *Oracle gaps:* `oracle.py` omits stale witnesses, unknown encodings, out-of-range branches, and missing/duplicate roles—all pre-registered requirements. `diamonds()` ends every block with `b`, never testing inter-block fallthrough under permutation.
- *Misleading diagnostic:* Passing step-1's one-bit check does not mean `validImage` failed only from a "placement restriction." In `late.lsrm`, `combine` jumping to `normals` violates both `windowOK` and `checkWord`'s syntactic PC-order rule (`pc < c.start`), and step-1 cannot rule out clobbered base registers (`x9`), wrong-row debits, or lifetime violations. An advisory diagnostic must report the actual failing Lean clause, not infer safety from one bit.

### Challenging Rust Comparisons & How K Can Beat Rust

Beating shipping Rust by 19–22% reflects layout and algorithmic differences, not compiler superiority. Trailing tuned capped Rust by 31–36% while beating matched dense Rust by 3.2–4.3%—with `adjacent_skip` still spending 99.6% of the step budget on wide buffers—proves the gap is **algorithmic and representational**, not branch scheduling. Prepared-input timings also hide wide-buffer conversion costs.

To beat tuned *safe* Rust with the same guarantees:
1. **Compact, shared layout:** Drop forced wide buffers; verify narrow bitsets at entry and let readers consume the writer's representation directly.
2. **Work reduction:** Use a verified worklist or postorder pass, skip zeroed first-pass loads, and elide unchanged `stp` commits.
3. **Proof-backed elision:** Use Lean-checked loans to eliminate bounds checks and aliasing reloads that safe Rust retains without `unsafe`.

### Retain

Keep Rust in production and all existing Lean and caller checks unchanged. Retain portable executable semantics, explicit lexical ownership (`edit`/loans), independent oracles (preventing Exact3-class bugs), untrusted-proposal/trusted-checker separation, and paired whole-call benchmarks. Do not ratify a checker redesign from step 1.
