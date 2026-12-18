# LLP 0049.017.010.001, Typed edit equations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedrev175.txt, SHA-256 2a7e1e027a31643cf5f7ab9ea425c959ccc536ac535f14746b251cf4a817601c

**Verdict:** Keep Rust in production. The `Laser.Edit.K` sibling is the right direction, but these gaps remain. This is from the paste only; `K.actual` was not included.

**Soundness limits**
- **Bytes are still value-passed.** `Bytes` and `Heap` are separate functions and `run` never consults `legal`. Deleting `separate` breaks no theorem, so storage identity covers words only.
- **`none` is overloaded.** It conflates a trap, an arity mismatch in `put`, a short table and a stray `leave`. `open1 closed2` type-checks and returns `none`, so only total `= some …` statements count.
- **Layout data is inert.** Nothing consumes `shape`, `modes`, `Site.target` or `Site.dst`. Slots are unbounded `Nat`, so widths are unenforced.
- **Events are thin.** They carry no values and child histories are dropped, so fused agreement can cover values and heap only.

**Discriminator**
- **Saved versus delayed load.** When the retry rewrites 0 and 2, both agree on value and heap. Only `events = [returned 2, read a, returned 1, returned 0]` separates them; the delayed mutant must fail exactly that.
- **Consumer checks.** Under `closed0`, error implies `count=0` and success implies `count=written`. So `last_pc` cannot detect a dropped status check or a count/written swap; a second provider must break both.
- **Tables.** Agreement needs `table2_7[b] = table0_7[2b] &&& 15`, with sizes 256 and 512. I checked sixteen entries by hand.

**Challenge Rust**
The 12–15% gap survives the separate-object control, so it sits in the loop body. On Arm64 I would suspect residual emitted checks before index width. Give Rust a `u32` pc and diff the 144 bytes against `limited`. Medians at interval edges (1.131 [1.130, 1.153]) suggest placement effects, so relink before attributing the gap.
