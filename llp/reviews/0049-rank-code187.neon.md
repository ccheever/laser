# LLP 0049.017.010.003, A ranked rule at loop headers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/code187.txt, SHA-256 78f8db546bb56b16bb1c9eafa80ee4fe2eea75bb73f060cc2438a2966e64c2e2

### Findings by Severity

- **Medium — Unconnected slot-preservation & dead disjointness hypotheses (`Trail.lean`, `Transfer.lean`, `FeedResult.lean`):** `pair` proves K-to-Arm64 equivalence (`agrees`) and `fare` agreement, but never connects `Facts.noAppend`/`lastAppend` to `pair` to state that vacated/unappended slots retain prior bits. Meanwhile, `Slot.text`, `Loans.text`, `Loans.input`, and `ConsumerSlot.{text,data,input,other}` are dead hypotheses unused by the semantics (`Fare` writes to `t.result`, not `after.read q`).
  - *Change:* Add a corollary on `pair` instantiating `lastAppend`/`noAppend` for `w`, and either enforce `ConsumerSlot` in `Fare`'s output model or drop unused fields so assumptions match what is actually checked.

- **Medium — Exact-log coupling limits schedule freedom (`FeedRelation.lean`, `Wide.lean`):** `agrees` requires the Arm64 write log `w` to match portable K's `prependWrites w` verbatim. This catches missing/reordered writes (`TransferTests.lean`), but rejects legal implementations (e.g., Rust) that elide immediate push-then-pop writes.
  - *Change:* Keep exact-log `Source` for the K-matching tier, and add a memory-equivalence/contract-level postcondition if comparing against eliding implementations.

- **Low — Coverage & carry gaps (`Trail.lean`, `ranked.sh`):** `Trail.lean` checks `pair` and `reject` (invalid `feed`), omitting an explicit invalid-`fare` check in `ranked.sh`. Carry between `feed` and `fare` (`Transfer.uses`) is non-vacuous and handles dirty upper bits (`W (s.r 1)`, `W (s.r 2)`), as do `FeedEntry.args` and `Fare.enter` (cleared via `mov w4, w4` / `mov w2, w2`). `Rank.Loop` soundly enforces strict rank descent, header-over-exit precedence, and non-empty segments.

### Limits & Value to K Authors
- **Limits:** Private post-freeze experiment; no machine-level caller, code-memory model, or formal K-to-English link.
- **For K authors:** Packaging `Rank.Loop` + `Relate.Source` with reusable `readStep`/`follow_op` tactics removes handwritten inductions across layouts without altering portable K.
