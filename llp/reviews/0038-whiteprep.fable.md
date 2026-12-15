# LLP 0038, Preparing raw text — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhitePrep.TXuVnu/panel/whiteprep.txt, SHA-256 400ac7f4e38c8f401f1204bc4337f3d7fe1c27d066a4eb68fe431e55ba26abe3

**Recommendation: revise.** Keep the constant-state leaf tracking (`WhiteGather`, `white_edge`), but withdraw `white_read`'s per-scalar ABI as drafted. I traced the supplied text only; nothing was run.

**What holds**
- **Window:** 4×limit bytes always holds `limit` whole scalars, so a truncated scalar is never decoded, and rejection commits no state.
- **Equivalence:** source ranges, CRLF, charges, the leaf short circuit, `before`/ForcedBreak under mode 0, generation keys and transparent tags all match `wide_collapse`.

**Defects and gaps**
1. **Malformed input:** `box_edge` hits `unreachable!` on any empty non-edge item, where the wide path treats it as a close and records an edge. `Items::plain("")` is tested only synchronously, where the plain fast path hides this.
2. **Coverage:** the 124,416-word test has no box symbols, one style and fixed flags, so it never reaches the new code.
3. **Style failures:** the panic text changes from "index out of bounds" to "invalid style", and the test's class merges them.
4. **Cancellation:** memory.md omits the readiness, cut and release counts that method.md requires.
5. **Constant-time close:** it is tagged observed but unmeasured, since no input has a large blank leaf. The old scan was already O(n) in total, so the gain is only bounded uncharged work per poll.

**Comparison**
- **Runtime:** Aligned as primary is post hoc and shares K's 1 KiB zeroed scratch and two-pass packing. On Section/Paid, K is slower on overflow, accent and rtl:

  | Against | overflow | accent | rtl |
  |---|---|---|---|
  | Fused | +98–107% | +57–62% | +51–58% |
  | Prior | +167–170% | +89–96% | +72–74% |

  Small recovers 29–66% on those rows, so scratch dominates, not decoding.
- **Memory:** Aligned and Fused also reach 736 bytes, so the saving comes from the state layout, not K.
- **Noise:** duplicate-control medians reach ±10%. Beyond Section/Paid only overflow is resolved; Full against Prior shows one regression (+143%) and no wins.
- **Compile:** clean medians imply −7.3% against −1.6% paired, which is noise. Only verify (+3%) is suggestive, and there is no Rust build or authoring baseline.

**Revisions**
- **Byte summary:** replace `white_read` with a K summary over bytes, since collapsible whitespace is ASCII. Rust then appends via `char_indices`, as in Fused, removing the 512-byte cap, the proof-driven dead checks (`size>4`, `i>=WS_BATCH`) and the UTF-8 recheck.
- **Typed ABI:** `white_edge` takes three adjacent positional bools and `white_read` adjacent u32 `tag`, `mode`. Results are in-band (0, `WS_DROP`), and `WS_NOT_BLANK`/`WS_INVALID` share values with modes and tags (matched.rs hardcodes 2). Use enums or a flags record.
- **Mask:** `collapsed_cell` uses `0x00ff_ffff` where `TEXT_CELL_MASK` exists; use one.

**Retests**
- **Timing:** add blank-leaf inputs (1 KiB, 1 MiB) and a one-character-per-item input, with Fused and ship primary under the full 18-pair, two-link protocol.
- **Equivalence:** extend the exhaustive alphabet with `[ ] { }`, unbalanced and reused keys, invalid styles inside leaves, and both flag values.
- **Scheduling:** run the empty text item scheduled, and cancel at every cut with release counts.
- **Limits:** run multi-character text with a source near `usize::MAX` in debug, and measure stack use.
