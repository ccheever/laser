# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/maxdraft62.txt, SHA-256 47e05eca5adf68846b41dd939dc2bd219b59c9d3f3c6ec430461af00656923b8

## LLP 0046.040 — Revise

The program has the right objective and a credible first experiment. **The fatal gap is that every hard request could fail correctly while K remains unable to express the best native implementation.** Add an affirmative expressiveness test using independently authored native schedules chosen before designing the corresponding K interfaces. Track unsupported decisions individually. Successful rejection establishes enforcement, not control.

### Indexed decisions

| RFC | Decision | Most important revision |
|---|---|---|
| .000 | Revise | Define a mandatory safety floor for every selectable implementation. Make optional evidence requirements additive. Specify exactly which unchecked obligations introduce trust and propagate that trust through callers, dispatch and specialization. |
| .001 | Revise | Model physical access granularity separately from logical fields. Two disjoint packed bit ranges can share a read-modify-write unit. Check preservation, initialization, exclusive access and concurrent interference against actual accessed bytes. |
| .002 | Advance first | Express relational evidence across distinct loans. A validated graph offset authorizes access to a particular compatible incoming extent, while incoming contents remain mutable. Prove which mutations preserve that relation. Test self-edges and handler registers above 255, preserving current semantics. |
| .003 | Advance first | Require vector grouping to preserve access validity, trap order and observable writes. Measure both sides of the selected block. The listing shows repacking at `334–340` and extraction at `364–378`. Eliminating either alone leaves substantial overhead. |
| .004 | Revise | Specify a reusable run contract with arbitrary entry carry, outgoing carry, accumulated difference and cursor state. The supplied `run` starts at zero and ignores old `after`. It cannot establish equivalence for interior runs of `solve`. |
| .005 | Revise | Provide an incremental route for authors to add independently checked instruction semantics and decoding rules. Prioritizing measured winners alone makes coverage circular when missing operations prevent testing a candidate. Measure marginal checker and build costs per extension. |
| .006 | Revise | Model preservation at register-bit granularity and verify actual call-site bindings. Test a carried vector across an ABI preserving only its low half, including the cost of restoring the remainder and any private convention adapter. |
| .007 | Revise | Require a completeness argument for the claimed caller and entry set. Connect decoded paths to live value provenance and effects. A reachable matching loop can execute on irrelevant inputs while another path supplies the result. Reject that mutation. |
| .008 | Revise | Define a jointly checked publication certificate connecting portable semantics, loan derivations, decoded execution, ABI and relocated bytes. Specify which cached lemmas survive relinking and which obligations require replay. Set numerical compile, memory and disk budgets before implementation. |
| .009 | Revise | Add the explicitly missing Rust combination of compact indices, native sets, broad carry and preparation-time first-use accumulation. Freeze independently tuned and matched controls separately. Define the paired confidence interval, experimental unit and primary section and integrated endpoints. |

### Dependencies and scope

Build .000, minimal .001–.002 and the .008 claim structure first. Run .003 alongside a narrow .005→.004→.006→.007 implementation. Apply .009 throughout. Final resource and semantic acceptance depends on linked evidence, so pre-link proofs remain conditional.

Keep the system assembler responsible for encoding and the linker responsible for placement. Authors supply physical registers, blocks, schedules, frame instructions and directives. K checks these and the resulting artifact. For a hard interior constraint that the existing compiler cannot preserve, allow authoring the enclosing function. Avoid introducing general instruction selection, register allocation or scheduling. Explicitly delimit supported target semantics and placement capabilities.

### Decisive tests

- Reproduce an independently optimized complete traversal, including joins, handlers, stopping reduction, public entry and a cross-module call. Require the requested linked execution, portable equivalence, ownership, fuel and failure behavior. Perturb each obligation independently.
- Compare ordinary builds against the unchanged compiler with target tooling absent. Measure cold, warm, unrelated-edit, relink and eviction costs, including temporary disk peaks and retained growth.
- Try beating Rust by constructing validated maximal runs during preparation, carrying vector pairs through joins, scanning handlers once and reducing differences once per pass. Give Rust the same opportunities. Charge metadata, preparation, validation and reset. Let both call the identical native implementation to isolate boundary costs.

The reported shipping and rebuild gains establish neither optimized parity nor the cause of the gap. Require paired evidence against both shipping and best equivalent optimized Rust on every primary workload, including integrated emission and memory costs. Keep Rust where unresolved. A slower exact implementation can still demonstrate successful control.
