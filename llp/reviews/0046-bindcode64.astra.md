# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindcode64.txt, SHA-256 a2a738d1f9b29c6b9658edee029dd2cbc7ccc8cd343332fd082dec884bd9ecc6

## Independent review — LLP 0046.042

**The counted induction looks sound within its model. The main remaining risk is correspondence between that model and emitted execution.** Successful Ibex3 replay establishes useful proof feasibility. Performance remains unresolved.

### Findings

1. **High — Portable extraction remains a shared trust boundary.** Both structural validation and Lean packet construction use `portable::step`. A mistaken interpretation of a guard, assignment, field order or load-after-store can therefore survive both checks. Lean independently decodes the words but receives an already extracted transfer. Add differential tests against ordinary K execution, including sequential state dependencies and reads following stores. Mutate extraction itself and demonstrate that the independent execution oracle catches discrepancies.

2. **High — The call theorem abstracts physical memory and execution.** `trips` establishes the cursor/count relationship, and `Extent` establishes conditional natural-number bounds. However, `Frame.rows` has no enforced row width, column-count correspondence or physical address interpretation. `outside` is preserved by construction. The transition from decoded control instructions to `counted` is also modeled directly. Document these limitations precisely. The stated export alias checks address exclusivity at that boundary.

3. **Medium — The supplied caller provides limited evidence of proof preservation.** `try_rows` accesses eight fixed state indices after checking length. None depends on a returned value. Add a caller whose eliminated check depends on the selected computation’s result or edited contents, where supported. Compare exact approved and emitted sites across portable, proved and forced-check builds. Exercise malformed ranges through a caller that actually reaches `sweep`.

4. **Medium — Verify emission restrictions explicitly.** The shown proved emitter rejects portable alternatives as inline-record targets. Confirm selected alternatives are rejected downstream too. Demonstrate refusal of instrumented fuel, mixed-module unsupported certificates and mismatched evidence. Script identities are provenance metadata, outside the theorem.

### Tests before landing

Mutate branch displacements, countdown register, flag-setting form, writeback, vector pairs, scratch initialization, immutable stores and bridge permutations independently. Include zero, one and multiple trips, nonzero lower bounds, maximum legal arithmetic, sentinel storage and distinct state lanes. Check linked symbols and actual calls for both schedules.

### Rust comparison

Separate identical-word caller overhead from optimized Rust algorithm performance and shipping Rust integration. Match validation, ownership, allocation, outputs and pass limits. Report paired uncertainty, memory and build costs.

K could win through verified caller-check elimination, reduced state marshaling and scheduling independent loads earlier to hide dependency latency. Measure each separately, including short spans where bridge costs dominate. Keep shipping Rust until primary and integrated workloads establish parity or better.
