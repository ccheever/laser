# LLP 0038, Graphemes in the line engine — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the proposed integration, tests and initial timing excerpt. The research records the later controls and tests.
**Input:** Laser-WholeText.CkTsQk/panel/together.txt, SHA-256 e411fa7452e4663422d49bc5f8042d6fcd35434d4f61ff112bd98920afde709a

**Material flaws:**
1. **Omitted controls:** `draft.md` and `timing.py` define `only` and `forced` arms, but the enclosed results omit both—hiding the cost of the 34/97 unproved checks and grapheme-only `job` impact.
2. **High noise:** 7–14% duplicate thresholds (`label`/`crlf` `job`, `marks css`) mask 4–13% regressions as `open`.
3. **Adapter waste:** `boundaries` pre-scans `chars().count()` (allocating 18 KB vs `ship`’s 32 B on `wide`); `boundary_steps` validates `is_ascii()` upfront, yet `resume` re-runs `all_ascii()` per 256-byte chunk and zero-fills via `out.resize(end, 0)`.

**Rust comparison & performance:**
K’s 13–38% `job` wins over `ship` (7/8 workloads) stem from the K line engine, not graphemes: `k` vs `prior` is `open` on all 8 `job`s. Against table-matched Rust (`matched`/`tuned`/`trusted`), K trails by 13–55% on non-ASCII `sync`/`steps`, 68–183% on ASCII `steps` (protocol/chunking overhead, confirmed by parity with `matched`), and 4.4–7.9× on ASCII `scalar` (FFI overhead).

**Scheduling & correctness:**
Strong empirical coverage: `schedule.rs.in` verifies lockstep polls, cancellations, and `Work.steps` residue across all 256 credits alongside 853 Unicode 18 rows. Gaps remain: only 63/97 Lean sites are discharged in graphemes, with no semantic or codegen proofs.

**Ergonomics & syntax:**
K syntax (`record`, `facets`, `certify`, `ensures`) is clean and readable despite verbose casts (`as_u32`/`as_u64`). Integration ergonomics are brittle: 30+ patches, two distinct `laser` flag sets, and manual `#![no_std]`/binding edits.

**How K can go faster (preserving guarantees):**
Discharge the remaining 34/97 Lean bounds/table checks, extend `--prefix-output` to `resume` to eliminate zero-fill, avoid redundant `all_ascii` scans on already-validated ASCII chunks, pack `History` into a single register across FFI, and use cross-language LTO for `step_scalar`.

**Recommendation:** **Revise** (keep as reproducer; do not adopt). **Next highest-impact action:** publish the missing `forced`/`only` results to quantify check overhead, then discharge the 34/97 Lean obligations and add trusted prefix output to `resume` to close the gap to `matched`/`tuned`.
