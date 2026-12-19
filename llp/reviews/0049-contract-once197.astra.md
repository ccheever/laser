# LLP 0049.017.011, Composition by contract, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/once197.txt, SHA-256 a2cc14a1707c44877b8e99a6dab2d4fce617881fc4906081935414c51a103452

**Verdict — genuine compiled consumer reuse, within a restricted model.** The 33 shared `.olean` files, removal of their sources, fresh binding processes and unchanged artifact checks substantiate reuse. `through`, `rejected`, `step`, `unique`, `replay` and `mixed` are substantive shared proofs. Both concrete providers discharge the contract. No ratification.

### Findings

1. **High — execution and trace correspondence.** `Application.linked` conjoins `Run` with a separately existential writer agreement. `Run` does not expose its ordered edits. `bridge` constructs compatible witnesses, but the exported history loses that connection. Index execution by the actual leaf traces or prove determinism and correspondence for every admissible execution. `unique` establishes portable batch uniqueness only.

2. **High — image provenance.** `Bound.same` compares two exported digest strings and checks their length. `switch/replay.sh` produces disassembly, but the open branch shows no independent comparison against exported words. Restore the five-symbol byte and disassembly checks, independently recompute the image digest, and retain the resulting manifest. The inspector remains a trusted boundary.

3. **Medium — register substitution needs a discriminating negative.** `Trial.stale` exchanges implementations, changing branch targets too. Hold the Fir target fixed and require the x6 projection against the x7 exit that clears x6. Require failure independently for success and rejection. Also test a mismatched caller move.

4. **Medium — scope and vacuity.** `step` supplies an unconditional one-batch witness, and `quoted` plus concrete `bound` defeat the obvious empty-contract objection. Add a theorem producing an accepted history from arbitrary bounded input lists and equally long provider lists, without supplied expected batches. Require common-image membership when claiming arbitrary switching inside one executable. Host preparation, wrapper lowering and invalid-call sequences remain outside this result.

5. **Medium — abstraction leakage.** `surface()` exports `FeedEntry.regs`, including private x6/x9 invariants. Remove it from `Contract`. Replace textual proof surgery with explicit shared Lean modules and audit the generated import graph.

### Rust comparison

The C harness gives Rust two indirect leaf calls while the linked caller uses a direct branch and tail transfer. The five-visit test excludes Rust. Neither shipping Rust nor an equivalently optimized integrated Rust wrapper is established here.

Compare both against identical workloads and ABI boundaries. Investigate verified top-of-stack caching, register forwarding and vectorized fare reduction with proven bounds, preserving ordered writes, initialized-prefix ownership, rejection and receipt semantics. Give optimized Rust the same opportunities.
