# LLP 0049.017.010.001, Typed edit equations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedrev175.txt, SHA-256 2a7e1e027a31643cf5f7ab9ea425c959ccc536ac535f14746b251cf4a817601c

**Keep Rust in production.** The shared heap and closed substitutions make the proposed theorem meaningful. `legal` must hold for each byte view against the same destination, allowing overlapping inputs. A live loan remains a separate assumption. `invoke` uses argument indices and an ordinal, but ignores `target` and `dst`. Shapes and modes are descriptive. Binding comes from `closed3` and explicit slots. Translation fidelity, physical ABI and machine execution remain open. No graph is selected.

For every legal input and initial heap, prove `some` on every branch. Specify `closed0` against an independent cursor, including all five fields, error precedence, ordered writes and every heap address. Compose those results through `closed3` because `invoke` discards child histories.

**Discriminator.** At capacity two, use `[1]`, then `[0,0,1]`. Retrying `[1,1,255]` leaves `[0,1]` while returning 2. Retrying `[0,0,1,255]` leaves `[0,2]`. Both third calls report UNKNOWN before FULL. Only the reverse trace `[returned 2, read (base+1), returned 1, returned 0]` exposes a delayed load in the second case.

Prove all 256 widths equal the masked little-endian entries and derive nonwrapping advance from remaining length. Compare `closed2` with `closed1` on scalar and entire heap only. Their traces differ.

Across batches, K took 12.1–13.1% longer than separately compiled Rust. Cross u32 and pointer-sized cursors with matched loop schedules in both languages. Try widening K’s address arithmetic while retaining proved u32 bounds, inspect extensions and dependent loads, and give Rust the same tuning. Shipping `decode_all` builds operands, so its timings cannot establish parity.
