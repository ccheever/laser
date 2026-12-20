# LLP 0049.017.014, Machine control across Laser languages — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/directions263.txt, SHA-256 247d4a0e486db548796a9099bb33e34bdfa6ba6229ed2e1bae814e546840a653

**Verdict:** the O evidence does not favor moving now, and the update's own next step has blockers.

**Blockers**
1. **Misattribution.** "Tested against linked programs" is really a linked-region result. K's proof covers only the `n % 8` tail and O2's covers the whole routine, so they agree only for 0–7 keys. Nothing composes bulk with tail, the caller never establishes `Rights`, and no mutant was built.
2. **Missing falsifier.** Run the same proof plan on rustc's image of the shipping routine. If it passes at similar author cost, the asset is a producer-neutral checker and K's distinct benefit is unproven.
3. **Proposer overfitting.** It is fitted to the two loops it was developed on and overlaps O's library-synthesis lane. The 530 lines are not split between controls and bookkeeping, and "substantially" has no threshold.
4. **Semantics.** Word-granular memory cannot carry JSON or UTF-8 byte scans. The frame covers X8–X11 only, though Fable's report implicates vector registers and stack arguments. `Agrees` has no exit live-out relation for flags.

**O evidence**
- **Astra:** the 0.58× win disappears against tuned Rust (1.01–1.02×), so it is the algorithm, not the language.
- **O3:** lost 9/9 to matched Rust, with a profiled input in evaluation.
- **O4:** the gap15 win did not reach gap16.
- **O5:** failed the independent-author criterion itself.
- **Contamination:** these publications expose the frozen challenge families, so fresh hidden ones are needed.

**Highest-value transfer**
Ship the decoder, `Pause`/`Cycle`, `Rights`/`Frame` and linked-use tests as a library over linked words, targeting O2 and Rust first. Port Astra's fold into shipping Rust now.

**Beating Rust**
- **Design:** cross algorithm with language, against shipping, tuned-safe and tuned-unsafe Rust, labelling the guarantee gap.
- **Where K can win:** only where proofs buy what safe Rust cannot:
  - caller-proved bounds and disjointness across calls;
  - custom helper conventions;
  - consumer-permitted write reordering;
  - fused validate and count.
- **Not supported:** guard removal alone (O3).
- **Precondition:** prove entry conditions first, or the guarantees are unequal.

**Tests**
- Composed theorem at n = 8, 9 and 2³²+1.
- Built mutants that return.
- Unaligned and partial-word overlap.
- A join that reads a discarded flag.
- Cost of editing one predecessor.
- A held-out loop chosen after the freeze.

**Authorship:** reviewers are competing authors, me included, so discount accordingly.
