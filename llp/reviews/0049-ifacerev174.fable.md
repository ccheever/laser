# LLP 0049.017.010, Composing verified programs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacerev174.txt, SHA-256 8e2f5b8e83d0c6b621cbbeff4c987bf537fe23c4bd554bba4e059cb65c54b39f

**Verdict:** runnable as a development experiment once the order is narrowed. Nothing here supports adoption, and Rust stays. I reviewed only the excerpts supplied.

## Blockers, ranked

1. **Control unfinished.** The carry/spill combined replay and timings are pending, yet 002–004 use them as the control. Freeze that first.
2. **Fuel law may be uninhabited (000/001).** `supplies` demands `.done` at every fuel, including 0. A looping `decode_pcs` cannot satisfy that unless fuel is ignored, which would make consumer reuse vacuous. Use `need s d k ≤ fuel →`, exhibit one real provider inhabitant, and specify fuel across two sites.
3. **Export refusal gates 001 and 000's stop rule.** Probe the byte view and record return before building the region library; if refused, 001 is library-only.
   - The stale-count negative is proof-only: the stale load returns the right bits, so no native test can fail.
   - `pcs[0]` is always 0, so the retry needs `written ≥ 2` with a differing PC, over distinct fills, to observe the partial write.
4. **002 is single-call beyond `pair`.**
   - `Supplies`, `enter`, `resume` and `returnPc` key on the first branch, and `Supplies` names `writer`'s frame. Index them by occurrence and leaf.
   - Confirm that `Caller.checked` and the reader accept two `bl`; the excerpts do not show it.
   - `Spill` is w-only, so a 64-bit second output pointer cannot be stack-saved. State whether it is carried or rederived by `add`.
   - `wrongResult` proves `Run` holds with the wrong answer, so the success criterion must be the value theorem.
5. **003/004 boundaries are predetermined under the frozen compiler.**
   - The reader rejects `orr`, so 003 is Lean-only and cannot enter 002's native image. Say so in the stop rule.
   - The caller's `lsr` is a 64-bit immediate shift and the leaf's `.shr` is a 32-bit variable shift. These are different operations, and "shift 32" is ill-defined until a width is fixed.
   - The linked vocabulary has no conditional branch, so 004's skipped-call test exists only on the source side.
   - Define an occurrence as the return PC (`Goes.invoke` already pins `pc+4`) against the source site index, and name that bridge as the open claim.
6. **005's target does not discriminate.** Isolated checks already take 0.37–0.52 s wall against a one-second goal. `Image` heads the 31-module chain, so if the suffix imports it, module reuse saves nothing. Measure the image-dependent fraction and `decide +kernel` time first, and set thresholds on those.

## Rust equivalence

- **Matched Rust:** the observer ratio is 0.927–0.960, but the Dashboard-half interval reaches 1.003, so only three of four batches are clear.
- **Tuned Rust:** 1.17–1.22 confounds the width table with inlining. Split it 2×2.
- **"Matched" is unverified** until disassembly shows the same call boundary and LTO setting, record-return convention, bounds checks and failure writes.
- **Decode alone** is 1.26–1.32× tuned. That is the primary comparison and it is unresolved, so Rust is preserved.

## Faster K, same guarantees

These are hypotheses; tuned Rust gets the same options.

- **Byte width table:** derive it at compile time, with a checked 256-case equality against `TABLE & 15`.
- **Capacity pre-check:** `pcs.len ≥ code.len` makes FULL unreachable, so select a loop without the per-iteration test.
- **Truncation check:** omit it while `code.len - pc ≥ 15`, and keep a guarded tail.
- **Drop `i`:** `n ≥ 1` gives the measure `code.len - pc`; derive fuel from it.
- **Record return:** return the 16-byte `Boundary` in x0/x1 if the ABI permits, removing the result slot.
- **Checked load:** elide the observer's bound using `count ≤ pcs.len`. This needs the provider proof from blocker 3.
- **Linked callers:** carry values in leaf-preserved registers instead of spilling. The parity pair already runs with 16 stack bytes against 32.
