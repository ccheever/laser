# LLP 0049.018, Authoring machine blocks — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowfinal150.txt, SHA-256 0f540fecbc8efaa34a6e3275ef77a15f0c202e32b7f53062e123832cdcdfa71f

**Assessment: Ready to proceed; no material correctness blockers remain.**

All prior critical findings have been addressed in the updated code and tests:

1. **Map diagnostics (`rows.rs`, `interface.rs`, `machine.rs`):** `Origins` now preserves `input` and `result` line numbers alongside instruction lines. `parse_mapped` routes `interface::inputs` and `interface::outputs` errors through `located`, and `Suite::map` restricts `output`/`stores` to `xN`. Duplicate registers, out-of-range indices, lane operands on `output`/`stores`, and pinned or late map rows now report at their physical lines, with unit tests covering each case.
2. **Terminal diagnostics (`rows.rs`, `machine.rs`):** `Suite::collect` defers missing-`ret` checks to `parse_mapped`, which validates all non-`ret` instructions at their own lines before checking for a trailing `ret`. Invalid final mnemonics (`reet`), `ret` with operands, early `ret`, and missing `ret` are cleanly separated and tested.
3. **Binding locations (`assembly.rs`):** `bind_at` failures that carry an instruction origin now strip the inner `K line ` prefix and report at the `bind` line (`remapping original line N: ...`), eliminating double-prefixing.
4. **Swap and compatibility coverage (`tests.rs`):** The swap test now asserts `input_registers()` directly and checks exact lowering parity against equivalent quoted declarations, complementing the differential gate (`14` vs `11`). Pinned `words` result fields and sibling `bind` equivalence against legacy quoted blocks are also covered.

**Minor non-blocking observation:** There is still no unit test triggering a `parse_mapped` instruction failure inside `bind_at` to exercise the `"remapping original line ..."` error path directly.

With 49/49 syntax tests passing, offline parity across 91 declarations, and differential rejection confirmed, no blockers remain pending workspace test completion.
