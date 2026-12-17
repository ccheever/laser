# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowideas92.txt, SHA-256 59609b3c73cd3804e0539ff8a68b1e69abea2e200ce970262f6dfabe4ac8c7a0

## Corrections

- `packed.py` is a Python driver emitting Rust, not a "Rust driver".
- A row is more than a length equation: `rows.rs` also fixes base/count stability and one add shape. But it checks only the shift, never the index's provenance, so (in this excerpt) an in-bounds wrong unit passes.
- Binding already forces divisibility, so `tbnz w1,#0` and `tbnz w7,#0/#1` are dead. Gather's `invalid` returns 0, matching nothing in K.
- Solve's `invalid` is reachable after `commit` stores; K returns ALL only before edits.
- K trails matched Rust by 3.0–3.7% and specialized Rust by 11.5–13.1%; the 22% win is representation. Is the specialized Rust safe? If not, the guarantees differ.

## Ranked proposals

1. **Credit spans and second-hop links.** `valid` already proves each `graph[i+2]..graph[i+3]` is an even, monotone range within `edges`, and each `h` an aligned row. Extend the table proposer so the handler drops five branches per edge and the `w15` binding.
   - **Rust:** safe Rust must recheck these or hide them in unaudited `unsafe`; this is K's route past it.
   - **Hypothesis:** freed x15 unparks a lane, breaking the loop-carried `umov→orr→ins` chain.
   - **Falsify:** deleting any validator clause must reject the listing, and digests must hold. If the matched-Rust gap doesn't shrink, the check/pressure hypothesis is dead.

2. **Typed exits.**
   ```
   returns x10
   refuses invalid   // no store may reach it
   traps corrupt     // contradicts validator
   ```
   The writer reports refusal apart from the value, like `Option<u64>`; a size mismatch refuses on both paths.
   - **Test:** a gather fixture XORing to all-ones; `flow.rs` rejects store-then-refuse; `corrupt` edges record zero visits.

3. **Share evidence, not a writer.** One writer couples the validator's result to per-call state (edits, field plan, size checks). Split them: an immutably borrowed witness for the validator's arguments, with each method keeping its own parameters and field plan. "Identical field policy" then looks unnecessary; if it is load-bearing, the RFC should say why.
   - **Rust:** charge validation once to K and to a Rust newtype alike.
   - **Test:** gather-shaped and solve-shaped methods share one witness; mutation between calls is rejected.

4. **Row-unit indices.** No syntax: `lsr wD, wS, #bits` of an anchor-unit register yields a row-unit flow fact; then accept `ldr x, [root, xD, lsl #3]`. Today each column access costs add plus load, because `lsl #1` is unencodable in a load.
   - **Test:** a guarded edge position indexing `incoming` fails with a unit diagnostic; instructions per row drop.

## Reject

- Built-in liveness types.
- More registers before (1) is measured.
- Per-read dispatch.
- Text-compared validators.
- Stride inferred from prefix reads.

## Protocol

Two placements cannot separate 3% effects from layout. Report each, require sign agreement, and pre-register thresholds; "memory or speed" lets either rescue the feature.
