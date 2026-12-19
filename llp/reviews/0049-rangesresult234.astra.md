# LLP 0049.017.012.002, Consecutive ranges in one entry — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesresult234.txt, SHA-256 74b7c4add2597050c194ea46150a1394ab1b9b6c7aef8927407c7ba48b489773

**Verdict — KEEP experimentally.** I am satisfied in this narrow developmental scope. Both ABI blockers are addressed. No ratification or production adoption.

- **ABI.** Implicit and explicit first-range record returns share the intended path. Constructor evaluation preserves written order while restoring declaration slots. Reversed arguments, swapped-value refusals, exact output slots and `[1,1]` provide convincing regression coverage.
- **Proof.** Zero-index specialization requires maximal phase and no consumed steps on every arrival. Count preservation and balance establish zero independently of the graph hint. Full-extent restart, ordered effects, empty passes and reader permissions look sound. Current Quad operations cannot store.
- **Budgets.** Preflight now bounds both specializations and the original expression. Statement and expansion tests help. Reconvergent expansion before preflight, replay exhaustion and diagnostic retries remain worthwhile stress tests.

The 95 legacy and six focused passes, 1,144 cases per program and independent linked-word mutation strengthen confidence. Lean establishes modeled equivalence. Frontend correspondence, caller exclusivity, provenance and runtime binding remain trusted. Retain `runtime_binding_verified:false`.

**Performance.** Across three actual layouts, Cascade beats separate calls on mixed lengths by 4–8%, yet loses to inline16 by 12–18%. It wins roughly 10% at 257. At 4096, one inline16 interval spans 0.798–1.145. Parity remains unresolved. Calibrate demonstrates transferability but substantial scalar regressions. Fusion changes observable events. Volatile Rust is diagnostic. No shipping equivalent exists.

**Highest-value next improvement.** Target mixed-length dispatch with guarded 4/2/1-word reader paths and cheaper SIMD initialization, preserving ordered accesses and complete handoff proofs. Inspect optimized Rust disassembly for eliminated status checks and output materialization. Repeat paired comparisons against matched ABI and inline Rust, including code size and memory costs.
