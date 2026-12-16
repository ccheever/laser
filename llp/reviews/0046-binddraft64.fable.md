# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/binddraft64.txt, SHA-256 7adf3b6cb89f6162170895dea8c0bb111eab0a2400d332961f192dbc976ba754

**Not ready to implement; nothing here is ratified.** Read from the packet only; `ProvedAssembly` construction and `reverse::validate` are not in it.

## Must change

1. **Discharge exclusivity.** The routine does all loads before any store and stores `incoming` before `after`; portable K interleaves per word, with `after` first. They agree only on disjoint columns, and `try_rows` is `@export_abi`. Prove it from loan facts inside K; check or contract it at the export.
2. **Model the wrapper's extent arithmetic.** Count `(hi-lo)/4`, cursors `base+8·hi` and the lane-to-`State` mapping decide whether accesses are legal. Assuming them makes "arbitrary trip count" empty.
3. **Gate per variant, fail closed.** `render` turns `force_all_checks` off module-wide once `proof` is `Some`, and its `validate`/`native` arm can still emit unmodeled assembly. Require a proof bound to exact words for every emitted variant.
4. **Bind proved words to shipped bytes.** Emit `.inst` from the proved array, or make the linked comparison a precondition of mask retention.
5. **Fix the theorem statement.** Use one Lean definition applied to data: results, edits, frame (untouched rows, read-only columns, lengths) and termination, with an axiom audit. Bind fuel mode in the witness. Drop the caller-supplied `hashes` parameter.

## Falsifiers

- **Aliasing:** `incoming` aliased to `after`, or `defs` overlapping `after` one row shifted, gives native ≠ portable.
- **Wrapper mutants:** count ±1, cursor from `lo`, swapped x2/x3, swapped lanes. Each must fail the proof.
- **Mixed module:** a proved loop plus one raw `unsafe asm` under `--prove-asm` must be rejected.
- **Word mutants:** `stp q1,q0`, swapped `bic` operands, `b.eq`, 32-bit `cbz`, displacement −48, post-index. Each pipeline must reject independently.
- **Vacuity:** a script with a contradictory hypothesis must be rejected.
- **Forced-check control:** over fuzzed legal and malformed ranges, any mask-removed caller check that fires kills the design.

## Rust

- **Site counts:** 98 versus 54 mixes helper bodies, so it is not evidence.
- **Trust parity:** safe Rust gets exclusivity from the compiler and trusts LLVM; unchecked Rust proves nothing. Until item 1 lands, K has weaker guarantees at the boundary.
- **Protocol:** compare at a matched boundary, flags and inlining, on the whole solver.

K can win with the same guarantees by:
- keeping one extent test at the export and proving `sweep`'s duplicate guards dominated;
- carrying state in v0–v3 across sweeps instead of round-tripping `state[0..8]`;
- adding a proved two-row unroll;
- emitting no tail, since `(hi-lo)&3==0` is a fact.
