# LLP 0049.017.012.002, Consecutive ranges in one entry — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rangesresult234.txt, SHA-256 74b7c4add2597050c194ea46150a1394ab1b9b6c7aef8927407c7ba48b489773

**Verdict: keep, experimental only. I am satisfied in this narrow scope.** No ratification; Rust stays in production. Fable authored Calibrate, so I am not independent on it.

**Review concerns**
- **ABI blockers:** fixed. Omitted and explicit `range 1` share a path; reversed arguments replay, swapped values are refused, `[1,1]` checks `(3,6)` plus memory.
- **Zero index:** sound. `Stage.initial` is a hint; every arrival needs maximal phase and `!used`, and `stageRun` derives `i = 0`.
- **Budgets:** `preflight` bounds both `withIndex` variants, but no test reaches the expression-budget refusal.
- **Quad stores:** asserted only; `quad.lean` is absent and the reader-store mutation is scalar. Add a vector-store mutation.
- **Boundaries:** stated honestly; the driver asserts `runtime_binding_verified:false`. Axiom output and the ignored test are not shown.

**Rust comparison**
- The motivating penalty persists: cascade/inline16 on mixed 0..16 is 1.12–1.18, every interval above 1. Against ABI-matched `abi16` it is unresolved (1.066, 0.993, 1.012; repeat noise ±5%).
- Wins at fixed 7–17 and 257 (≈0.90) come with trained predictors; 4096 is ≈1.000. That points to fixed costs, not throughput.
- One entry beats two calls by 4–8% on short inputs only.
- Controls are same-team Rust, and rotation moves K entries, probably not Rust code.
- Calibrate is 6–9× slower than Rust at 257 and 4096: the rules transferred, the performance did not.

**Timing versus qualification.** Timings rank schedules on one machine. Qualification needs runtime binding, caller exclusivity, an independent or shipping counterpart, and replication.

**Next improvement.** Attack the boundary. `Rest.transition` already forces status zero, so prove an infallible entry returning both fields in `x0`. That drops two stores, a reload, the status check and the disjoint-output obligation, strengthening the guarantees. Measure per length, mixed 0..64.
