# LLP 0038, Script bracket stack — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ScriptStack.rmoz4g/panel/scriptstack.txt, SHA-256 4484ac9d168bb33ba6ab97e2a27273bf96b2751c02ea43abd74f93fb6ea5077e

**Recommendation: revise.** Keep the port experimental and Rust shipping. The conclusion holds, but the controls and several claims need repair before final measurement.

**Behavior** (read, not proven). I found no divergence from ship. Earlier-list order survives intersections. Closers inherit only from settled runs, via history across windows and ends inside. Partial pops cost one resumable unit each, and disposal charges match `Parts::discard`. K retains nothing between calls, so cancellation is ordinary Rust drop. Gaps:
- **Retired entry point:** `choose_scripts` is test-only but still exported. The transition, guard and pool tests exercise it, not `script_window` with `SCR_OPTIONS`.
- **Wide history:** it needs over 4 Gi cells, and its only test forges a job, which the contract excludes.
- **Malformed input:** `SCR_BAD` becomes a host panic, so `no_trap` stops at the ABI. Corrupt-frame coverage is five edits of one frame.
- **Accounting:** `assert!(!work.due_chunk(paid - 1))` buries a side effect in an assert.
- **Unicode limits:** `SCR_LIMIT` and key width are enforced by a test, not the generator.
- **Deep stacks:** no timed or integrated-trace input nests past two brackets, so page growth, `SCR_PREVIOUS` and `SCR_HISTORY` have no timing. Malformed probes target font replies.
- **Cancellation:** the test checks only eventual output.
- **Missing from the bundle:** `ITEM_MAX` and the bench and meter sources.

**Performance.** No arm is idiomatic optimized Rust.
- **Aligned:** it is K transliterated, yet K trails it on 10 of 12 section inputs (prose +33%).
- **Direct:** it beats K on ASCII (overflow +71%). K's wins over direct track the trie against the old Unicode queries, so they come from the table, not the language.
- **Unexplained gap:** on pure ASCII, ship and fused take about 4× K's time, while direct, sharing ship's per-letter path, is 1.7× faster than K. That is a 7× spread between near-identical paths.
- **Missing control:** Rust with the trie, an ASCII fast path, dense heads and batch charging.
- **Arm naming:** the method's "fused" is `compact.rs`. "Direct" borrows `fused.rs`, whose header describes a discarded scan.
- **Attribution:** "17% longer than ship" belongs to the earlier pipeline (against prior: −3.9 [−9.6, +0.2]).
- **Noise:** A/A medians reach +10.8%, so prepare and full are noise. `survey.py` hard-codes the pilot analysis, leaving the rank and dual-link logic untested.
- **Memory:** `memory.md` excludes static data and stack, which is exactly where the +81.7 KB table and the window sit.

**Ways for K to win safely**
- Bypass the trie for ASCII and for scalars matching a sole active choice.
- Lend K the output window to fill. This removes the ends encoding, the host decode, the linear `script_inherit` scan and the 256/257 sentinels.
- Validate `SCR_OPTIONS` at generation, not per row.

**Friction and cost.**
- **Syntax:** dead guards (`j>=SCR_LIMIT`, `unit>=256`, `depth<1`), `as_u64(0)`, sentinel returns, and layout literals repeated across three files.
- **Authoring:** `compact.rs` plus `table.rs` is about 90 lines. The K path is several hundred in two languages.
- **Build:** cost is unmeasured for the K compile, Lean over 805 sites, the generator, and a table literal escaped to four characters per byte.
- Authoring and build speed need their own measurements; the port shows neither.

**Language change.** None is warranted yet. The strongest candidate is typed constant tables with static lengths plus loop-bound facts. Measure a guard-stripped arm first.
