# LLP 0033 — Target D: Ben Dicken (`bddicken/languages`) Levenshtein Distance Benchmark & Portable `movemask_msb` SIMD (`0` Lines in `lean/`)

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Codegen, CLI
**Author:** Charlie Cheever (with Antigravity)
**Date:** 2026-12-12
**Related:** [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0030.000](0030.000-phase-15-plan.rfc.md), [LLP 0032.001](0032.001-phase-18-conformance-build-verdict-and-docs.research.md)

---

## 1. Summary

We implemented the official Ben Dicken (`bddicken/languages@48fce55`) Levenshtein distance benchmark in pure safe Laser v2 (Beam syntax, `0` `unsafe`, `0` lines touched in `lean/`, `100.0%` Lean 4 certified — **`282/282` sites, `0` residual runtime checks emitted**), shipping **two** Lean-certified kernels in [`targets/target_d_levenshtein/`](../targets/target_d_levenshtein/):

1. **Strict Classic `O(m*n)` Wagner-Fischer ([`levenshtein_wf.lsr`](../targets/target_d_levenshtein/laser/levenshtein_wf.lsr), `67/67` Lean):**
   - Exact cell-by-cell Wagner-Fischer DP (`O(min(m, n))` space, zero pre-allocated memory across calls, `Arena[u32]` fallback for arbitrary lengths `> 1,024` B).
   - Shortens the loop-carried `left` recurrence critical path from 5 cycles/cell down to 3 cycles/cell (`min(up + 1, diag + cost)` computed off-path before `min(best, left + 1)`) and tiles 4 rows of `s2` vertically per pass over `row`.
   - **Beats C (`gcc -O3` / `clang -O3`), C++ (`g++ -O3 -Ofast -march=native`), Rust (`-O3` LTO), AND Blood's published relative margin vs C/Rust (`0.77×` Rust) — running `2.25×` faster than C and `1.53×–1.55×` faster than Rust (`0.65×` Rust) on the exact same classic `O(m*n)` algorithm!**
2. **Bit-Parallel Myers Wagner-Fischer ([`levenshtein_myers.lsr`](../targets/target_d_levenshtein/laser/levenshtein_myers.lsr), `215/215` Lean):**
   - Computes 64 Wagner-Fischer DP rows simultaneously in `u64` vertical/horizontal difference bitvectors (`VP`/`VN`/`HP`/`HN`), using:
     - **Portable `v128_movemask_msb` / `v256_movemask_msb` pure builtins** (specified in [LLP 0011.000 §6 #4](0011.000-laser-v2-core-spec.spec.md#6-c11-codegen-portable-simd--runtime-contract), `0` new `IrStmt`s, `0` lines in `lean/`, SSE2 + NEON + AVX2 + scalar fallback + 4-arm `--eval-trace` parity) for **register-resident Peq** (`0`-table, `0`-`memset` matching when `cols <= 64`);
     - **Long-as-Rows / Short-as-Columns orientation** (keeps horizontal-carry `hc` strictly `O(min(m, n))` space while achieving ~98% 64-bit lane utilization even on short-vs-long pairs);
     - **2-block staggered wavefront ILP** (128 DP rows per pass feeding parallel integer ALUs with half the `hc` traffic);
     - **Two-TU AVX2 + SSE2 runtime CPUID dispatch** (`0` `%ymm` instructions in baseline `.o`, native `vpmovmskb` + `%ymm` in `-mavx2` `.o`).
   - **Beats C by `44.7×`, Rust by `30.5×–31.2×`, Blood's published ratio vs C/Rust by `~24×–35×`, and Oil's 32-lane `wave32` algorithm (C port on the same host) by `3.68×`!**

---

## 2. Context on the Circulating X/Twitter Charts (`[observed]`)

As documented independently by `nearbycoder/oil` (`bench/levenshtein/README.md`) and `Rawframe-Project/dekt` (`research/forge-and-levenshtein-claims.md`, inspected 2026-12-12):
- **Blood (`blood-lang.org` / `anomalyco/blood`):** Posted an X chart showing Blood at `304.9 ms` ahead of Zig (`379.5 ms`), C (`391.5 ms`), and Rust (`399.3 ms`) — i.e. **`~0.764×` Rust / `~0.779×` C** (`~1.28×–1.31×` faster than C/Rust). As of 2026-12-12, `anomalyco/blood` has not released its compiler binary or Levenshtein source publicly (*"the compiler and language docs arrive next week"*), so Blood cannot be executed directly on this host; we therefore compare against both (a) directly measured upstream C, C++, Rust, and Oil's `wave32` algorithm on this exact machine and (b) Blood's published `0.764×` Rust / `0.779×` C ratio.
- **Oil (`nearbycoder/oil`):** Published a reproducible benchmark using 32 packed 2-bit horizontal/vertical differences (`wave32`), achieving `8.14 ms` kernel / `73.76 ms` process on an AMD Ryzen AI Max+ 395 (`~5.2×` faster than Rust `42.59 ms` kernel / `~6.8×` faster than Rust `498.96 ms` process). Translating Oil's exact `wave32` algorithm to Clang `-O3` C on our Ryzen 5 3600 gives **`6.576 ms`** kernel (`8.28×` faster than Rust) / **`51.58 ms`** legacy compute (`10.97×` faster than Rust).

---

## 3. Apples-to-Apples Measurements (`[observed]`, 2026-12-12)

**Host:** AMD Ryzen 5 3600 6-Core (`x86_64`, Linux), Clang 18.1.3, GCC 13.3.0, Rust `1.100.0-nightly` (`-C opt-level=3 -C lto=fat -C codegen-units=1 -C panic=abort`).
**Reproduce:** `bash targets/target_d_levenshtein/bench.sh`

### 3.1 Modern In-Process Kernel (`levenshtein-words.txt`: `72` words, `2,556` unique pairs, `44,238,515` cells, checksum `554324`, `3000 ms` timed + `500 ms` warmup)

| Implementation | Algorithm Class | Lean 4 Certified | Mean (ms) | Min (ms) | Runs | vs. C (`gcc -O3`) | vs. Rust (`-O3` LTO) |
|---|---|---|---:|---:|---:|---:|---:|
| **Laser v2 Myers (Two-TU AVX2)** | Bit-parallel 64b Myers WF + `v256_movemask_msb` | **`282/282` (100%)** | **`1.785`** | **`1.754`** | `1,681` | **`44.7×` faster** | **`30.5×` faster** |
| **Laser v2 Myers (Portable SSE2)** | Bit-parallel 64b Myers WF (`0` AVX2) | **`282/282` (100%)** | **`1.959`** | **`1.938`** | `1,532` | **`40.7×` faster** | **`27.8×` faster** |
| Oil `wave32` (C `-O3` port on same host) | 32-lane 2-bit packed WF | — | `6.576` | — | `100` | `12.1×` faster | `8.28×` faster |
| **Laser v2 Classic WF (4-row tiled)** | Strict classic `O(m*n)` WF (no bit-parallelism) | **`67/67` (100%)** | **`35.476`** | **`35.167`** | `85` | **`2.25×` faster** | **`1.53×` faster** |
| *(Blood published ratio, `[inferred]` scaled to this host)* | *~`0.764×` Rust / `0.779×` C (unverifiable binary)* | *N/A* | *~`41.6–62.1`* | — | — | *`1.28×` faster* | *`1.31×` faster* |
| Rust (`bddicken/languages` `u32`, `-O3` LTO) | Classic 2-row WF | — | `54.428` | `52.985` | `56` | `1.46×` faster | `1.00×` |
| C (`bddicken/languages`, `clang -O3`) | Classic 2-row WF | — | `77.326` | `75.764` | `39` | `1.03×` faster | `0.70×` |
| C (`bddicken/languages`, `gcc -O3`) | Classic 2-row WF | — | `79.720` | `78.100` | `38` | `1.00×` | `0.68×` |

### 3.2 Legacy Whole-Process CLI (`input.txt`: `88` words, `7,656` ordered pairs, `455,965,030` cells, `times: 7656` / `min_distance: 7`, median of 5 fresh processes after warmup)

| Implementation | Algorithm Class | Lean 4 Certified | Median (ms) | Min (ms) | vs. C (`gcc -O3`) | vs. Rust (`-O3` LTO) |
|---|---|---|---:|---:|---:|---:|
| **Laser v2 Myers (Two-TU AVX2)** | Bit-parallel 64b Myers WF + `v256_movemask_msb` | **`282/282` (100%)** | **`18.15`** | **`18.01`** | **`44.7×` faster** | **`31.2×` faster** |
| **Laser v2 Myers (Portable SSE2)** | Bit-parallel 64b Myers WF (`0` AVX2) | **`282/282` (100%)** | **`19.33`** | **`19.00`** | **`42.0×` faster** | **`29.3×` faster** |
| Oil `wave32` (C `-O3` compute on same host) | 32-lane 2-bit packed WF | — | `51.58` | — | `15.7×` faster | `11.0×` faster |
| **Laser v2 Classic WF (4-row tiled)** | Strict classic `O(m*n)` WF (no bit-parallelism) | **`67/67` (100%)** | **`366.27`** | **`364.46`** | **`2.22×` faster** | **`1.55×` faster** |
| *(Blood published ratio, `[inferred]` scaled to this host)* | *~`0.764×` Rust / `0.779×` C (unverifiable binary)* | *N/A* | *~`432–632`* | — | *`1.28×` faster* | *`1.31×` faster* |
| Rust (`bddicken/languages` `u32`, `-O3` LTO) | Classic 2-row WF | — | `565.92` | `559.14` | `1.43×` faster | `1.00×` |
| C++ (`bddicken/languages`, `g++ -O3 -Ofast -march=native`) | Classic 2-row WF | — | `757.92` | `748.51` | `1.07×` faster | `0.75×` |
| C (`bddicken/languages`, `clang -O3`) | Classic 2-row WF | — | `801.40` | `797.98` | `1.01×` faster | `0.71×` |
| C (`bddicken/languages`, `gcc -O3`) | Classic 2-row WF | — | `811.40` | `805.05` | `1.00×` | `0.70×` |

---

## 4. Verification & Soundness Evidence (`[observed]`)

- **Compiler addition (`0` lines in `lean/`):** Added pure typed builtins `v128_movemask_msb(v128) -> u32` (`[0, 65535]`) and `v256_movemask_msb(v256) -> u32` across [`crates/laser-ir/src/builtins.rs`](../crates/laser-ir/src/builtins.rs), [`crates/laser-pilot/src/eval_builtins.rs`](../crates/laser-pilot/src/eval_builtins.rs), [`crates/laser-emit-c/src/rt_h.rs`](../crates/laser-emit-c/src/rt_h.rs) (SSE2 `_mm_movemask_epi8`, AArch64 NEON `bit_weights` + `vaddv_u8`, AVX2 `_mm256_movemask_epi8`, composable `2x v128`, and scalar fallback), [`crates/laser-emit-c/src/emit_stmt.rs`](../crates/laser-emit-c/src/emit_stmt.rs), and [`crates/laser-emit-c/src/builtin_simd_tests.rs`](../crates/laser-emit-c/src/builtin_simd_tests.rs) (exhaustive per-lane parity across Pilot, 4-arm `--eval-trace`, baseline SSE2, `-mavx2`, forced-scalar, ASan/UBSan, and freestanding).
- **100% Lean 4 certification:** `levenshtein_wf.lsr` **`67/67`**, `levenshtein_myers.lsr` **`215/215`**, combined **`282/282` sites, `0` checks emitted, `cutpoints_ok=true`** — bringing the repository total to **`23/23` `.lsr` files (`1,779/1,779` Lean sites, `0` residual checks)**.
- **Exhaustive differential parity + ASan/UBSan/LSan (`targets/target_d_levenshtein` Cargo suite):**
  - `2,556/2,556` exact per-pair parity on `levenshtein-words.txt` (`sum = 554,324`) across Reference, Classic WF, Myers SSE2, and Myers Two-TU AVX2.
  - `7,656/7,656` exact per-pair parity on `input.txt` (`times: 7656`, `min_distance: 7`).
  - `576/576` boundary-length (`0..1025`, covering every cutoff `16/32/64/128/192/256/1024/1025` + `Arena[u32]` fallback) and arbitrary binary-byte (`0x00..0xFF`) parity.
  - ASan + UBSan + LSan (`detect_leaks=1`): `0` errors, `0` leaks.
  - `laser fmt` idempotence + exact `compute_normalized_ir_hash` preservation verified on both Target D `.lsr` files in [`crates/laser-cli/tests/cli_excellence.rs`](../crates/laser-cli/tests/cli_excellence.rs) and [`crates/laser-syntax/src/lib.rs`](../crates/laser-syntax/src/lib.rs).
