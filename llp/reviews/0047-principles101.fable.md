# LLP 0047.010, Laser K from first principles — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/principles101.txt, SHA-256 23465e546ea22f7695307601938e058a99abdca3edceb950363255ab456e96c4

**Advisory, not ratification.** The packet's own listings say the Rust gap is algorithmic and evidentiary, not instruction-level. I'd fix the comparison before choosing a compiler.

## Rust comparison
- **Unmatched algorithms.** `candidate.lsrm` loads and stores every row on every pass. Rust `expert` skips fall-through rows whose successor didn't change. Timing them confounds language with algorithm. Run a 2×2: dense/sparse × K/Rust.
- **The checker chose K's schedule.** The packed compare was refused on budget, 9,472,144 of 10,000,000 steps are used, and `windowOK` scans listing order. The candidate is the fastest admissible body, not the fastest.
- **Guarantees are incomparable.** Safe Rust has memory safety by construction and no step bound. The K leaf is test-only, with modelled credit and no proof to portable K. On a malformed graph K returns −1 mid-pass; Rust panics. Define "same guarantees" before a win counts.
- **The headline flatters.** −19–22% is against an untuned rebuild. The relevant numbers are +3.6–4.4%, +8.3–9.2% and +13–15% at the cache consumer. Shipping configuration, unchecked ceiling and a second machine are unmeasured.

## How K could win
Not by schedule, where K trailed matched and tuned Rust by 4–9%. Three untested routes:
1. **Carry the writer's proof to the use.** Reusable facts cover only lanes 0–1, so the body still range-checks handler edges. Safe Rust must recheck.
2. **Admit a different algorithm.** Split rows into blocks at branch targets, compose kill/gen per block, iterate block boundaries in the same order, and materialize interior rows once at exit or exhaustion. Every pass prefix must stay exact; that is the certificate's obligation. Rust can write this too; K's edge is checking it against the portable definition.
3. **Win the boundary.** Let the consumer borrow rows in place.

## Small typed core
Right as a vocabulary for evidence (view identity, edit version, path, units). Wrong as a mandatory lowering. The handler self-edge kills it if separating pre-store from post-store reads needs a solver-specific rule.

## Proposed architecture
Portable K is the executable specification. Each implementation ships an untrusted certificate: entry facts, named loop invariants over specification state (`incoming == after | uses`), exit and failure relations. A small solver-ignorant checker validates it. A separate validator checks locations over the CFG, never listing order. Shared: source semantics, loans, ABI, oracle, fact vocabulary, emitters. The middle option survives as an untrusted certificate producer.

**Parallel:** evolution (CFG-order windows, failed site plus required fact) against the certificate checker. Timebox the adapter to paper, since only a boundary relation can admit the skip. One day covers the control-flow problem, not the skip.

## Workload and holdout
- **Frozen:** the draft's debit problem, the dirty-skip port, reordered `gather`/`combine`, and mutants: stale self-edge read, bypassed range check, forged return, skipped dirty row, same-length wrong answers, Exact3's empty needle and unresolved call.
- **Holdout:** a forward two-column algorithm, a third app and a second microarchitecture, chosen by a non-designer after rules freeze, revealed once.

## Costs and stops
Roughly five engineer-days, plus half a day each for holdout and review. Count trusted lines, rules and certificate bytes. Thresholds are my proposals.
- **Global:** any accepted mutant or wrong answer.
- **Evolution:** the verdict changes under reordering, or the holdout needs a rule naming the solver.
- **Certificate:** the skip invariant needs over 50 authored lines, or the checker exceeds 1,500 trusted lines.
- **Performance:** if the algorithm effect exceeds the language effect, stop schedule work. Claim nothing unless sparse K beats `expert` below 0.99 at the full boundary on the holdout.

## Framing risks
One solver and four authors is n=1. Fixing writer, signature and representation picks ground where K can at best tie. The principles are unranked after the first, and none says when to stop pursuing K.
