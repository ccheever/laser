# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/pathfinal163.txt, SHA-256 3889ddae2e5589cab746c6387118bbb4af4f776eaf1a1801e9611661655bb245

**Blocking problems:** None found. `Path.wp` blocks zero-step cut stops via `entered = false` (confirmed by `departure`), turns faults/missing words/exhausted fuel into `False`, and separates `.ret` from `.cut`. `ClearMachine.clear` and `Clamp.placed` derive concrete `Edit.Runs`/`Runs` executions under standard axioms only, with explicit footprint, slot, and frame checks.

**Reassessment:**
- *Correctness & trust:* `sound` connects `wp` directly to `Edit.Runs`, and `drain` enforces strict rank decrease (`width > 0`). `Frame.check` is independent of the frontend.
- *Generality:* One unchanged `ClearMachine.lean` passes four distinct schedules, and `Clamp.lean` reuses `Path` for a read-only scalar procedure. Remaining coupling is in `ClearMachine`'s `exactlyOne` queries (`backwardTests`, `returns`, `subs32 1 1 n`), which assume one loop, one return, and fixed ABI registers.
- *Negative tests:* `Negative.lean`, `Counter.lean`, and the reversed-`CSEL` test cover self-loops, unreadable loads, store-order observability, and wrong schedules without timeouts.

**Performance vs. Rust:**
- Aligned 32–4096 words: `tile`/`split`/`ahead` match `local` inline asm and beat `natural`/`tuned` Rust by ~30% at 32 words (no call overhead).
- Shifted (`offset=1`) 512–65536 words and aligned 65536 words: `tile` trails `natural`/`tuned` Rust by 19–86% due to unaligned `stp` splits and cache-line allocation.
- *Improvements preserving guarantees:* Add an alignment prologue before the `stp` loop for shifted buffers, and model non-temporal `stnp` (or `dc zva` for aligned 64B blocks) in `ArmBlock`/`ArmEdit` for large clears—keeping the same `Path`, `Frame`, and `Agrees` theorems.
