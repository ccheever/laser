# LLP 0038 and 0038.000, rolling lookahead — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Phases.2JR5EO/panel/rolling.txt, SHA-256 449d402925df15a08bcf5c8a57cbb9b4335aed22ae2131357db9887ac236a0d4

**Disposition:** agree — keep experimental, no adoption. This is one link order, so treat it as preliminary.

1. **Parity fails against matched Rust.** `roll` beats `ship` but trails `rustroll`: rules +7.7% to +14.7% (all lower bounds positive), CSS +5–7% on three inputs, ASCII job +3.0% [1.2, 6.3]. The gain comes from the packed layout, not K. Say so in the LLP and define the `page` arm.

2. **K's gap is undiagnosed.** `rollforce` is within noise, so check elision is not the lever. Diff the loop's disassembly against `rustroll`. Then test three hypotheses separately: per-call fuel, cross-language inlining, and an exhaustively verified class-pair table.

3. **Coverage hole.** `line_class_interactions` uses `ch: 'a'`, so `describe` returns early and the 11.5M windows never set property or ZWJ bits. Compare K with `rolling.rs` word-for-word across property bits and arbitrary summaries. `ensures result==words.len` is vacuous for `return words.len`; drop the return or prove an output range.

4. **Checkpoint invariants are debug-only.** In release, cache hits ignore `state`, and a cursor one or two behind `start` returns descriptor words as decisions. Make the cursor check unconditional. One charge now covers 64 decisions, and the worst mixed and marks polls roughly doubled in the single sample. Add poll latency to acceptance.

5. **Ergonomics and 0038.000.** Bit layouts are hand-duplicated across kernel, adapter, table generator and control; generate them from one source. Defer typed descriptors and pattern syntax. Mixed directories still silently skip `.lsrk`; make that an error. Every build path should honor or reject `--force-all-checks`.
