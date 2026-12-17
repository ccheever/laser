# LLP 0049.012.006, Equivalent reductions — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/regroupcode127.txt, SHA-256 b7c138bd6feed3f2dd958ade627bf550ce03d379e5346f7644d42299603fe843

**Findings**

- **High — Retry classification accepts incomplete reports.** `regroup::failed` accepts a recognized `rfl` diagnostic header alone, as its own test demonstrates. It also ignores arbitrary unprefixed diagnostics. A truncated report or an additional unrecognized failure can therefore trigger replay despite the RFC’s terminal-failure rule. Require evidence of complete diagnostics and reject unexpected output.
- **Medium — Matching can regress unchanged comparisons.** `Proofs::emit` compares every reachable helper sharing a key. If both sides contain identical sets of two differently grouped helpers, it generates unnecessary proofs even when corresponding helpers are unchanged. These consume the global 64-proof allowance and can starve later comparisons. Test reordered roots and unchanged heterogeneous groups.
- **Medium — Alternate tactics discard existing simplifications.** `strengthen` replaces the entire standard or wide finish. A multi-result packet requiring both ordinary simplification and AC reasoning may fail despite each field being independently provable. Exercise mixed-law records and preserve successful simplifications where possible.
- **Low — Receipts omit the compared operations.** They identify functions, blocks and theorem names, but omit the operation-specific scope requested by the RFC.

**Proof composition**

The checked chain appears sound. Successful portable decoding and ordered evaluation equality feed `sameDispatch`, which preserves marshalling failure. Typed helper equality then participates in the original caller theorem through machine-to-portable transfer. Structural keys supply no proof evidence. Equal optional results still cannot distinguish different causes of failure. Object-code execution remains outside the supplied semantics.

**Performance**

Neither passing probe establishes Rust parity. Compare matched, independently tuned and shipping Rust on both integrated scans, including short inputs, tails, paired uncertainty and memory costs. K could beat Rust through independent SIMD accumulators and delayed horizontal reduction, provided proofs preserve bounds, ownership, observable exits and fuel. Keep Rust pending evidence.
