# LLP 0049.014.002, Schedule proofs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedules135.txt, SHA-256 020e372b73f59e90d2dbf3a15f7aa1779739322c2fa9a2ff0422ae23f5d4ed9f

**Not ratified.** One n-step lemma over the existing `step`, with theorem types unchanged, is sound. The reuse claim built on it is too strong.

**Feasibility**
- "By reduction" covers only register ops, which are already `rfl`. Every memory step in `group`/`batch` needs a bounds hypothesis and a read-over-write fact (`fresh`, `shared`, `previous`); those are stuck `if`s. The rule must emit them as obligations.
- An unchanged application proof is plausible only for renaming and reordering. `At`, `groupRel` and `carry` fix stride 4, a countdown and a 32-bit carry in one register. Schedules that explain the gap (lookups, narrow local prefixes, wider unroll) need another relation and operations outside the 15-constructor `Op`.
- A withheld author confined to that set is weakly independent. Outside it the result is "unsupported", which should count as failed reuse.

**Risks**
- `Answer` is status plus heap. A schedule with more live registers can use v8–v15 or x19+ unopposed. Confirm the decoder rejects them, or add a clobber set.
- Effort can hide in hints. Count hint, relation and lemma lines, plus library edits prompted by the withheld schedule.
- Pre-classify mutations as equivalent or not, and set a replay budget (baseline 9.2 s).

**Simpler approach**
Drop hint ingestion and graph analysis. Add three things:
1. `exec` (iterated `step`) with one theorem linking it to `run`.
2. One frame lemma from `valid`: reads outside written edit indices see the initial heap.
3. An application proof parametric in stride and refinement relation.

Each schedule then supplies its relation and one arithmetic lemma. `simulate` stays. The `s1…s19` and `tick` chains go, with nothing new trusted.

**Frozen Rust comparison**
Unchanged: 1.56–1.59× tuned Rust at HD, lowest bound 1.472. The `tree.lsrm` shown carries one update per group, unlike the frozen bodies' four dependent adds. It is `test_only`, unselectable and untimed under the frozen protocol. Rust stays.

**Faster K, same guarantees**
- Prove `construct`. The HD gap is in construction and that caller question still fails; per-row checks should vanish by theorem.
- Extend `Op` so tuned schedules become expressible. This enlarges the trusted model, so validate each instruction differentially.
- Time the proved schedule through an ordinary build under the frozen protocol.
- Small sizes are fixed cost (saves, normalisation, query calls); schedule proofs do not touch them.
