# LLP 0038, Ordering bidirectional lines — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.005 and initial paired results. Subsequent corrections and measurements are in LLP 0038.
**Input:** Laser-Order.s0KUqf/panel/order.txt, SHA-256 661a1b889992d283286ce8d7c1eb86bf38fdb40dffc62d4e98040d224f732e79

**Revise 0038. Keep the experimental port and pursue the bounded 0038.005 trial now. Retain shipping Rust.**

### Correctness and ownership

- **Investigate an inherited L2 defect.** Both implementations initialize `lowest_odd` to 126. A line containing two level-126 cells and no odd levels enters reversal at 126, reversing both cells. Test two L characters inside 63 nested RLE embeddings, resolving the paragraph before slicing the line. Check against an independent Unicode oracle. Differential testing against shipping Rust cannot detect this shared defect.
- The corrected seek guard, reverse indexing, packed writes and paid phase transitions look consistent for reachable states. Add a permanent minimal stale-seek regression. `compare(..., 1)` actually resumes with three credits after its first call. Exercise constant-one and irregular schedules through every phase, including long removed runs, compact hyphens and cancellation.
- Rust retains ownership across pauses. Refusal can mutate scratch, and `advance` panics on refusal. Test an injected refusal after writes through the host adapter, proving no publication or successful resumption. Extend alias tests to output overlap. Lean’s 309 sites establish neither adapter safety nor permutation correctness.

### Performance and measurement

**The one-credit result needs explanation before interpreting latency.** Coverage reports identical calls and credits for `one`, `layout` and `full`. RTL spends 489 credits in 24 calls even under `one`. If each outer credit permits one visual transition, this is impossible. Trace outer budget, painter remaining, K budget, paid, phase and poll boundaries together. Distinguish accumulated or separately budgeted work from instrumentation error. Measure worst-case poll duration, including eager compact-hyphen initialization, absent from measured workloads.

K wins all shipping section comparisons but loses three against aligned Rust, precisely the identity workloads, by roughly 30–36%. Eleven ABI wins warrant inspecting generated code and wrapper costs. Benchmark an inlinable certified identity calculation, fuse reset-to-gather dispatch within the paid budget, and compare identical Rust variants. Consume actual indices and levels in section replay.

Public hyphen regresses 17.5% against shipping despite replay omitting the painter’s hyphen override. Measure direct output construction to eliminate expansion. Public overhead reaches 49 allocations and 96 peak bytes. Matched Rust shares K’s memory profile. Integrated layout loses six shipping comparisons, while all prior comparisons remain open. Require affirmative workload-level parity before adoption.

### Verifier and authoring

The equivalent nested rewrite demonstrates unnecessary control-flow sensitivity. Also test collapsing the identical nonzero branches. Trace the first invariant lost at entry, fallthrough or individual continues before blaming certificate sharing. Try alternate universally checked certificates with bounded search, reversed paths, overflow negatives and full-module cost measurements. Preserve Lean authority. Defer syntax and witness-format changes.
