# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkdraft60.txt, SHA-256 638e527c4d8fdc941b700960ca505d5b957636ddf1daf440057ee979c38b32a6

## 0046.036

- **EOR is not needed for speed.** From empty the sets only grow, so `new BIC old` already equals `new EOR old` using shipped instructions. EOR's value is an equality test independent of .037's paper monotonicity argument. Justify it that way and run BIC-as-difference as the control.
- **Mutation gap.** The OR-for-XOR mutant at bit 63 with both bits set does not kill a BIC mutant, since both yield 0. Add asymmetric operands per half.
- **Compiler improvement:** register-resident vector values across block iterations, so a sticky difference is reduced once per pass. Two difference words per row cost vector-to-scalar moves that inlined Rust NEON avoids.

## 0046.037

- **Empty start is load-bearing and unchecked.** The bound, leastness and Astra's shortcut all assume it. A non-empty start can oscillate forever: rows 1→3, 2→1, 3→2 with one seeded bit alternate with period two under in-place reverse sweeps. K should zero the columns after preflight (an `out` column mode), not trust the caller.
- **Pass one fits the same block.** From empty, incoming changes iff uses is non-zero or after changed. OR all uses during preflight, and the six-field block serves every pass within v0–v7.
- **Zero conflates three outcomes:** untouched, exhausted, and (in the prototype) half-mutated mid-pass. Use distinct statuses. Exhaustion under the bound is an internal fault, and a non-fixed-point is unsound downstream.
- **Rust controls.** Equivalent Rust must get the same invariant, carried fallthrough and sticky difference, or a win measures the algorithm. Run two: safe indexing, and `get_unchecked` after validation. K's claim is matching the second with the first's guarantees.
- **Highest-value compiler improvement:** preflight evidence bound to an immutable borrowed column and `n`, discharging the ten residual checks on data-dependent indices. Safe Rust cannot elide those. Carried rows and schedules can be copied in Rust source, so this is K's only structural advantage here.
- **Missing data:** fallthrough share and pass count. If two or three passes are typical, the mandatory unchanged pass caps what the fast path can save. Measure both before building the block.
- **Oracle.** Leastness needs a different algorithm (worklist or per-bit reachability), not another sweep.

The post-research decision to drop the ten-field and split blocks is sound. The EOR block should wait on the census and the evidence mechanism.
