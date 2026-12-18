# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/pathcode163.txt, SHA-256 99c542177b6a374d4e7dadd2850676eafebf070a0bc77c7fe52a86e80bc88d88

**Verdict — promising bounded reuse.** The second freeze provides credible evidence of reuse. The first exposed genuine normalization dependence. Proof time increased roughly 5×.

- **Path.** `wp` correctly rejects missing instructions, exhausted fuel and failed executed steps. However, `Reaches` admits `.same`, and a cut can precede a faulting instruction. Export a positive-step theorem for non-return starts and require continuation proofs for every reachable cut. Test a cut immediately before a failing load, a missing return and a nondecreasing self-edge.
- **ClearMachine.** Exact ordered writes, replay and decreasing remaining length are strong. Unique backward test, decrement, scratch register and SIMD register restrict generality. Try two scratch registers, multiple equivalent returns and a split decrement. Add matched-image mutations that corrupt flags, invert the back edge or return success prematurely.
- **Clamp.** Empty writes correctly exclude paired stores. The theorem lacks output alignment and image separation. Add both, plus mutations reversing CSEL operands, changing unsigned conditions and writing the wrong result.
- **Trust.** Kernel checking establishes agreement within the partial model. Independently validate decoder semantics and linked-image provenance. Require explicit axiom reports for both final theorems. An unsolved goal alone cannot distinguish semantic rejection from tactic fragility.

**Performance.** Try issuing `subs` before four independent stores, retaining ordered writes. Cache decoded obligations to reduce proof cost. Compare identical schedules against Rust inline assembly alongside ordinary and tuned Rust. Report paired uncertainty, code size, memory costs and integrated timings. Keep production unchanged pending demonstrated parity.
