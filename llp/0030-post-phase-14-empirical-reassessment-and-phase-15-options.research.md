# LLP 0030 — Post-Phase-14 Empirical Reassessment and Phase 15 Options

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Runtime, Ibex3
**Author:** Charlie Cheever (with Antigravity)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0027.000](0027.000-phase-12-plan.rfc.md), [LLP 0028.000](0028.000-phase-13-plan.rfc.md), [LLP 0029](0029-post-phase-13-empirical-reassessment-and-phase-14-options.research.md), [LLP 0029.000](0029.000-phase-14-plan.rfc.md)

---

## 1. Where Things Stand After Phase 14 (`[observed]`)

As of 2026-12-12 (`ccheever/laser@c24467d2`, `expo/ibex@0875819`), Laser v2 has shipped **13 squash-merged PRs on `expo/ibex`**, **7/7 CI green**, with **`lean/` 100% frozen (`0` lines touched since Phase 6)** and Verus `crates/ibex-bc/src/verify_core.rs` (`285` obligations) **100% untouched & authoritative**:

1. **Default-on production Laser consumers (`3` of `3` active consumers):**
   - `ibex-seam` (`default = ["laser-seam"]`): `101/101` Lean, `0` checks emitted, `-9` `unsafe` / `-136` LOC deleted in Phase 13.
   - `ibex-bc` Stage 1 (`default = ["laser-bc-stage1"]`): strictly 3 C files (`std.utf8.c`, `ibc_manifest.c`, `ibc_header.c`), `226/226` Lean, `0` checks emitted.
   - `ibex-vm` A4 (`default = ["laser-vm-simd"]`): `vm_simd.c` (`147/147` Lean, `0` checks emitted), graduated `is_ascii_simd` (Phase 12, `-10` `unsafe`) and `json_helpers::scan_json_string_ascii` (Phase 13, `-6` `unsafe`). Total net production `unsafe` removed so far: **`-25` occurrences**.
2. **Opt-in consumers & closed questions:**
   - `ibex-bc` Stage 2 (`laser-bc-verify`): Phase 14 pushed Stage 2b to **`0.941×–0.947×` Rust** combined (`classes_and_iterators` `1.039×–1.048×`, `743/743` Lean, `0` checks emitted, `7,631/7,631` exact parity). Remains opt-in under the human's Verus-authority policy.
   - `ibex-vm` A3 (`laser-arith-dispatch`): Phase 14's controlled Clang 18 + Rust 1.99.1 PGO-vs-PGO dossier settled this permanently (**honest hold**: PGO A/B `1.0148×`, `j4-schema` `1.2094×`, `m-loop` `1.1145×`, held-out 14-lib `real-corpus.mjs` `1.0516×`).

---

## 2. Where the Largest Real `unsafe` & Technical Debt Remain (`[observed]`)

A direct audit of `ccheever/laser@c24467d2` and `expo/ibex@0875819` reveals **one clear, high-leverage production `unsafe` target** plus **one approaching `caps` cliff** in `laser-verify`:

### 2.1 The Biggest Untouched `unsafe` Surface in `expo/ibex`: `ibex-vm/src/simd.rs` (`58` of `63` prod `unsafe`!) (`[observed]`)

Counting every `unsafe` occurrence in `crates/ibex-vm/src/simd.rs` (`1,383` total LOC, `1,083` prod LOC):

| Function Family in `ibex-vm/src/simd.rs` | Prod `unsafe` | Handwritten ISA Backends | Current Status |
|---|---:|---|---|
| **`find_json_special`** | `10` | `x86::sse2` + `x86::avx2` + `neon` | Held in Phase 12 (v128 `1.73×–1.84×` slower than AVX2) |
| **`find_byte_simd`** | `9` | `x86::sse2` + `x86::avx2` + `neon` | Held in Phase 12 (v128 `1.19×–1.50×` slower than AVX2) |
| **`find_byte2_simd`** | `9` | `x86::sse2` + `x86::avx2` + `neon` | Held in Phase 12 (v128 `1.58×–1.72×` slower than AVX2) |
| **`find_u16_simd` + `find_u16_le_bytes_simd`** | `12` | `x86::sse2` + `x86::avx2` + `neon` | Held in Phase 12 (v128 `1.19×–1.24×` slower than AVX2) |
| **`find_u16_line_term_le_bytes_simd`** | `9` | `x86::sse2` + `x86::avx2` + `neon` | Held in Phase 12 (v128 `2.12×–2.23×` slower than AVX2) |
| **`first_nonzero_u8` / `first_nonzero_u16` (NEON helpers)** | `4` | `neon` | Dead once the 5 search kernels above graduate! |
| **`equal_u8_u16_le_simd`** | `6` | `x86::sse2` + `neon` | Held in Phase 13 (`1.018×` at `1–64 KiB`, `+3.5–4.4 ns` FFI at `16–64 B`) |
| **`to_int32` (`fjcvtzs` inline asm)** | `4` | `aarch64 jsconv` | Permanently retained (single hardware instruction) |
| **TOTAL (the 5 AVX2 search families + NEON helpers)** | **`53` gross / `-52` net** | **(~500+ LOC of handwritten intrinsics)** | **Unlocked ONLY by 256-bit AVX2 codegen + runtime dispatch (`find_u16_simd` retains 1 audited `from_raw_parts` byte-view cast)!** |

**Why Phase 12's `v128` kernels could NOT beat AVX2 (`[observed]` today on Zen 2):**
1. Compiling `targets/target_a4_vm_simd/generated/vm_simd.c` with `clang -O3 -mavx2` or `gcc -O3 -mavx2` emits **`0` `%ymm` instructions** (`697` / `765` `%xmm` refs) — C compilers NEVER auto-widen explicit `_mm_*` 128-bit SSE2 intrinsics to 256-bit AVX2!
2. Fresh baseline on this machine (`cargo test --release -p ibex-vm --test laser_vm_simd_spike bench_step_121_avx2_vs_laser_v128_spike -- --ignored`):
   - `find_json_special` (no-match): `1 KiB` `1.742×`, `4 KiB` `1.732×`, `64 KiB` `1.838×` (mid-match: `1.810×–1.817×`)
   - `find_byte`: `1 KiB` `1.503×`, `4 KiB` `1.188×`, `64 KiB` `1.236×`
   - `find_byte2`: `1 KiB` `1.616×`, `4 KiB` `1.583×`, `64 KiB` `1.720×`
   - `find_u16_le`: `1 KiB` `1.241×`, `4 KiB` `1.187×`, `64 KiB` `1.218×`
   - `find_u16_line_term_le`: `1 KiB` `2.121×`, `4 KiB` `2.123×`, `64 KiB` `2.234×`
3. Meanwhile, a direct probe on BOTH `clang 18.1.3` and `gcc 13.3.0` (`-std=c11 -O3 -Wall -Wextra -Wshadow -Wundef`, **NO global `-mavx2` flag!**) confirmed:
   - Functions annotated with `__attribute__((target("avx2")))` compile cleanly alongside baseline SSE2 code in the **same TU**, emit true 256-bit `%ymm` `vpcmpeqb`/`vpmovmskb` instructions + `vzeroupper`, and keep baseline x86-64 binaries 100% portable to non-AVX2 CPUs!
   - Portable C11 CPUID + `xgetbv` AVX2 detection (`OSXSAVE` + `AVX` + `XCR0[2:1] == 0b11` + `CPUID.7.0.EBX[5]`) also compiles cleanly under both Clang and GCC with `-std=c11 -Wall -Wextra`.

### 2.2 Clean Architecture Fork for Portable `v256` + Runtime AVX2 Multiversioning (`0` Lines in `lean/`!) (`[inferred]`)

How should Laser v2 support 256-bit SIMD + safe runtime AVX2 dispatch **without touching `lean/`**, **without breaking non-AVX2 x86-64 / macOS arm64 / Linux arm64 / Wasm**, and **without duplicating 5 kernels by hand**?

Inspecting `vm_simd.lsr` and `crates/laser-verify/src/witness_stmt.rs:250` shows **two distinct design options** worth putting directly to the blind panel:

| Design Option | How It Works | `lean/` Delta | Pros | Cons / Risks |
|---|---|---:|---|---|
| **Option A — Portable `v256` Type + 9 Pure Builtins + Automatic Dual-Compile AVX2 Multiversioning in `laser-emit-c`** | Add `v256` (`Ty::V256U8`, 32-byte value), generalized `SimdLoadU { width: 16 | 32 }` (`(chk sid idx 32 lv false)` — `Checker.lean` ALREADY supports arbitrary `width: Nat`!), and 9 typed pure builtins (`v256_splat_u8`, `v256_splat_u16_le`, `v256_or`, `v256_and`, `v256_cmpeq_u8`, `v256_cmpeq_u16_le`, `v256_le_u8`, `v256_all_ascii`, `v256_first_msb_u8` — `0` new Lean nodes!). In `laser-emit-c`, when a function uses `v256`: on x86-64 (GCC/Clang without global `-mavx2`), emit ONE `static` baseline SSE2 (2×`__m128i`) implementation AND ONE `static __attribute__((target("avx2")))` true `__m256i` implementation, plus a cached-atomic CPUID dispatcher. | **`0` lines!** | Single `.c` file for C callers. | **Rejected by panel:** GCC `always_inline` + `target("avx2")` hard compile errors, `-Wpsabi` warnings, dual `LaserV256`/`LaserV256Avx2` type-mode complexity, and C CPUID/atomic code duplicated into all 3 consumers (`ibex-seam`, `ibex-bc`, `ibex-vm`). |
| **Option B (Adopted Hybrid) — Same `v256` Type + 9 Builtins, Two-TU `#if defined(__AVX2__)` + Rust `is_x86_feature_detected!("avx2")` Dispatch** | Same `v256` type & Lean proof (`0` lines in `lean/`). Define `LaserV256` in `rt_h.rs` purely by `#if defined(__AVX2__)` (native `__m256i`) else composable `2×LaserV128` (SSE2 / NEON / scalar). Run `laserc` once with `--symbol-prefix ibex_vm_simd_` (baseline) and once with `--symbol-prefix ibex_vm_simd_avx2_` (compiled with `-mavx2` / `/arch:AVX2` ONLY on `x86_64` in `ibex-vm/build.rs`), dispatching once per call in `ibex-vm/src/simd.rs` via audited `std::arch::is_x86_feature_detected!("avx2")` (private `laser_vm_simd_avx2` module!). | **`0` lines!** | **Zero** C CPUID/xgetbv/atomic code in `laser_rt.h`, **zero** emitter multiversioning complexity, **zero** GCC `always_inline`/`-Wpsabi` traps, works on Clang + GCC + musl + MSVC + macOS/Linux arm64 + wasm32, and lets `objdump` verify `0` VEX/`%ymm` instructions across the entire baseline `vm_simd.o`! | Adds one x86-64-only generated C file (`vm_simd_avx2.c`) in `ibex-vm` (zero extra arm64 build work). |
| **Option C — Keep `v128` Only, No `v256`; Work on Compiler Cleanups Only (`witness_stmt.rs` split, `http1_parse.lsr`, `laser3` commits)** | Split `witness_stmt.rs` (`1,398 -> ~750` LOC), port `laser3@c129fc45` `http1_parse.lsr` header-matching speedup, and stop pursuing `ibex-vm/src/simd.rs`. | **`0` lines!** | Low risk, zero new IR/runtime surface. | Leaves **53 removable prod `unsafe` occurrences** (nearly the ENTIRE remaining pure-kernel SIMD `unsafe` in `expo/ibex`!) permanently stranded in `ibex-vm/src/simd.rs`! |

### 2.3 Secondary Hygiene & Polish Items (`[observed]`)
1. **`crates/laser-verify/src/witness_stmt.rs` = `1,398` LOC (`102` lines under the `1,500`-LOC cap):**
   - Next file closest to the cap (Fable explicitly flagged this in Phase 14 Rec #7).
   - Splitting loop & call witness lowering (`ForCounted`, `While`, `Call`, `compute_for_head_oct`, `compute_while_head_oct` — lines `641–1139` & `1348–1398`, `~550` LOC) cleanly into `crates/laser-verify/src/witness_ctrl.rs` drops `witness_stmt.rs` from `1,398` LOC to **`~850` LOC**, giving ample headroom for `V256LoadU` and future phases!
2. **Note on `ibex-vm/src/simd.rs` short-string FFI crossover (`[observed]`):**
   - Look at `simd.rs` dispatch:
     - On `x86_64`, `find_json_special`, `find_byte_simd`, `find_byte2_simd` ALREADY branch on `len >= 32 && is_x86_feature_detected!("avx2")` (and `< 16` runs inline safe SWAR!).
     - Wait: for `16..31 B`, incumbent Rust calls inline SSE2 (`~2.5–3.5 ns`), whereas a Laser C FFI call pays `+1.5–2.0 ns` call overhead!
     - What about `ibex-vm/src/simd.rs` safe SWAR for `< 32 B` (`16..31 B`)? Wait: `find_byte_swar` / `find_byte2_swar` / `find_json_special_swar` / `find_u16_swar` ALREADY exist in `simd.rs` (0 `unsafe`!) and run 2–3 iterations of `u64` SWAR for `16..31 B` (let's measure `16..31 B` safe SWAR vs SSE2 vs Laser `v256`!).
     - Even more importantly: for `find_json_special`, `find_byte`, `find_byte2`, `find_u16_le`, `find_u16_line_term_le` at `>= 32 B` (the entire AVX2 tier!), a **32B-first + 128B-unrolled `v256` kernel** checks the first 32 B immediately (matching incumbent AVX2 on early matches!) and then screams at **128 B / branch** (4×`v256`, beating incumbent un-unrolled 32 B AVX2 on medium & long buffers!).
3. **Note on `ibex-vm` `equal_u8_u16_le_simd` (`6` prod `unsafe`):**
   - Could a `v256` version of `equal_u8_u16_le` (loading `16` Latin-1 bytes + `v256_zext_u8_u16` (`_mm256_cvtepu8_epi16`) + 32-byte `v256_load_u` of `two_le` -> **1 compare per 16 chars instead of 2**!) ALSO beat incumbent SSE2-only `equal_u8_u16_le_sse2` at `>= 32` chars (`>= 16` chars)? Worth noting as an optional bonus (only 1 extra pure builtin `v256_zext_u8_u16(v128) -> v256`), though the primary prize is the **53 `unsafe`** across the 5 search families!
4. **Recent `laser3` commits (`7fd5f2c2`, `f38f870d`, `cc650521`):**
   - All 3 are specific to `laser3`'s resident worker/daemon architecture (`crates/laser-sunfish/src/worker/*`, `emit/units.rs`), not applicable to `main`'s compiler. `c129fc45`'s `http1_parse.lsr` `header_eq_ci` speedup remains a tiny optional follow-up, not a Phase 15 driver.

---

## 3. Open Questions for the Blind Panel

1. **Direction (Phase 15):** Is **Step 15.0** (`witness_stmt.rs` -> `witness_ctrl.rs` split) + **Step 15.1** (portable `v256` + AVX2 multiversioning in Laser with `0` lines in `lean/`, targeting the 5 held AVX2 search kernels in `ibex-vm/src/simd.rs` to eliminate up to **53 prod `unsafe` occurrences and ~500 LOC**!) the highest-leverage Phase 15?
2. **Option A (in-C multiversioning inside `laser-emit-c` + `rt_h.rs`) vs Option B (separate `-mavx2` TU / Rust-side `is_x86_feature_detected!("avx2")` dispatch):**
   - Which dispatch architecture is cleaner, safer, and more maintainable across **Linux x86_64 (Clang + GCC + musl + ASan/UBSan + libFuzzer), macOS arm64, Linux arm64, Windows/MSVC, and `wasm32`**?
   - Specifically: under Option A (`__attribute__((target("avx2")))` inside one `.c` file), what subtle Clang/GCC codegen, inlining, `vzeroupper`, `LASER_FREESTANDING`, or `cpuid`/`xgetbv` portability traps exist? Under Option B (or a hybrid where `laserc` emits `vm_simd.c` + optional `--emit-avx2` or `#ifdef LASER_TARGET_AVX2`), is Rust-side `is_x86_feature_detected!("avx2")` cleaner or worse?
3. **Exact `v256` Type & Builtin Surface (`0` lines in `lean/`):**
   - Is adding `Ty::V256U8` + `IrStmt::V256LoadU` (emitting `(chk sid idx 32 lv false)` — `0` lines in `lean/`!) + pure typed builtins in `builtins.rs` (`v256_splat_u8`, `v256_splat_u16_le`, `v256_or`, `v256_and`, `v256_cmpeq_u8`, `v256_cmpeq_u16_le`, `v256_le_u8`, `v256_all_ascii`, `v256_first_msb_u8` with `int_bounds: Some((0, 32))`) the exact minimal surface?
   - Should `v256_or` and `v256_all_ascii` be pure `BuiltinCall`s (zero new `IrStmt` variants beyond `V256LoadU`!), unlike legacy `V128Or`/`V128AllAscii`?
   - On `AArch64` NEON, `LaserV256 = { uint8x16_t lo, hi; }` processes 32 bytes per step naturally (2×NEON). Is `v256_first_msb_u8` on `{lo, hi}` (`lo` first via `vmaxvq_u8(lo) >= 0x80 ? first_msb(lo) : 16 + first_msb(hi)`) fast and exact on NEON?
4. **Short-String Crossover (`16..31 B`) & Graduation Gate for the 5 `simd.rs` Kernels:**
   - Look closely at `16..31 B`: on `x86_64`, `find_json_special`, `find_byte_simd`, `find_byte2_simd`, `find_u16_simd`, `find_u16_le_bytes_simd`, `find_u16_line_term_le_bytes_simd` currently run inline SSE2 at `16..31 B` (`~2.5–4.5 ns`), and AVX2 at `>= 32 B`.
   - If we graduate a kernel default-on and DELETE both `x86::*_avx2`, `x86::*_sse2`, AND `neon::*_neon`, then `16..31 B` will run either (i) safe inline Rust SWAR (`< 32 B`) or (ii) Laser `v256` (which has a `16 B` `v128` tail path inside C).
   - What exact **both-ISA graduation gate** (including `16..31 B` short strings, `32..63 B` AVX2 threshold, early-match & no-match across `32 B..64 KiB`, AND end-to-end `ibex-vm` `JSON.stringify` / `String.indexOf` / `RegExp` / `JSON.parse` workloads!) should govern graduating each of the 5 families individually? And should `equal_u8_u16_le` be included or deferred?
