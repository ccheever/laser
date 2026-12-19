# LLP 0049.017.011, read rule and split checks, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the additional tests and transfer results.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer206.txt, SHA-256 7053b51f70b2a91d8c6f14938b472f0b53fcce3a890c9b9e641f4009a7af9e79

**No material defect found in the added proofs. No ratification.**

- **Transfer.** The eight final replays close the outstanding `Prefix.consume` issue. `lastZero` and `alias` cover the requested edge cases. Ibex3 demonstrates genuine reuse across five placements while retaining explicit separation, injectivity and byte permissions.
- **Scope.** The 236,196 cases per arm check integrated status, live count, price and complete destination storage after each visit. They cannot detect incorrect consumed counts or overwritten intermediate stores. Capacity exhaustion can leave an unconsumed suffix that the second visit skips. Describe these as independent chunk submissions. Matching all six instruction bodies strengthens applicability, although sanitizers instrument the C driver only.
- **Measurement.** ABBA averages increase from 10.75 to 16.06 seconds (+49%), with peak footprint rising approximately 37%. This measures the revised proof including its additional import. Two observations per version cannot isolate the forwarding rule’s cost.
- **Rust.** Ibex3’s actual controls strengthen transfer evidence. Incidental timings and doubled or tripled scratch storage leave production parity unresolved. Trail still lacks shipping Rust. Benchmark optimized pointer-cursor Rust retaining ordered writes. For K, specialize sustained empty-prefix cancellation and reopen capacity windows after pops, preserving exact histories and ownership.
