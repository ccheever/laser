# LLP 0038, Measuring mixed lines — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of mixed measurements, budget behavior, dispatch and the Rust comparison. LLP 0038 records the outcomes.
**Input:** Laser-Measure.OEas9T/panel/measure.txt, SHA-256 f66d028fe21bf3ce30f887e31e15b20bc5575493a6972c3bdb8552c23bed3bb1

**Decision: Revise** (keep experimental; do not adopt).

**Assessment:**
Ownership is the strongest aspect: immutable table borrows end before `Poll::Pending`, `scan` allocates nothing, and `LineJob` remains 1568 bytes. K’s named fields and `facets`/`certify` clauses are readable, but ergonomics suffer from the 14-scalar `measured_fit` ABI, duplicated bitflags across Rust and K, and the verifier-forced `scan_span` helper.

Performance is not competitive. On `scan`, K loses 0–16 to `packed` Rust, 0–14 to `aligned`, and all three captured widths to `packed`. Sharing `scan_span` regressed plain-text scans +11–16% vs `prior` (`latin`, `unbroken`, `thai`, `kana`, `rtl`). Mixed detail-heavy inputs regress severely (`edges` +197.5% scan, +23–31% walk/full; `spaces` +213.9% scan) because `k-counts.csv` shows 242 `edges` spans with 0 charges and 242 immediate stops. Small-budget runs are also consistently slower than `ship`, `aligned`, and `packed`.

**Challenging the Comparison & How K Can Beat Rust:**
The `full` wins on `thai`/`kana` (-12–14%) stem from `prior`’s preparation work (-15.6 KB peak heap), not this port. Meanwhile, `aligned` (identical algorithm, inlined safe Rust) beats K by 15–39% on mixed scans, proving FFI boundary and non-inlining overhead—not K’s safety guarantees—dominates. Without weakening guarantees, K can beat optimized Rust by:
1. Specializing `scan_line` and `scan_mixed` (removing `mixed: bool`) to eliminate plain-text overhead.
2. Passing `edge_prefix`, `removed_edge_prefix`, and `spaced_hyphens` slices into K so `edges`/`spaces`/`shy`/`discretionary` avoid per-candidate FFI bounces.
3. Enabling cross-language LTO/inlining and replacing 14 scalars with a `#[repr(C)]` struct.

**Technical Challenges:**
- **Correctness/Bounds:** `scan_row` only flags `terminal && flow.has_place` or `is_atomic()` as `SCAN_LAST_CELL`. If a non-terminal soft/emergency break precedes a non-atomic `place` after a hanging space, `scan_span` returns `SCAN_DONE` instead of consulting `after_hanging_space_with` (`FIT_INSPECT`/`Skip`). Also, `measured_fit`’s `other > used` misses IEEE-754 `(-0.0).max(+0.0)`.
- **Direct guard:** **Do not keep as written.** `detail_first` ignores `filter` and leading/joining exclusions (bypassing spans on skipped rows) and is untested on captured/budgeted runs.
- **Order/Pause/Masks/Summary:** Filter-before-charge, detail-before-charge, and `!scan.measuring` tab-resume are sound, though resume re-runs `filter_break`/`flow.index`. 32-bit masks cap paid batches at 32 rows, inflating FFI calls. `walk.rs` summary merging is correct but implicitly couples `SCAN_NEWLINE_QUERY` to `last_reg_end`.

**Prioritized Blockers:**
- *Before next section:* (1) Audit/fix non-terminal hanging-space `place` handling in `scan_row`; (2) Split `scan_line`/`scan_mixed`; (3) Replace the 14-scalar ABI with a struct; (4) Drop `direct` or absorb edge/hyphen detail into K.
- *Before adoption (separate):* Affirmative per-workload parity against both `ship` and `packed` Rust across primary, two-layout captured, and budgeted workloads.
