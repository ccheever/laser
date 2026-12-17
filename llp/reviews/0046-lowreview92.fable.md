# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowreview92.txt, SHA-256 6ca64244b037b3e5c52294512669b5c0345663637eb0c836b76382f8950cae18

Packet only, nothing run, no ratification.

**Research 0046.046**: Sound basis, but no Rust control is defined for the authoring RFCs. Named locals and typed indices already give Rust both properties, so .000/.001 are parity features.

**0046.046.000: implement after one fix**
- **Objection:** its own example, `before_store invalid`, must fail on the packed solver, because `handler → invalid` follows `commit` stores from earlier rows. A per-point claim cannot separate that edge from the pre-store exits, and splitting the exit changes words.
- **Change:** scope claims to edges (`before_store scan -> invalid`), or pin the packed rejection as the expected result.
- **Falsifiers:** any changed word; a mutation reading old x13 at `handler` passes; replay already localizes all four mutations.

**0046.046.001: hold; currently sugar**
- **Objection:** `rows.rs` already rejects any row-root read that is not `add d, root, b, lsl log2(bytes)`, so the one-word-shift test passes today. `in graph` is unchecked: `rowaddr x10, incoming, x11 in graph`, with an edges index, would be accepted.
- **Change:** check the unit against a declaration on the index register, or cover the anchor and `edges` adds that `rows.rs` skips.
- **Falsifier:** no mutation exists that `rowaddr` rejects and `add` plus `rows` accepts.

**0046.044.010: implement the revision's first experiment only**
- **Plan comparison:** compare a typed projection of `Plan`. Whole equality would fail on the private `consumer`/`arguments`, and `combine()`'s `.in` byte comparison is the textual check the RFC forbids.
- **Reachability:** `emit_writer_trial` stops on `callee.name != region`. Use `FnId` and the set of selected regions.
- **Operands:** `same_signature` is the only operand gate. Add the swapped same-typed-operand refusal.
- **Freshness:** test wide-then-packed on unzeroed side columns; packed's `scan` must refuse.
- **Falsifiers:** linked digests differ from the splice build; any adversarial pairing is accepted; the unrelated example needs a new proof rule.

**Rust comparisons**
- **Shipping:** match the product's build profile; rebuilt Rust is not the product. K crosses a non-inlined boundary per function, so report Mini by function size.
- **Optimized:** use two controls, safe Rust with validated index types and `get_unchecked` as a weaker-guarantee ceiling.
- **Freshness cost:** `vec![0; n]` is fresh by construction, while K's `scan` pays O(n) to establish it. Charge that, or carry freshness as a consumed writer fact.

**Where K could win with equal guarantees**
- **Guards:** discharge the five per-edge `handler` branches from the validator's edge facts, tied to the actual `ldp`. Safe Rust keeps the checks or hides `unsafe`.
- **Accumulator:** `merge` round-trips the accumulator through `v0.d[1]` on every edge, a loop-carried chain LLVM would keep in a register. The listing stops at x15; test x16/x17 in leaf regions before treating register pressure as free.
