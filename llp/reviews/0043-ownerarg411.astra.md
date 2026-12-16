# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg411.txt, SHA-256 b8772b4f8f2b713b6ec3f26d46ebf47cb69dcb1af5c0c8270300be91ecec3832

**Recommendation: retain the split and external Rust adapter.** Run the isolated experiment, with withdrawal and a compiler diagnostic as the likely outcome. No production ABI change.

- **.000** Require checked declaration identity before recognizing private messages. The shown prefix-and-name lookup alone cannot establish provenance. Suggest splitting only constructible records, preserving existing mode and session errors.
- **.001** Reuse Rust’s existing `SlotId`. Measure adapter code, generated instructions and cross-crate inlining. Count recurring K edits separately from Rust convenience.
- **.002** Keep metadata experimental. Test the 64-parameter boundary, including receiver and output, and stale same-width reorderings. Wasm callers still supply interchangeable integers.
- **.003** The trace allocates the highest valid page early. An out-of-range refusal never exercises partial growth. Inject allocation failures during directory and cell expansion, then verify resident generations, lengths, capacities and retry behavior.

Predefine recurring savings across independent clients. Another refusal alone warrants investigation, insufficient grounds for shipping.

Compare optimized shipping Rust and matched Rust under identical call frequencies, allocation policies and result consumption. Separately benchmark carrying the validated index through removal and returning it from successful growth, preserving bounds, generation and ownership checks.
