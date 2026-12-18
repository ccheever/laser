# LLP 0049.017.010, Composing verified programs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacerev174.txt, SHA-256 8e2f5b8e83d0c6b621cbbeff4c987bf537fe23c4bd554bba4e059cb65c54b39f

### Overall Assessment

The revised drafts are substantially stronger: withdrawing the persistent cache, backward tactic, text splicing, and new syntax narrows the scope to testable development experiments. However, four material blockers remain across the seven drafts. Preserve Rust in production; treat named failures and empty overlaps as valid experimental outcomes.

---

### Ranked Material Blockers & Actionable Fixes

1. **Export-boundary cliff (blocks .000 and .001).**
   `Direct.open1` already exists for the toy `u32` client (`app.lsrk`), so `.000` is low-risk there, but the proof exporter rejects Ibex3’s `decode_pcs` (`Slice[u8]` and 16-byte `Boundary`). Falling back to a hand-written functional cursor in `.001` leaves the K-to-Lean bridge unproved.
   *Fix:* Run the `.001` export probe first. If `Slice[u8]`/record export is unsupported, record that boundary as a named negative result and scope `.001` strictly to a conditional library test—do not count a disconnected cursor model as K-provider evidence.

2. **Empty source-to-linked overlap and hardcoded single-call glue (blocks .002 and .004).**
   Ordinary imported K lowers to C, not `.lsrm`, so `.004`’s occurrence-level demand has no overlap with `.000`. Meanwhile, the post-`20317613b` `Invoke.lean` still hardcodes `writer = peer0`, fixed `+4`/`+8` offsets, a single `enter`/`resume` split, and `r 0 = 0` in `Goes.invoke`.
   *Fix:* Acknowledge the empty overlap up front and run `.004` under explicit manual linkage in `.002`. Before adding a second clamp, parameterize `Supplies` over an arbitrary callee `Frame` so `Frame.bank` composes across distinct callees without duplicating `Through.lean`.

3. **Parser-to-semantics gap (blocks .003).**
   `link.rs` has its own `Op` enum lacking `orShift`. Embedding `ArmBlock` pure actions in Lean without matching `link.rs` and independent decoding proves semantics for instructions the caller reader rejects.
   *Fix:* Validate the embedding on an already-parsed instruction (`Move` or `Shift`) first, then measure the exact `link.rs` and decoder diff required to admit `orShift` before testing a second operation.

4. **`Image` dependency fan-out (blocks .005).**
   `tests.rs` compiles `Image` first among 31 Lean modules. If `Image` is imported transitively by the proof prefix, reusing unchanged modules will not reach the <1 s local or 50% replay targets.
   *Fix:* Dump the exact import DAG of `Image` before timing, and isolate Lean process startup from elaboration so grouping vs. module-reuse decisions are evidence-driven.

---

### Challenging Rust Equivalence & Making K Faster

Beating "matched Rust" (0.93–0.96×) is a weak control; tuned Rust beats K by 17–32% on Ibex3 via inlining and a width table. Shipping Rust materializes 40-byte instructions and is rightly reported separately.

Under the same verification guarantees, K can close or invert the gap with tuned Rust by:
- **Register-returning `Boundary`:** Passing the 16-byte record in Arm64 `x0`/`x1` eliminates `observe.lsrk`’s 64-byte stack frame and 16-byte result slot.
- **Proof-carrying check elision:** Use the publication and `Domain` proofs to elide `last_pc`’s checked slice load and redundant loop bounds checks in `decode_pcs`.
- **Verified fusion/inlining:** Keep modular source contracts, but verify post-inlined machine code—or a fused `last_pc` walk that avoids dead `pcs[count]` stores when scratch is not demanded—so K stops paying out-of-line call overhead that tuned Rust eliminates.
