# LLP 0049.019, Incremental line fitting — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/baseline152.txt, SHA-256 599a885cf6d21dcb863799f5e9117c879bfbcce95a6600916daaac72371d465c

**Fairness & Contracts**
Contracts, representation (cumulative `u32` ends), algorithms (O(1+inspected) `fit`, O(log(used+1)+1) `hit`), and flags (`rustc -O -C target-cpu=native -C panic=abort` vs `clang -c asm.S`, harness `-O3 -mcpu=native`) are fair. All three honor disjointness, alignment, zero/null (empty buffers never dereferenced), invalid shapes (`C > 2^20` or `used > C` -> max output, status 0, storage untouched), 64-bit overflow prevention (`<= 25*(2^32-1)` before `limit` check; existing width `> limit` rejects zeros), and <=4 KiB stack with no heap/globals/externals.

**Challenges**
- **Safe Rust (`rain`)**: Solid bounds and branchless `select_unpredictable` search, but scalar 16-word `fit` leaves NEON throughput unused, and `search` pays loop/slice-split overhead plus scalar 8-word reduction. Defensively, `first_chunk_mut` returning early instead of `break` relies silently on `input.len()==space.len()`.
- **Tuned Rust (`gale`)**: `gale_fit` has a 4-stage serial `vdupq_laneq_u32` dependency chain across `d0..d3` (unlike `gold_fit`'s two independent 12-word halves) and drops 24->4 on stops. `tuned_search` uses plain `if` in its halving loop rather than `select_unpredictable`, leaving `csel` generation to LLVM heuristics.
- **Arm64 (`gold`)**: `_gold_hit`'s computed `br x10` via `adr Lfound-(28*16)` (addressing into `_gold_fit`) risks indirect-branch misprediction across mixed sizes (17/257/4096) and is fragile under BTI/layout changes. `_gold_fit`'s `Lretry` discards a valid first 12-word half (`x12 <= limit`), replaying 4-by-4. `asm.S`'s script omits `nm -u` verification (though symbol-free).

**Expert Label & K Comparison**
An expert label is justified: `ccmp` validation, `uaddlp`/`trn1`/`tbl` prefix-sum reuse, dual-pipeline 24-word ILP, power-of-two windowing, and clean zero-stack Arm64/Rust craftsmanship.

A K author naturally expresses cumulative scans (`+\`) and binary search (`bin`), but under equal guarantees (no runtime, heap, allocations, or copies; strict in-place C ABI), interpreted/boxed K cannot compete on 17/257-word latency or single `hit` calls; only an AOT SIMD-compiled K could rival large-run `fit` throughput.
