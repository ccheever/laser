# LLP 0049.019.003, Inspect whole procedures — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wholecode155.txt, SHA-256 97f6f74f85dc2e0f697f39ce196fd9ce96b4f4535429efee9339c055bb8e17e0

**Verdict — revise before accepting inspection.** The separation from selection is sound in principle, but the inspector currently accepts incorrect physical effects.

- **Critical — register identity.** `FLAGS = 19` collides with architectural `x19`. With `clobber nzcv`, `mov x19, #1` passes `write`, silently corrupts a preserved register and manufactures defined flags for a subsequent `b.eq`. After a compare, `clz w6,w19` can also cause out-of-bounds indexing during dispatch analysis. Use distinct typed register classes and reject preserved integer operands before mapping effects.

- **High — typed operands.** `State::initial` represents both `u32` and `u64` as `Data`. A `u32` argument can consequently feed `str x0,[x1]` for a `u64` result despite unspecified upper bits. Track defined widths and W-write zero extension. Expose structured operands in JSON, including shifts, extensions, lanes and addressing modes. `Arg::Extended` currently discards its shift.

- **High — joins and dispatch.** `Val::join` silently converts incompatible roots to `Unset`, permitting incompatible dead joins despite the RFC. Distinguish conflict from undefined and specify whether dead conflicts are permitted. Dispatch also demands exact target equality during iteration. A short predecessor establishing zero and a longer predecessor supplying arbitrary data can trigger premature rejection of a valid 33-target table. Check containment during propagation and equality after convergence.

- **Physical reporting.** `ret` omits its implicit `x30` read. Excess declared clobbers pass unchecked. Report implicit ABI effects and distinguish declared from observed clobbers.

- **Inspection boundary.** Public `Plan::inspect` accepts unrelated supplied words whenever `Entry::parse` fails. Bind encoding to the plan internally. Preserve independent Lean selection and explicitly report trusted reaching-definition and range premises.

**Performance.** The NEON Rust control reproduces Gold’s algorithm and shares its monotonicity assumption. Add independently optimized binary search and fused-caller controls, paired confidence intervals and memory measurements. On failed 24-word batches, reuse the exact 12-word midpoint to commit a fitting first half and retry only the remainder. Retain bounds and prefix checks.
