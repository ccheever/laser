# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/produce84.txt, SHA-256 70736fdbbb6d5eed3782e41a9a7e1c75a74e0a46e417b504f50bcd1d56361e5a

**Verdict: revise.** The mechanism is sound in direction, but as written it cannot pass its own performance gate. This is from the packet only; `solve`, the K solver and most result rows are truncated, so nothing here is verified.

**Challenging the comparisons**
- **Ceiling:** the scan is worth 0.3–0.5% integrated, so removing it cannot close the 4.0–4.3% gap to the validating Rust view or the ~13% to specialized code. Attribute that gap first: bridge call, entry checks, in-solver guards, inlining.
- **Unequal obligations:** Rust `valid` never tests `next > edges.len`, yet it checks `defs`/`uses` lengths. K `valid` sees neither column.
- **Original Rust:** it pays for `BTreeMap` and allocation, so the 18% win is mostly construction.
- **The real rival:** a private-field checked Rust builder. `prepare` already enforces `t < n` and overflow, so the writer ties at best on construction.

**How K beats Rust**
Rust keeps checked indexing after validation; safe Rust cannot spend the invariant. K can, if the solver's bounds proofs consume `valid`'s postcondition within one K unit. That is a fact proven in K, not the bridge argument list. "No permission to remove runtime guards" forbids K's only structural advantage. Lift it on the scan path first, where the trusted base does not grow, and on the writer path only after translation validation. Inline the bridge across languages.

**Cheaper merged construction**
- **Synthesize instead of checking:** for equality constraints such as `start == end`, the writer fills the field. It can also supply `next` from the edge count at row close, still passed through the predicate.
- **Check at value creation:** a `writer.target(i)` returning a validated offset replaces `offset()` rather than duplicating it.
- **Inline the step** into the producer, and confirm merging by counting compares, not only by timing.

**Better general solution**
Drop loop recognition. Require the validator to split into `init`, `step(state, record)` and `finish(states, lengths)`. The scan is the fold and the writer is the incremental fold, both from one lowered artifact, so equivalence holds by construction. A resumable `(state, cursor)` form also allows batched tail validation in K itself, which keeps one semantics and the fuel and `no_alloc` facets.

**Risks and controls**
1. **Two semantics** (K/C versus lowered Rust: `+%` wrapping, u32 length truncation). Use a single step source and an exhaustive small-domain differential against the C scan.
2. **Forked validator** from the deleted test. Keep one source for reader and writer, with bounded exhaustive equivalence against the original.
3. **`n` used before rows exist.** Finish must check exact count and u32 fit; start must check emptiness; a leaked or panicked writer yields no view.
4. **Unreachable gate.** Set a kill threshold before measuring.

**Keep:** exclusive loans, check-before-commit, split growth, O(1) finish, the second predicate, Rust in production.
**Revise:** loop recognition, the blanket guard rule, baseline parity, and gap attribution before building.
