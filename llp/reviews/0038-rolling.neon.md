# LLP 0038 and 0038.000, rolling lookahead — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0038.
**Input:** Laser-Phases.2JR5EO/panel/rolling.txt, SHA-256 449d402925df15a08bcf5c8a57cbb9b4335aed22ae2131357db9887ac236a0d4

**Disposition:** Keep experimental; no adoption or ratification.

1. **Performance trails matched Rust:** In the completed link order (`summary.txt`), `roll` beats shipping Rust via the 15 KB table, but lags `rustroll` by 7.7–14.7% on `rules`, 5.1–7.4% on three `css` inputs, and 3.0% on `ascii job` (with positive `label`/`ascii job` upper bounds vs `ship`). Speed up K without weakening guarantees via 64-bit class bitmasks for `or`-chains, ThinLTO or inline headers to cut FFI overhead, and isolating `fuel` cost.
2. **Async poll regression:** Keeping `Decisions` (`[u32; 66]`) across `charge!` yields in `tailored_from` bloats the future from 688 to 960 bytes, runs up to 64 uncharged speculative decisions per refill, and doubles max poll latency on `mixed`/`marks` (71/95 µs vs 33/41 µs).
3. **Correctness and proof gaps:** Lean proves `result == words.len` and `no_alloc`, not UAX #14 semantics or cross-file bit packing. `line_class_interactions` fixes `'a'` and `zwj_end: false`, leaving property bits and incoming flags unexhausted; `Decisions::at` relies on debug-only monotonicity.
4. **Ownership and ergonomics:** Synchronous exclusive loans are sound, but Rust-owned `Token` duplicates state, overloads bits 6–9 between input and output, and replaces `matches!` with noisy `or`-chains.
5. **LLP 0038.000:** Solid compiler fix and regressions; mixed directories still silently skip `.lsrk`.

**Revise:** Finish the second link order, curb future bloat and uncharged bursts, test bit/flag combinations, and close the `rustroll` gap. **Defer:** Typed descriptors, pattern syntax, and adoption until every section and integrated workload reaches parity.
