# LLP 0038, Itemization job — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Itemizer.lDFldV/panel/itemjob.txt, SHA-256 4924af43f9ececa07a575442ef434bc086b57a4778045edbfaf276cd46b57ed6

**Recommendation: Revise.** Keep shipping Rust; do not adopt without parity on the full 18-pair dual-link benchmark.

**What K actually owns.** The packet overstates ownership. K owns only a numeric cursor and phase machine; Rust still owns text, styles, bidi levels, grapheme tables, `shaping::pack` (and `before_fault` lookahead), `run_boundaries`, `fallback_window`, `flow.index`, `fallback::append`, `Work` accounting, and panic/refusal dispatch. Rust also reads `ItemJob` fields directly (`head`, `pending`, `at`, `target`, `through`, `cell`, `mask`, `used`), leaving the boundary leaky.

**Ergonomics and syntax.** `item_step(j, event, a, b, c, rows, codes)` is an awkward multiplexed ABI with positional `u64` registers and manually mirrored `ITEM_*` constants. `ITEM_EMIT` must thread `rows` solely because span completion tail-calls `item_span`. Repetitive `as_u64` casts and redundant `ITEM_MAX`/bounds guards—needed to discharge Lean’s 708 `no_alloc`/`no_trap` sites—clutter `itemizer.lsrk.in`.

**Correctness, indices, and reply handling.** Three coordinate spaces interact: paragraph-global cells (`first..stop`, `cell`, `until`, plus window-relative row deltas), span-relative bytes (`at`, `target`, `resume`, `through`), and request-relative endpoints (`lo`, `hi`, `consumed`). Trace probes match `ship` across 1,024 isolated, 672 integrated, and 40 malformed cases, but K trusts Rust’s `ITEM_MAP` cell index (checking only `cell < a <= stop`). In `ITEM_REPLY`, Rust eagerly runs `is_char_boundary`, `bounds.binary_search`, and `runs.last()` before K validates bounds or needs grapheme/stitch flags.

**Ownership and cancellation.** Retaining only scalar indices ends all borrows at each FFI return, making drop-at-any-poll cancellation leak-free. However, `ItemJob` adds 120 bytes to the scheduled future over `prior` (+256 over `ship`), duplicating state alongside Rust’s `rows`, `bounds`, and `replies`. Lean certifies safety, not liveness, cancellation, or data provenance.

**Performance and controls.** The noisy five-pair survey shows heavy FFI-chatter regressions: `brackets` public jumps from 322 to 1,145 K calls (+20–32% vs. controls), `early` regresses +36–47% in `public`/`scheduled` (+95–122% in `section`), and `short` takes 9 `item_step` calls (+73% vs. `ship`). The `aligned`/`fused`/`direct` controls fairly test the whole-design FFI cost, though they retain earlier K script/box calls while `ship` conflates older K wins with this loop’s tax.

**Consolidation and beating Rust.** Merging `ITEM_REQUEST` count with the first reply, eliding `ITEM_MAP` when `through == length`, and gating validation queries are sound—provided `ITEM_BOUNDS` still precedes the first reply’s `charge!(work)` when `replies.len() > 1 && length <= limit`, and empty replies still return `ITEM_SHORT`. Even then, K cannot beat optimized Rust at one FFI call per event; beating Rust while keeping `no_alloc`/`no_trap` guarantees requires batching replies/spans, absorbing `pack`/`append`, or cross-language LTO.

**Recommended tests.** Add direct `item_step` protocol tests (wrong-`event` poisoning, `ITEM_MAX` edges, `rows.len > 64`, `ITEM_ROWS` fault-flush guards, `item_cut` invalid `width`/`right`, bad `ITEM_MAP`), equivalence tests for merged-reply `ITEM_BOUNDS` timing and grapheme-tail `ITEM_MAP` elision, and per-phase drop tests before the clean 18-pair run.
