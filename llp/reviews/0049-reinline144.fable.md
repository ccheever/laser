# LLP 0049.016.005, Inline edges — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/reinline144.txt, SHA-256 ee54a90db4066b408c48128bf071ad921b2123780cec8970b003b8f30db3bb92

**Verdict: revise before trial.** Explicit roots are the right direction, but gaps remain.

**Root policies**
- Graph sources aren't enough. `ops.run=ops.inner` rewrites `ops.run`'s exported body for every client, so require evidence at each public caller in a pair, not only at sources.
- In the excerpted `Request::parse`, `!names.insert(f)` rejects a function carrying both a leaf/loop demand and a linked call, and the map holds one import per function. The panel's motivating root (packets plus a retained library call) looks inexpressible. Linked-call roots also force `--require-linked-entries`.

**Criteria and hazards**
- No criterion is numeric. Pre-register the expansion bound, size ceiling, and timing threshold with interval, per length class.
- Treat an ignored statement attribute as an error, and test outlined or split local bodies against the relocation check.

**Rust comparison**
- It is confounded. An inline edge saves a per-invocation constant, while Rust differs in loads, invariant hoisting, bounds checks and LLVM version.
- Match width, measure both `#[inline(never)]` and inlined Rust, and define parity numerically.
- Rust's inlining is unverified, so compare at equal evidence.

**Improving K**
- Decompose the gap first. I'd expect scalar lane marshalling and per-packet `bias`/`mask` rematerialization to dominate, not the call.
- Add proved vector loads/stores and loop-invariant packet bindings, checked by the existing loop-word demand.
