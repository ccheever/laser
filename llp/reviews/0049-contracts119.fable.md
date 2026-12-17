# LLP 0049.010, What should travel through a call? — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/contracts119.txt, SHA-256 7eb5e122248863922ee28567d5e32179188023e5503b78b9d283963646d913b1

Based on the packet excerpts only; nothing was run.

**000 Replay**
- **Blocker, one mask with two meanings.** In `BoundModule::replay`, the `mask` that satisfies `check_coverage` is the one kept for emission. Replay coverage needs its own type that `emit` cannot accept, keyed by (module, function, clause). Proving a clause is not authority to elide a guard.
- **Blocker, fallback shape.** Uncovered `ensures` is a hard `Err` today. Replay may discharge only those clause indices, after `strict_failures` passes, and `caller_verified`/`linked_verified` stay false.
- **Reduction.** The local rule is modular (`==7` passes, `<=8` fails), so the caller depends on the provider's contract, not its body. Bind to the existing dependency interface hash and skip the leaf re-proof, or bind the provider `ir_hash` too.
- Facts hold on normal return only.

**001 Sibling validation**
- **Blocker, immortal facts.** `Facts::kill` stales only inputs where `editable()` holds, which requires `is_param`. Once `slots` admits a `take_mut` view, its fact survives `keys[0]=…`, `touch(edit keys:)` and `kill(None)`. Redefine kill over (root, part, cut) first, and add all three as refusal tests.
- **Loan vs alias.** A `LocalId` identifies a loan only for a top-level single `let`; in a loop it names a new loan each iteration. Make that an invariant, not a starting point.
- **Reduction.** Start with an immutable prefix beside `tail_mut`. `conflicts_with` already admits it, and there are no writes through the validated view.

**002 Selection**
- **Blocker, motivating case.** The measured scan calls the helper twice, so a one-call forwarding chain refuses it. Name an operation this RFC accepts.
- **Result vs presence.** Current evidence is set membership (`declared.contains`, `actual != requested`). Publish (function, site, callee) per hop plus each object's relocation target; a graph path is not an emitted edge.
- **Definitions.** Define "unconditional" on lowered IR: do requires-guards count? Forwarders may rewrite arguments, so the chain shows implementation identity, not equivalence.

**Comparison**
- **Noise floor.** The identical body, one file vs imported, is 0.797 at 65,536. The ~0.81 wins over Rust sit inside that. Add an A/A arm and randomised alignment.
- **Linkage, not kernels.** At 64 words the boundary costs 55%, while Rust presumably inlines. State the Rust flags (LTO, target-cpu, panic) and which arm is the shipping code.
- **Elision, not selection.** Dividing medians, all-checks K is roughly 2–4× safe Rust, and portable K with 8 of 33 checks left is 0.9–1.06×. Elision bought parity; selection bought nothing (batch 1.000).
- **Labelling.** Is the tuned arm "Fused Rust NEON" or "fused safe Rust"?
- **Batch table.** It has no direct K/Rust reuse ratio, and the low-byte arm changes semantics, so it is not a same-guarantee comparison.
- **Control for 001.** Use a Rust `Validated<'a>` newtype over `split_at_mut`; expect parity.

**Where K could win**

Safe Rust cannot drop a check across a non-inlined boundary without `unsafe`. K can, with the same guarantees, if a replayed clause becomes elision authority only for archive-private symbols bound to the provider's IR hash. That grant must be separate from the proof itself.

Test a 16-bucket histogram over validated keys. K indexes unchecked under the `fits` fact, against safe Rust (bounds check or `&15`) and `get_unchecked` as the ceiling.
