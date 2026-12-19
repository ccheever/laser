# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/storecode185.txt, SHA-256 33dcd9a58e814f48e2dfeb389dc03d5eca10dc0a21bdb5ea6158003d87ed05f8

**Store-role split**
- *Non-blocker*: `ArmEdit.Runs.storeAt` only enforces `p ≠ e.output`, not `p ≠ e.output + 4`. Soundness holds because `ValueBytes.published` and `Leaf.wide` require `SlotFor 8 e w` externally, but `storeAt` itself does not rule out upper-word overlap.

**Call/return proof**
- *Sound*: `Direct` and `Returned` tie `invoke` (`BL`) to a concrete `BeforeResult` path through `output64` to `ret` with `x30 = call + 4`.
- *Outside scope*: Host Rust execution after `call+4` remains unmodeled.

**Paired comparison**
- *Blocker*: In `measure`, the pre-timing sanity loop reuses `buf` across arms without resetting it and only asserts return equality, missing overwrite bugs on real fixtures. Also verify `order` actually rotates per round (`for &i in &order` does not).
- *Statistical issue*: Bootstrapping `runs = 5` process blocks has only 126 unique resamples, making `[99],[3899]` intervals coarse.

**Rust comparison & faster K**
- `black_box(i)` inside `measure`'s inner loop adds `match`-dispatch overhead that distorts small-function comparisons between inlined Rust and FFI-bound K.
- **Faster K**: Add a `left >= 2` fast-path loop with a 1-record tail to replace two `subs/b.eq` checks with one `subs left, left, #2`, and use `stp` for `dense` (`u32`) pairs—preserving the exact write log and `SlotFor 8` proof.
