# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editcode167.txt, SHA-256 b8ccaa50db876d9ec239d178d5cde9b4f25479f45920270f01d8696e1b406e11

### Blocking Errors

1. **Missing callee-saved frame proof in `Wide.Matches`**: Unlike `ArmEdit.Agrees`, `Wide.Matches` omits `Frame.kept`. Consequently, `Visit.lean` (`twoVisits`, `overflowRetry`, `fullBytes`, `badShape`) never proves that `fit` preserves ABI callee-saved registers.
2. **Missing mixed-store/load boundary test**: The design requires a local mixed-store example on one editable object where a subsequent load spans a changed boundary. No such test exists in the Lean proofs.

### Model, Decoding, and Proof Review

- **Decoding/Execution**: `adds32`, `orShift`, and `output64` match Arm64 encodings and unsigned Z/C semantics for admitted registers (`< 18`). `Wide.End` properly forbids post-output memory accesses via `s.result = some x`, and `SlotFor 8` enforces 8-byte alignment and non-overlap.
- **Vacuity & Portability**: `Live.lean` soundly prevents vacuous preservation by enforcing total decoding, monotonic `Phase` ranks across all modeled edges, and forbidding `indirect` at positive ranks. `twoVisits` grounds non-vacuity with a full 48-word trace, and `ClearMachine.lean` portably reuses `Live.through` for `fillReg`.
- **Minor Gap**: `Wide.Matches` checks `run` at one fixed `budget` rather than `∀ extra` and `Returns` as in `Agrees`.

### Rust Comparison & Faster Implementation

Benchmarking against an unchanged Rust baseline on fixed inputs risks conflating ABI/cache overhead with loop throughput. In `fit-inline.lsrm`, `Lbig` stalls by serializing local NEON prefix work (`trn1`/`tbl`/`add`) behind the high-latency `fmov` and scalar `prefix`/`cmp` chain, and `Lretry` discards the valid 12-word `half` prefix.

**Faster without losing evidence**: Hoist the local NEON prefix steps above `b.hi Lretry` (or replace `tbl` with `ext`-based zero-shifts) to hide `fmov` latency, and branch on `half` in `Lretry` to commit the first 12 words before scalar replay. Because all stores remain guarded, the `Live`/`Wide` proof structure stays intact.
