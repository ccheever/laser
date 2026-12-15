# LLP 0038, Reading across text items — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhiteBatch.t6hnwe/panel/whitebatch.txt, SHA-256 cab2f4d6822291c7cd535c7fabad8f1742f1e5fc75272e4b8496973fbc4239bd

**Recommendation: Revise** (keep experimental; do not accept as-is). `white_stream` eliminates the ~50% `overflow` layout regression against `prior`, proving cross-item streaming works, but introduces a 15–20% CJK slowdown against Rust, adds avoidable ABI friction, and leaves core verification unfinished.

**Provenance, UTF-8, and semantics.** `Items::single_text` is a manually maintained flag that grows `Items` by 8 bytes (`scheduled` peak `+8` B vs `prior`) and risks silent drift if future mutators bypass `push`/`push_text`. `white_text_tag` duplicates `Items::push_text` without a shared source of truth. More costly, `white_stream` re-validates UTF-8 via `decode` on bytes Rust already guarantees are valid `&str`; on 3-byte `cjk`, this leaves K `+18.1%` / `+14.9%` slower than `aligned`/`fused` in `section` (`+14.7%` / `+19.8%` in `paid`). The 512-byte window avoids mid-scalar truncation only because `words.len() <= 128`—an implicit cross-boundary invariant.

**Scheduler, failure order, and cancellation.** Phase-2 header deferral preserves `Work` credit equivalence, and `TextInput::from_items` safely falls back on invalid styles or wide sources—though `u32::try_from(style)` is unchecked. However, `collapsed` still eagerly allocates `raw` to `items.text().len()` (up to 4× over-allocation on emoji) and drops it synchronously on cancellation rather than retiring via `work.releases`; owning-drop tests remain unrun.

**Verification and Rust comparators.** Lean certifies 846 no-alloc/no-trap sites, not tag equivalence, UTF-8 decoding, scheduler accounting, ABI marshaling, or machine code. Results are a preliminary 5-pair single-link survey—missing the all-scalar sweep, checkpoint traces, owning drops, 2-link 18-pair runs, and matched Rust build/authoring costs (~764 ms verify, ~915 ms clean). Meanwhile, `fused` still bit-packs `u64`s through a 128-entry batch loop, understating idiomatic Rust, and only 4/12 inputs hit `white_stream`, leaving `accent`/`rtl` 34–38% behind `earlier`.

**Ergonomics and concrete fixes.** Numeric phases (`0..=2`), manual `u64` bit-packing, duplicated `WS_*` constants, and per-call `[0; 128]` stack zeroing add noise and overhead. Fix by: (1) replacing `phase` with an enum and generating tag/constant tables from one definition; (2) hoisting the scratch buffer out of `TextInput::read`, checking `u32::try_from(style)`, and packing `single_text` into existing `Items` niches; (3) finishing the all-scalar sweep, owning-drop, and 2-link studies.

**Beating Rust safely.** Without weakening `no_alloc`/`no_trap` guarantees: (1) pass a typed valid-UTF-8 slice across the ABI so K skips surrogate/overlong checks (closing the CJK gap); (2) write `WhiteRow` directly into a host slice to eliminate the `u64` bounce (`overflow` vs `fused` `+8.3%`); (3) add a certified SWAR/SIMD ASCII fast-path scanning 8–16 bytes for `< 0x20` or `>= 0x80` to outrun `str::char_indices`.
