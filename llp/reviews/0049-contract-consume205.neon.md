# LLP 0049.017.011, forwarding facts through edits, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the pop and read-forwarding trial.
**Input:** Laser-Ibex3.M7rKdG/panel/consume205.txt, SHA-256 7bd41ee05b3a102308e77b7568d53ce370f5582066c2e7b9a897c389bcf6c40e

**Correctness & Scope**
`ForwardReads.lean` is sound and well-scoped: `latest`, `forward`, and `latest_append` reason over arbitrary ordered word logs without erasing history, conflating live and vacated cells, or assuming non-aliasing (`omega` discharges only provable disequalities). Reusing it in Ibex3 (`Field.lean`, `Schedule.lean`) and `Prefix.consume` (`Pairs.lean`) is clean. In `Four.lean`, `resume_hot` and `first | resume_hot first | resume_hot third` let instruction effects select the 2- or 3-input proof without compiler switches. The `absorb` branch in `step/{feed,refill}.lsrm` (+48 bytes, unchanged callers verified via `cmp`) preserves the exact write log. Refusals are strong: `Pop.lean` (`[propext]`) proves `wrongTop` and `lost` (where final memory hides a dropped store) are rejected across all four images.

**Measurements & Rust Comparison Challenges**
`step` improves `mixed` by ~6% at 4,096 (0.933–0.941) with neutral `append`/`pairs`/`capacity` (0.998–1.001). However, the Rust comparisons should be challenged:
- `step` and `four` Rust are literal ports of K’s branch tree, not idiomatic or shipping Rust; LLVM emits scalar loads/stores and tail bounds checks, inflating K’s `append`/`capacity` lead (0.603–0.657). Even so, K *loses* to `step`/`four` Rust on `pairs` (1.093–1.100) and to handwritten Arm64 at 4,096 on every family.
- `Gale` (`tuned`) relaxes the write-log guarantee by omitting the first cancellation write, and only `previous` K is address-matched; within-image Rust/Gale ratios remain layout-sensitive, and 12-block bootstrap intervals break the 4-block balance.

**Risks, Ergonomics & Decisions**
`proved=false`, `selectable=false`, and string-spliced staging (`stage.py`, `maxHeartbeats 7200000`) confirm this is experimental only—suitable as a workload-specific option, with no production or parity authority.

**How K Can Beat Rust With the Same Guarantees**
1. **Verified inlining** of `feed`+`fare` into `settle` to eliminate call/frame overhead (especially visible at size 17).
2. **NEON `ldr/str q` + `ccmp` chains** on the 4-append path and tighter `pairs` scheduling (avoiding post-index `str ..., #0` and redundant branches) while preserving the exact write log.
3. **First-class label invariants** in the checker so `cached` is stated once at `hot`, removing spliced proof text.
