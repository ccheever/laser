# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanedraft59.txt, SHA-256 e3a0ff473bb4770c0d50b95876e802584ca6e8f9bcb2085ba1a7e91d485a1436

Packet-only review; nothing run. Both drafts need revision.

**0046.034 — named lanes**
- **Model:** `machine` guards `outputs.all (· < 16)` and returns `mapM out.x`, so lane codes 16–31 always fail. Add a lane branch through `Lanes.scalar?`. Specify whether `fmov d7, x1` (zeroed upper half) counts as initialized.
- **Emitter:** `kr{i}` and `saved{r}` use bare indices, so `outputs a x7 b v7.d[0]` collides. Namespace by register class.
- **Publication:** stores remain Clang's. The four-word trial doesn't cover permuted fields; test a lone `d[1]` and split lanes.

**0046.035 — explicit stores**
- **Model:** the decoder must reject Rn=31 (SP), STUR, STNP, writeback, D/S stores and Q sources failing `scalar?`, and define Rt=31 (XZR). Test `str x8, [x8]` and `fmov d0, x8` as address escapes.
- **Ownership:** reading before storing keeps the result correct under overlap but still corrupts the borrowed input. Disjointness stays an unproved caller obligation; say so in reports.
- **Publication:** differential mode writes scratch and a compiler copy publishes, so the chosen words are not the final stores. Report per mode.
- **Linked ABI:** the example already uses x8 as an input. If slices pass by value they fill x0–x7, leaving `out_ret` on the stack: a load and move per call. Check the linked caller for temp-then-copy.

**Together:** expect no speed difference; 035 buys evidence. Judge store choice by linked words and instruction counts, since a four-instruction delta sits below timing noise. Report proof size and compile time per variant.

**Rust comparisons**
- Shipping Rust is probably inlined: no repeated bounds checks, no status branch, possibly no stores. The two-`STP Q` row would be an out-of-line artifact; inspect the shipping loop's words.
- Equal guarantees means matching panic versus status and slice versus `&[u64; 4]`.
- Gate the decision rule on the unaltered rebuild's A/A interval; report inconclusive separately from a Rust win.

**Beating Rust:** remove the boundary. Export a batch loop in K around the inline block with one guard set per call, take fixed-size arrays so length lives in the type, and write each row straight to its final destination.
