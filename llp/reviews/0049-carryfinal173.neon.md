# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryfinal173.txt, SHA-256 f21c47c15874eed5c019fa688d4abf96fa0588a417d4c3ab4ca05f82e924da91

**Blocking errors:** None found.

**Review by area:**
- **Linked counterexample (`Mismatch.lean`, `registers.rs`):** Sound. `wrongResult` constructs an actual `Run` on the linked words of `old fit` + `place-carry` + `hit` at query `0`, proving `t.mem 10008 = some 48` against `(view .exact 0).spec = 0`, while `refused` independently refutes `Supplies .packed caller.ops 16` with `.positionW3`. Both placements and axiom reports are checked.
- **Clobbers & spill union (`fit-carry.lsrm`, `place-carry.lsrm`, `registers.rs`):** Consistent. `fit-carry` drops `x16` and leaves `x17` untouched; `spill()` removes `x16` from `place.lsrm`’s clobber union accordingly. `carry_refuses_an_error_path_clobber` covers both an undeclared `x17` write on `Lbadfit` (rejected at inspection) and a declared one (rejected at `case cap` / `.capacityW1`).
- **Setup & arithmetic (`Invoke.lean`, `Carry.lean`, `Space.lean`):** `Supplies` bounds `s.r 2 < 2^64` and `s.r 6 + 16 ≤ 2^64` with `s.r 6 % 8 = 0`, matching `X (s.r 6 + 4)` and `X (s.r 6 + 8)` without wraparound. `Frame.bank` and `kept.bank_eq` cleanly tie the leaf’s checked frame to the resumed state.
- **`used = 128` timing reference (`paired.c`, `paired.rs`):** Arithmetic and indexing are sound. `reset` initializes `out[1..=128]` to `2*i`; `prepare` computes `width` from `2*used` over `input[0..n-used]` without `u32` or `u64` (`expected * repeats`) overflow, and verifies all six arms against the sequential oracle. Repeated calls in `measure` leave the committed prefix `out[1..=128]` intact.
- **Proof coverage:** Universal transport in `Supplies` covers arbitrary aligned pointers and upper halves, while `checked` remains scoped to the four fixed producer cases across all `u32` queries; `used = 128` is differential/timing coverage only.

Timings and linked trials remain pending; Rust stays in production, with no causal inference drawn from the earlier fused-Rust / two-call-Gale build or unchanged `20317613b` compiler.
