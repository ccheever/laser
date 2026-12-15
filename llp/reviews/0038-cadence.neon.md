# LLP 0038, Scheduling the itemizer — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed scheduling repair, sources, tests and first paired run. The research records the follow-up.
**Input:** Laser-Schedule.WYPzFc/panel/cadence.txt, SHA-256 cdd5fdd9a7ef28fa184763718b4717c1706c01d19f1a572c57e0ccaeb6e565d9

**Recommendation: Keep (for the experiment; do not adopt yet).**
The repair restores exact logical-schedule parity with `ship` across all 49,632 traced calls, 1,696 polls, 672 residues, and 8 job fixtures, eliminating `prior`'s 20,404 mis-timed calls.

**Scheduling, Correctness & Ownership:**
Ownership is clean: `ItemJob` holds only numeric cursors, native loans end before every `.await`, and 913/913 `no_alloc, no_trap` sites pass. Two material concerns remain: (1) `Rows::next` speculatively packs/compacts up to 64 cells before `item_span` settles a cut, preserving logical step counts rather than work-per-poll on short or split-heavy runs; (2) keeping `Rows.data` (`[u32; 64]`) across `.await` inflates future size to 1,440 bytes (`ship`: 1,240; `inline`: 1,288).

**Ergonomics & Syntax:**
`facets`, `certify`, and `edit` are clear, but `no_trap` forces heavy boilerplate: redundant `ITEM_MAX`/`4096`/`window>scanned` checks, manual bit-packing, and untyped `(a, b, c: u64)` FFI multiplexing enforced only by Rust `assert!`s.

**Rust Comparison & Performance:**
`inline` isolates the shaping loop well (though its per-cell `binary_search` on `splits` slightly handicaps it against K's monotonic `Edges` cursor). K beats `ship` by 15–39% on 7/8 jobs, and `forced` shows check elimination saves ~3–8%. However, K regresses on `label` (+8–10% vs `ship`), `short` (+25–68% vs `ship`, +22–24% vs `inline`, +7–12% vs `prior`), and `brackets` (+15–29% vs `ship`).

**Faster K with Guarantees:**
Fuse `BEGIN`/`SCRIPTS`/`EDGES` transitions to cut FFI overhead on short inputs; move the 64-entry staging buffer off the async state machine to shrink future size; and strengthen checker range inference to eliminate redundant `no_trap` guards.

**Missing Decisive Tests:**
1. Early-drop/cancellation inside `fonts` (`ITEM_CUT`, `ITEM_BOUNDS`, multi-reply `answer_batch`) with release tracking—current shaping drop tests bypass fonts.
2. Scheduled full-`itemize_steps` tests combining `NaN` metrics, coincident box edges, and `before_fault` panics/refusals across all 256 seeds.
3. Combined job+layout benchmarks and future-size regression tests.
