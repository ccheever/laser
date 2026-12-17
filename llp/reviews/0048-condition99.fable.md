# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/condition99.txt, SHA-256 2613700b0c46842dbdfaf2094983ab826588f3504da5b3a42f6c2ce69a9de887

**Not ratified.**

**Issues**
1. "Preserves the condition" is undefined. Lean's `flags` is a three-pattern denylist; spans need the opposite default: any word without a positively decoded effect clobbers NZCV.
2. `debitAt` masks bit 29, so a flag-preserving `SUB` of the same counter inside the gap leaves Z stale.
3. The side-entry guard covers only the branch word; extend it to every pc after the debit.
4. Gap memory must be charged to the spent debit, never the regained credit; recheck `Ready`.

**Mechanism**

Use one bounded backward scan from the branch. Skip words that are non-control, positively flag-preserving, not writing `c.dest`, and not non-fallthrough targets. Stop at the first other word; grant only if it is the `SUBS` debit of a clock live at both ends. Adjacency becomes the zero-length case; the proposer mirrors it.

**Rust**

Safe `chunks_exact` Rust likely autovectorizes to unrolled, inlined LD3/ST4: expect a tie, and a loss at 16 pixels across the ABI. Splitting `SUBS` from `B.NE` can forfeit fusion; time the adjacent schedule too. K's opening: replace the scalar tail with one overlapping 16-pixel transfer, proved by exact intervals.
