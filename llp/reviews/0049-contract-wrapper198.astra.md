# LLP 0049.017.011, Composition by contract, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/wrapper198.txt, SHA-256 2731a314bcdcaf2b66ff201a319858f4768c37a7ffc5069257a22cce7d8fffcb

**Independent review of `7bb3d961e` — revise before extending the experiment.**

### Blockers

1. **Quotation fidelity remains trusted.** `check_text` establishes that the emitted definitions elaborate. It establishes no correspondence between typed IR and `Compose.Function`. `compatible` conflates scalar widths, `assign` checks only arity, and `caller` never validates returned values against `Layout`. Add an independent structural comparison against checked IR, including field order, widths, argument modes and return shapes. Test reordered same-width fields.

2. **Leaf classification changes observable semantics.** `Graph::visit` treats every call-free scalar helper as an event-producing, budget-consuming leaf. Adding a helper can therefore change the trace and fuel requirements without changing the intended provider boundary. Make observable leaves explicit or distinguish internal evaluations from provider events. A call-free scalar helper using record fields also unexpectedly loses field support.

3. **Traversal limits are weaker than advertised.** `emitted` bypasses depth checks for previously visited callees. A shallow first traversal can conceal a longer subsequent call chain. `quote` also resets body depth to zero. Compute maximum reachable depth over the DAG independently of emission order. Document whether limits concern syntax, traversal or execution.

4. **Replay evidence is incomplete.** The packet supplies terms and axiom reports but lacks a reproducible client build recipe binding the exact K input, exporter, emitted fragment, imported artifacts and Lean version. Preserve these alongside resolved imports and independently checked image bytes. `Trial.same` cannot identify x7 by itself.

### Evidence and controls

`sequence` correctly propagates early returns, and `collect` preserves ordered writes. `composed` derives successful executions from bounded inputs and ownership, avoiding a success-premise tautology. However, `settle` accepts any provider independently of the flag. Only `ImageCheck.composed` establishes the selected pairing. The two writer quotations have identical executable bodies. This demonstrates substitution across machine implementations, with limited evidence for behavioral diversity.

Add negative controls for reversed selection, flag `2`, missing early return, wrong packet half, stale reader memory and omitted repeated writes. Test rejection of calls inside loops, recursion and unsupported argument modes. Keep x6, native wrapper lowering and runtime dispatch explicitly outstanding.

### Rust comparison

Two indirect Rust calls provide an inadequate optimized baseline. Compare equivalent direct, inlined and shipping Rust under matched ownership, overflow, publication and dispatch requirements. Explore retaining the top value across appends and forwarding the live count in registers while preserving every required edit. Measure integrated costs, paired uncertainty and memory before drawing performance conclusions.
