# LLP 0047.010.000, Window permissions — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/permission102.txt, SHA-256 e5480df501b2d2abb60ccbb1c06ca89587790970e20906f3e914c34cc748ea42

**Position:** fix the frozen packet before either prototype runs. Read-only; nothing executed; indices hand-counted; the predicted roles match the listing.

## Decisive packet issues (`oracle.py`)

1. **Saturation is untested.** No base has a debit→debit path, and no single retarget produces debit, debit, init, init. A counting checker agrees with the oracle on every row. Add a base with a debit self-loop.
2. **No unsupported rows.** Targets stay in range, words known, roles unique. A checker that accepts unknown words scores zero false acceptances.
3. **No stale-witness rows.** Add one format-neutrally: the base witness replayed against each rejecting mutation must fail.
4. **Answers travel with inputs.** `cases.txt` carries verdicts, and ids like `solver_99_58` name the mutated edge. Split the files, use opaque ids, and record count and hash.
5. **Fairness.** The oracle takes control class from `.lsrm` mnemonics and checks only offset fields; 102 non-role words are unchecked. Any source/word disagreement is charged to the word-decoding challenger. Classify all 141 words independently first.
6. **Redundancy.** The 240 diamond layouts are two graphs. Report distinct cases and vacuous accepts (init unreachable) separately.

## Diagnostic

- **Source of the fact:** `windowOK` already holds it: `to ≤ paid || c.start < to || pc+1 == to`. With paid 47, start 58, edges 125→56, 128→56, 130→58 and 135→58 violate it.
- **What to emit:** the shipping check's first false conjunct (pc, to, clock), not a second analysis's opinion. `checkWord` has other edge clauses that can refuse the same image.
- **Wording:** say "placement rule; values and lifetimes unverified", never "schedule valid".

## Rust comparisons

- Skip used 99.6% of the step budget and moved time −1.2% to +2.0%. The 31–36% gap to capped tuned Rust is therefore unattributed, and it excludes the full call.
- The 19–22% win is over the original rebuild; neither figure supports replacement.
- Confirm tuned Rust keeps the zero scan (19–37), per-edge handler checks and exact partial state at `exhausted`.

## How K could win with the same guarantees

- **Hoist handler checks.** Prove handler-edge bounds once and carry the fact; words 63–72 rerun every pass. Normal successors (126–127, 131–132) already load unchecked on an invariant from outside this listing, so state that trust.
- **Lane dispatch.** Make words 80–93 branch-free.
- **Storage facts.** Replace the zero scan with a fresh-storage ownership fact, and suppress unchanged stores.

**Retain:** independent oracle, all-paths semantics, exact role words, stop on false acceptance, Lean checks, production Rust.
