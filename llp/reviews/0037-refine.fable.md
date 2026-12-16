# LLP 0037 writing K, revised trials — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0037.
**Input:** Laser-Ranges.CevLgD/panel/refine.txt, SHA-256 e7415a8a513b08e07e3d174932c69c756de9ae693a3c73e027b4d0d2f531bb75

## Verdicts
- **Direct index for full fills: accept.** `krange`→`direct` is flat (reuse 8: −0.06% [−2.17, 1.63]), Lean approves 1/1, and the cursor disappears.
- **`write_next` (0037.000): defer.** There is one filtered producer and no observed omissions. Run the mutation study on the six existing `boundaries` stores first; it needs no new syntax.
- **0037.001 and 0037.002: proceed.** Both are presentation only.

## Safety blockers
1. `validate` accepts any u32/u64 index on an output store. Show that skipped, repeated, descending and ≥2³² indices under `--prefix-output` refuse rather than publish a hole.
2. `failed_claims` indexes `trans_no_trap[cid.0 as usize]` positionally, while masks resolve by identity. 0037.001's identity rule must cover it.
3. `SourceMap::origin` returns the nearest preceding entry. Map only `expansion == "statement"`; anything else is a guess.

## Diagnostics and ergonomics
- **Proof:** `0..<dst.len+n` fails and the bound form passes with identical semantics, since the end is snapshotted once. Report "not proved", with the function and declaration line.
- **Output:** `loan` verifies `ok:true`, then the build refuses it. Call that a profile restriction, and give output-slot reads their own arm instead of the catch-all.

## Rust comparisons
- **`k/checked`:** −5.27% [−6.41, −2.42] in one link order, +9.24% [7.34, 13.22] in the other. K moves 1376→1597 ns while validating Rust holds 1448→1442. That is layout sensitivity in K's object, so no win or loss is established.
- **`k/scalar`:** −24.54% and −14.20% are solid, but only show trusted versioning beating K's own checks.
- **Roots:** +81–85% at zero bodies, parity from 4096. The fixed ~1 ns is the call boundary: inlined `extend` against an opaque call plus two host checks. Add non-inlined Rust and `--thin-lto` K arms.

## How K wins
K does not win by matching safe Rust. State cursor ≤ byte index as a loop invariant in the ASCII path, so Lean discharges the six store checks instead of a trusted recognizer. The profile currently rejects any loop carrying invariants, which blocks this. Then compare against `unsafe` `set_len` Rust: parity there, with a machine-checked write-only prefix and `no_alloc`, is the win.
