# LLP 0043.043.000, Returning one borrowed window — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewdesign190.txt, SHA-256 b9dd5facdc27079f74b2a444851016cb2e2b16cd353e9c0361c86793a1840b12

**Disposition — approve a bounded prototype, defer adoption.** Explicit `from` and a real call address the principal objections to the withdrawn experiment. Single-assignment makes definite derivation plausible without Neon's general provenance lattice. Three issues remain decisive.

1. **Single assignment needs an IR invariant.** LSR1013 checks mutable bindings. Establish that every accepted slice destination, including compiler temporaries, has one dominating definition. Check nested returns, loop bodies, shadowing and all successful exits. Reject unsupported producers and forwarding forms. Resolve projection summaries by callee identity and formal index after argument normalization. An invalid Beam definition must invalidate its callers even when verification is disabled.

2. **A call edge alone is insufficient.** `Groups::schedule` discovers eligible producers over the whole body but walks backward only from the first named binding. Shared copies acquire no independent lock. Demonstrate that temporary-to-name transfer, backward propagation and `release_chain` agree across that boundary. Audit `with` separately because its initializer already selects a root and binds the destination directly. Avoid duplicate locks and accidental lexical shortening.

3. **Length is a separate proof obligation.** Demonstrate that the scalar certificate checks the actual returned length on every path and binds the correct caller destination. Reject a two-byte contract returning one byte on a nested branch. Mutate a cached callee’s root or length while preserving its signature and rebuild warm. No stale loan summary or proof may survive. Forced and non-verifying execution must retain necessary checks.

**Discriminating tests**

- Project the second of two equal-length, distinct buffers using reordered named arguments. Repeat with identical actuals and sibling temporaries sharing an owner.
- Chain `a.tail(4) → window → shared copy → tail`, then edit through an alias before and after the descendant’s last use. Repeat inside a loop, across nested blocks and under explicit `with`.
- Exercise discarded results, temporary fixed-array views, later-argument mutation and failed preconditions. Check native checked/forced, Pilot and Wasm against the same expected outcomes.

**Performance and scope**

Require two genuine Ibex3 callers. Compare ordinary K with a reused named window, equivalent optimized safe Rust and the shipping Rust oracle. Match malformed-input behavior, work and outputs. Measure paired integrated timings, uncertainty, memory, residual checks and generated calls. Try post-check inlining, scalar replacement of slice descriptors and sharing one proven range check across both loads.

Keep Rust. Withdraw the surface experiment if reuse is artificial or any safety gate fails. Retain independently justified Beam fixes.
