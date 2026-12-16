# LLP 0038, Walking cluster boundaries — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the K walk and CSS context, Rust comparison, experimental evidence and safety limits. LLP 0038 records the outcomes.
**Input:** Laser-Boundaries.Y5cYAt/panel/sweep.txt, SHA-256 862f25564076c8778f2c9210a580bcc3b70a7e0a5d4bcec9cea37fa803546f8a

**Verdict: revise.** Keep the bounded walk's semantics and tests on the experimental path, but don't port the next ownership boundary onto this interface. Shipping Rust stays.

1. **The regression is the interface, not K.** Against prior K there are zero wins at any stage and 14 walk losses (unbroken +30.8%, spaces +29.4%, latin +28.2%). Aligned Rust inherits most of it: dividing medians, aligned is about 24% slower than prior on latin and 31% on unbroken (my inference). On latin, prior K already matched direct Rust (+28.2 versus +27.8).

2. **Neither control is optimized Rust.** Aligned shares `walk_batch` staging, and `walk-control.rs` routes each transition through `decide(…, &mut row)?` on a one-row slice. State whether that is the K export; if so, aligned is Rust glue around K. It also omits K's `i>=WALK_LIMIT` returns. Direct uses the prior tables. The missing cell is a direct loop with the new table and `edge_kind`; without it, table cost is confounded with batching.

3. **Staging is the likely cost.** Each batch zeroes 660 bytes, runs `describe` on `credit+3` tokens and copies up to 33 offsets, while one-token-per-cluster text consumes about `credit/2`. That fits ASCII losing most (+28–31%) against kana at +12.1%. Fixes that keep every guarantee:
   - **Zero-copy inputs:** store descriptors at tokenization in parallel `starts`/`facts` vectors with three zero pads, and lend K subslices from `pos.consumed`.
   - **Carried peek:** return the unconsumed `peek` instead of recomputing it next batch.
   - **Proved bounds:** add `ensures` to `walk_clusters`, which has none (counts within slice lengths, spent within credit). Then retire the Rust count assertions and the dead `i>=WALK_LIMIT` branches.
   - **Constant table:** emit the class table as a K constant. That removes `class_entry`'s four checks, per-lookup `valid_entry` and two words of a ten-word call (check whether it spills on AArch64).
   - **Lazy hints:** `binary_search` now runs for every non-ASCII pair, even under NO_WRAP or BREAK_ALL, where prior required SA×SA. Walk passes `&[]`, so this is unmeasured.

4. **"Open" at job is not parity.** K's median is slower than direct on 15 of 17 job inputs, aligned on 15 and prior on 14. Label walk against aligned flips from +2.3 to −3.9 between layouts, so layout effects rival the 2–9% K/aligned gap. The fixtures vary only language and white-space, so TAILORED and KEEP_ALL paths are untimed.

5. **Ergonomics.** `no_trap` exports still surface four failure channels (`Err`, 0, a missing `WALK_VALID`, `INVALID_EDGE`), and fields at bits 10, 12, 15, 16, 24 and 32 are hand-packed. I disagree that no language proposal follows: multi-value returns and infallible wrappers deserve a note, after measurement. Ownership is sound and the line future shrank from 1,536 to 1,456 bytes, but stack is unmeasured.

**Block the next section on:**
- the missing control cell and aligned's provenance;
- a zero-copy rerun with no clear walk or lines loss against prior K;
- proved walk postconditions;
- measured stack.

No syntax change needs to block.
