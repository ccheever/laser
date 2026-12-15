# LLP 0038, Font fallback runs — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Fallback.gjaHUf/panel/fontruns.txt, SHA-256 efdfd1c3bc4dfbf110e87e43975707c849f206561edbac6cf87f38c633bef5b5

**Recommendation: revise.** Keep it as an experiment. The port reads correct on valid input, but the research text overstates what was checked and the comparison is not against the best Rust. No adoption; all speed readings below are five-pair extremes.

**What holds up**
- **Mask arithmetic:** `0x7f+0x7f` cannot carry across lanes. The multiplier's partial products land on distinct bits (8k+7j+7), so lane k maps to bit 56+k with no carries. The forced seam and tail match the reference for `prior>255`.
- **Budget order:** each chunk charges 1+(n−1) with `n ≤ 256−steps`, so yields land on the same cell as the per-cell original and `crossed` cannot fire.

**Correctness and ownership risks**
- **Exact boundaries:** run ends now come from the cell table, not the validated byte range, guarded only by a `debug_assert`. Make `flow.byte(cell_cursor)==abs_start` and `flow.byte(until)==abs_end` hard asserts, once per range.
- **Fail-silent guards:** K's unreachable guards return 0, which Rust reads as "everything continues the previous run". Use the failure channel behind `.expect` instead, and assert `bytes.len() <= 64` in `append`, since K clips silently.
- **"No traps":** the `.expect` is a panic site on the shipped path unless shown unreachable.
- **Proof scope:** Lean covers one hand-transcribed octet. The seam, `word>>56` chaining, shifts, tail and clipping rest on a random test whose labels are only 0..7 (`x>>29`).

**Tests worth adding**
- **Multibyte partitions:** the 6,075-case matrix is all ASCII, so cell equals byte. Repeat it with 2-, 3- and 4-byte scalars.
- **Large multibyte flows:** no test or benchmark input exceeds 1,024 multibyte cells, so the `indices` branch of `flow.index` never runs.
- **Invalid replies:** empty, overlong, non-char-boundary, and a bad second range after a stitched first. The pinned test shows a short reply on a valid boundary reported as "split a grapheme" (inherited; `bounds` is `None`).
- **Smaller checks:** `name` is injective over emitted codes; the state of `runs` after a drop.

**Rust comparison**
- **Attribution:** aligned ≈ K and forced ≈ K on every row, so the gain is the algorithm, not K or its check removal.
- **Fused:** it takes under half K's time on overflow section (+122% [+86, +169]; paid +58%), while K beats fused by 20–30% on mixed text. No arm combines them, so the best Rust is untested.
- **Confound:** fused and direct also drop the 64-cell cap, mixing scan with chunking.
- **Anomaly:** prior is about 1.5–1.6× ship on early section and paid with the same Rust fallback. Explain this before the two-link run.

**How K could win**
- **Not by codegen:** aligned shows the same algorithm costs the same in Rust.
- **Equal-prefix fast path:** add a word-wide equal-prefix scan, or return a consumed count, so uniform spans run to the budget window instead of 64 cells per call.
- **One `flow.byte` per run** instead of two.
- **Guarantees:** same immutable slice, no retention, bounded loop, so `no_alloc`, `no_trap` and fuel hold. Otherwise claim parity plus certified guarantees, not speed.

**Text fixes**
- **Short spans:** the proposed fast path is misaimed. Short section is at parity with ship; the +16–32% short regressions on public, scheduled, prepare and full vanish against prior, so they are upstream. The measured weakness is long uniform spans.
- **Memory:** report against ship too. The future grows from 1,240 to 1,464 bytes, and K makes up to 35 more calls on one full input.
