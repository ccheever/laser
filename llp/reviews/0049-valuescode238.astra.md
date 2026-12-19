# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuescode238.txt, SHA-256 9b8be2b2f16af53609775ed96500d1203f4e22537f0bd2f7b8d9ac41d7cdcdd6

**One acceptance blocker if “reachable BL” means executable.** `walkMode` explores both successors unconditionally and records every visited BL in `work.used`. In mixed Lift, replace `bl difference` with `cbnz w1,inline`, followed by `bl difference`, then `inline: sub w11,w8,w9`. The active loop guarantees nonzero W1. The call can never execute, yet it receives usage credit and its result is overwritten. Require a feasible invocation witness or explicitly specify structural reachability. This affects the retained-call claim, not final-value equality.

**No further concrete correctness blocker found in the supplied model.**

- The paired declaration and CLI checks distinguish observation modes. Check whether user-controlled strict prefixes can collide with generated `values_` symbols.
- Path-local sample bounds and substitution preserve earlier captures across writes. Both cells and every carry participate in comparison.
- Consecutive selects retain captured operands. Branches and calls invalidate flag consumption.
- Mixed BL checks the declared target, successor, clobbers and named summary. Framed and frameless exits enforce their respective conventions.

The theorem establishes modeled result and storage equality. Physical execution, frontend fidelity and caller obligations remain external assumptions.

**Performance advice.** Mixed and frameless Lift also change loop layout and store order. Repair changes loop layout alongside predication. Add matched-layout controls before attributing improvements to call removal or branch elimination.

Give optimized Rust equivalent disjoint slices, wrapping arithmetic, inlined helpers and both Repair memory schedules. Compare unrestricted vectorized and scalar builds separately. No shipping comparison exists here.

For K, try selecting a zero-or-update contribution before accumulating Repair, shortening the carry dependency. Extend the proof to independent vector lanes, modular partial reductions and bounded scalar tails for Lift. Preserve access authority and mismatch behavior.

Four successful selections support feasibility. Negative tests, independent transfer and paired measurements remain necessary for broader claims.
