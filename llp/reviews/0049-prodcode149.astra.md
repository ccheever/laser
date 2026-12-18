# LLP 0049.017, Composing checked operations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodcode149.txt, SHA-256 41aebb9c2b0b6dc4f7010ddecd55719aebe0e9f25fca9aa38320cce5f15a42d8

**Verdict — Request changes before accepting the extension.** The widening decoder and seven-bit cursor arithmetic look sound by inspection. I found one extraction defect and several gaps in the evidence.

### Findings

1. **Medium — Counted-loop capture misses casts.** `machine/portable.rs`, `Body::counted::visit`, traverses `Local` and `Binary` but ignores the newly admitted `Cast`. A loaded u32 referenced exclusively through a widening cast inside a counted loop never enters `captured`. `inner.expr` consequently rejects an initialized read. This fails closed. Recurse through casts. **Deciding test:** construct IR with a prefix-loaded u32 and a two-iteration loop accumulating its zero extension. Require successful extraction and the expected doubled value.

2. **High — Native guard correctness remains unestablished.** `proof.rs` checks aggregate displaced bytes and site identities. `support.lean::marshal` checks element extents independently. Neither establishes that emitted guards enforce those same extents before native loads. **Deciding test:** invoke the wide leaf directly with lengths `(15,16)` and `(16,15)`, placing each short view against an inaccessible page. Require the correct contract failure without a native access. Repeat with mixed widths and overlapping immutable views.

3. **Medium — The tied-register test checks encoding only.** `widening_products_read_old_operands` never evaluates either lane. A decoder that overwrites the low destination before sampling the second source lane could pass. **Deciding test:** execute tied `umull v0.2d,v0.2s,v1.2s` with low source lanes `(2,3)` and `(5,7)`. Require both modeled and linked outputs `(10,21)`. Repeat with accumulating forms and carry.

4. **Medium — Cursor regression coverage stops at extraction.** `typed_prefixes_keep_element_width_and_source_order` queries Rust-generated JSON. Add direct Lean `portable` acceptance and rejection tests for two 64-byte streams, independently omitting or duplicating each final read.

### Performance

The wide schedule is promising. At 341 triples its ordinary-K ratio interval reaches 0.80644, exceeding the 0.76923 threshold for a demonstrated 1.3× speedup. At 4,096 it remains approximately 4.8% slower than tuned Rust and 11–13% slower than tuned assembly. Establish assembly schedule equivalence from linked instructions and report memory costs before claiming parity.

Try a proved 12-element cleanup block after the 16-element loop. The split score leaves 12 and 13 residual elements respectively at those primary sizes. This preserves exact extents and reduces scalar cleanup substantially.

Keep Rust in production. This review used the supplied packet only, without executing tests.
