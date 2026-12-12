# LLP 0028 — Post-Phase-12 Empirical Reassessment & Phase 13 Options (Projected Witness Cutpoints, Direct-Value ABI for Certified `no_trap` Exports, and `ibex-vm`/`ibex-seam` Remaining SSE2-Only SIMD Cleanup)

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, FFI/ABI, Consumers
**Author:** Antigravity
**Date:** 2026-12-12
**Related:** [LLP 0027.000](0027.000-phase-12-plan.rfc.md), [LLP 0027](0027-post-phase-11-empirical-reassessment-and-phase-12-options.research.md), [LLP 0026.000](0026.000-phase-11-plan.rfc.md), [LLP 0014](0014-ibex3-seam-and-kernel-roadmap.research.md)

---

## 1. Ground-Truth Baseline After Phase 12 (`[observed]` — 2026-12-12)

Both repositories are clean and green on `main`:

- **`ccheever/laser@c7539d32` (`main`):**
  - `lean/` is **100% frozen** (`0` lines touched since Phase 6 `c44ec5d0`).
  - Phase 12 (`LLP 0027.000`) delivered:
    - Shared failure-cleanup C lowering + spilled-`move` double-free fix (`ibc_cfg.c` drops `329 → 66`, `-5.4 KiB` Clang / `-7.9 KiB` GCC `.text`; `ibc_decode.c` drops `96 → 4`, `-2.0 KiB` Clang `.text`).
    - Static-stride typed `ArenaGet`/`ArenaSet`/`ArenaPush` lowering (`0` redundant `laser_arena_slot` calls in `ibc_cfg.c`).
    - Typed pure builtin registry (`crates/laser-ir/src/builtins.rs`: `ctz32`, `ctz64`, 10 `v128_*` ops — `0` new `IrStmt` variants, `0` lines in `lean/`, 3-arm + 4th-arm `--eval-trace` + forced-scalar C11 parity + negative certification test).
    - 7-module A2 (`ibc_upvals.lsr` split + sparse 256-bit `non_any` bitset): **`760/760` Lean (`0` checks emitted)**, in-repo A2 Bucket 1 **`0.716×`** / Bucket 2 **`0.935×`**, real JS corpus `classes_and_iterators` `2.214× → 1.16–1.40×` (`1.673× → 1.211×` 5-module median, `7,631/7,631` exact fuzz parity).
    - Target A4 (`targets/target_a4_vm_simd/laser/vm_simd.lsr`, **`125/125` Lean, `0` checks emitted**) + 3-consumer `--whole-archive` symbol-prefix linking (`ibex_seam_*` + `ibex_bc_*` + `ibex_vm_simd_*`).
- **`expo/ibex@2e2c70a` (`main`, 11 merged Laser PRs, 7/7 CI green):**
  - **3 default-on Laser consumers** linked cleanly in `libibex_standalone_aot_rt.a`:
    1. `ibex-seam` (`default = ["laser-seam"]`, `101/101` Lean)
    2. `ibex-bc` Stage 1 (`default = ["laser-bc-stage1"]`, strictly 3 C files; Verus `verify_core.rs` `285` obligations untouched & authoritative for Stage 2)
    3. `ibex-vm` `is_ascii_simd` (`default = ["laser-vm-simd"]`, `125/125` Lean, **24–33% faster than handwritten AVX2** at `1–64 KiB`, removing 10 handwritten `unsafe` occurrences and 77 LOC from `simd.rs`!)
  - **2 opt-in Laser consumers:** `ibex-bc` Stage 2 (`laser-bc-verify`, `0` deferred gaps) and `ibex-vm` A3 (`laser-arith-dispatch`, `11/11` Lean).

---

## 2. Empirical Bottlenecks & High-Leverage Opportunities for Phase 13

### 2.1 Projected Index-Only Witness Cutpoints (`laser3@94d5d130` + `d9e8494f`) (`[observed]`)

Current per-module `laser verify --lean` timings on clean `main@c7539d32`:

| Module | `elapsed_ms` | `lean_ms` | Lean Sites |
|---|---:|---:|---:|
| `std/utf8.lsr` | `13.1 ms` | `7.2 ms` | `45/45` |
| `ibc_manifest.lsr` | `93.7 ms` | `31.1 ms` | `95/95` |
| `ibc_header.lsr` | `76.0 ms` | `25.6 ms` | `86/86` |
| `ibc_decode.lsr` | `171.6 ms` | `38.2 ms` | `97/97` |
| `ibc_types.lsr` | `20.9 ms` | `10.4 ms` | `139/139` |
| `ibc_cfg.lsr` | `159.8 ms` | `52.5 ms` | `267/267` |
| `ibc_upvals.lsr` | `69.1 ms` | `13.3 ms` | `31/31` |
| `vm_simd.lsr` | `35.8 ms` | `15.7 ms` | `125/125` |

Look at `ibc_decode.lsr` (`171.6 ms`, `38.2 ms` Lean) and `ibc_cfg.lsr` (`159.8 ms`, `52.5 ms` Lean): most of the Rust-side witness construction time (`133 ms` and `107 ms`) AND Lean replay time is spent generating and Farkas-proving cutpoint invariants for **non-index scalar locals** (e.g., `op`, `desc`, `rmask`, `dst_write`, `bid`, `sid`, `_st`) at every `if`/`while`/`switch` join!

In `laser3@94d5d130` + `d9e8494f` (2026-12-12, `0` lines in `lean/`):
- `VarMap` ALREADY packs containers/slices (`len_var`) first and `hot_ints` (locals actually used in bounds indices or length guards) second, followed by remaining named scalar locals (`domain_ops.rs:37–78`)! Recording `index_vars: usize` right after the `hot_ints` loop splits `0..vmap.n()` into `[0..index_vars)` (lengths + indices/guards) and `[index_vars..n)` (non-index scalars).
- `FnWitnessBuilder::serialize_body` tries projecting **only inferred cutpoint facts** (`cut_candidates`) to `0..index_vars` (transfers still run on the full octagon with all original `VarId`s!) for functions with `requires.is_empty() && ensures.is_empty() && index_vars > 0 && index_vars < cut_vars`.
- **Sound fail-closed retry:** If ANY site misses a cert (excluding `ConservativeOp`/`RecursiveOrForwardCall`) OR `needs_full_ranges` is triggered (checked signed `Neg` / unsigned `Div`/`Rem` operand range check, `ForCounted`, `While` with explicit user `invariants`, or calling a callee with `requires:`/`ensures:`), it transparently retries from pristine entry state with `cut_vars = vmap.n()`!
- **Note one important safety check (`[inferred]`):** Check EVERY arithmetic site in `witness.rs` where Lean independently requires operand type-range hyps (`Add`/`Sub`/`Mul` checked arithmetic, signed `Div`/`Rem`, `Cast`, `WrapAdd` wrap certs!) so `needs_full_ranges` never drops a range hyp that Lean's `Checker.lean` requires — AND verify exact `SiteId`-level `CheckMask` identity across all targets (`A1`, `A2`, `A3`, `A4`, `B`, `C`, `std/`, plus `examples/http_head.lsr`)!
- **Zero `lean/` churn** (`~110` lines in `domain_ops.rs` + `witness.rs` + `witness_stmt.rs` + `lean_diag.rs`).

### 2.2 Why `equal_u8_u16_le` Missed Phase 12 Graduation at Short Lengths — Direct-Value Return ABI (`[observed]`)

Phase 12 Step 12.1 revealed two crystal-clear facts on `ibex-vm`:
1. **The 5 AVX2-dominated kernels** (`find_json_special`, `find_byte`, `find_byte2`, `find_u16_le`, `find_u16_line_term_le`) trailed `simd.rs` by `1.16×–2.19×` on Zen 2 purely because 256-bit AVX2 processes 32B/instruction vs 128-bit SSE2's 16B/instruction — **do NOT chase AVX2 multiversioning here.**
2. **The SSE2-only kernels (`equal_u8_u16_le_simd` AND `json_helpers.rs::scan_json_string_ascii`!) have NO AVX2 in `expo/ibex`!**
   - Look at `equal_u8_u16_le` in Phase 12:
     - At `1..64 KiB`, Laser 64B-unrolled `v128` ALREADY matched Rust (`1.015×` at 1 KiB, `0.998×` at 4 KiB, `1.033×` at 16 KiB, `1.048×` at 64 KiB)!
     - Why did it lose by `+4.66 ns` at `16..64 B` (`2.60 ns` Rust vs `7.25 ns` Laser)? Two concrete, observable causes in `vm_simd.o` disassembly (`[observed]`):
       1. **Status-word + `out_ret` pointer ABI overhead (`+1.5–2.1 ns` fixed FFI tax, noted by Fable #2 in Phase 12!):** Every `@export_abi` function — even one proven `certify: no_trap` with zero `fail[E]` and zero `requires:` (`0` checks emitted!) — currently forces `uint32_t fn(..., Ret *out_ret)`, spilling `out_ret` onto the caller's stack, passing an extra pointer register (`%r8`), storing `*out_ret = val`, returning `LASER_OK`, and branching on `LaserError::from_status(st)?` in Rust!
       2. **Two codegen papercuts inside `equal_u8_u16_le` (`[observed]` from `objdump`):**
          - `vm_simd.lsr` checked `if one.len > 0x7FFF_FFFF` + `expected_two = one.len + one.len` + `if (one.len >= 64) && (two_le.len >= 128)` + `while (i <= lim64) && (j <= lim128_two)` (two loop-exit comparisons per iteration + `push %rbx`!) AND Clang emitted `psllw $0xf; psraw $0xf; pmovmskb` (2 wasted shifts!) because `v128_cmpeq_u16_le` + `v128_and` fed `_mm_movemask_epi8` after Clang lost track of lane bit-7 equivalence vs `_mm_movemask_epi8` directly on `pcmpeqw`!
          - Even more importantly: **a direct-value return ABI for total Lean-certified `no_trap` exports** (`Ret ibex_vm_simd_equal_u8_u16_le(LaserSliceU8 one, LaserSliceU8 two_le)` returning `bool` / `uint32_t` / `uint64_t` directly in `%eax`/`%rax`, with ZERO `out_ret` stack slot and ZERO status branch in Rust!) cuts FFI call overhead AND makes Rust wrappers return `bool` / `u32` directly (still checking `u32::try_from` on slice lengths — OR taking `LaserSlice<u8>` directly!).
   - **AND look at `ibex-vm/src/json_helpers.rs:183–293` (`scan_json_string_ascii`):**
     - **This is the ACTUAL hot `JSON.parse` SIMD loop in `ibex-vm`** (called on EVERY JSON string literal in `json.rs:735, 835`!), and it currently has **6 handwritten `unsafe` occurrences** (`110` LOC across `scan_json_string_ascii_sse2` + `scan_json_string_ascii_neon`) — with **ZERO AVX2** AND **ZERO 64B unrolling** (only 16B/iteration, AND its SSE2 loop runs **two** `_mm_cmpgt_epi8` + `_mm_andnot_si128` + `_mm_set1_epi8(-1)` instead of a single `_mm_min_epu8` + `_mm_cmpeq_epi8`!)!
     - Returning `(pos: u32, all_ascii: bool)` packed in a single `u64` (`(pos as u64) | ((all_ascii as u64) << 32)`) — **zero `out_ret` pointer!** — via a 64B-unrolled Laser `v128` kernel (`vm_simd.lsr::scan_json_string_ascii`) can **beat `json_helpers.rs`'s 16B SSE2/NEON loop** on medium/long JSON strings while deleting **6 more handwritten `unsafe` occurrences and ~100 LOC** from `ibex-vm/src/json_helpers.rs`!
     - Wait: check **how short JSON strings behave** (`json.rs:735` parses many short keys/values `4..24` bytes!). Just like `is_ascii_simd`, keeping safe inline Rust for `< 16 B` (or `< 32 B` — measured in spike!) avoids FFI latency on tiny JSON strings while Laser 64B-unrolled `v128` accelerates `>= 32 B` strings!

### 2.3 Dead Duplicate `unsafe` SIMD Code in `ibex-seam/src/lib.rs` (`10` `unsafe`, `137` LOC!) (`[observed]`)

Inspecting `crates/ibex-seam/src/lib.rs:226–362` reveals **completely redundant handwritten `is_ascii_sse2` / `is_ascii_avx2` / `is_ascii_neon` (`10` `unsafe` occurrences, `137` LOC)** that ONLY exist for `--no-default-features` / `#[cfg(test)]`, plus one stale call in `crates/ibex-seam/src/slab.rs:673` (`if !crate::is_ascii_simd_rust(pool)` inside `#[cfg(not(feature = "laser-seam"))]` fallback)!
- Remember: `ibex-seam` ALREADY depends on `ibex-vm` (`crates/ibex-seam/Cargo.toml:16`), and `ibex-vm::simd::is_ascii_simd` is NOW default-on Laser (`default = ["laser-vm-simd"]`, safe SWAR under Miri/`--no-default-features`)!
- Deleting `is_ascii_sse2`, `is_ascii_avx2`, and `is_ascii_neon` from `ibex-seam/src/lib.rs` and replacing `is_ascii_simd_rust` with safe `is_ascii_swar` (or delegating `ibex_seam::is_ascii_simd` to `ibex_vm::simd::is_ascii_simd` / keeping `laser_ascii` under `laser-seam` and safe SWAR under `--no-default-features`) immediately deletes **10 handwritten `unsafe` occurrences and ~110 LOC** from `ibex-seam/src/lib.rs` with **zero performance impact on default builds** (default builds already run `laser-seam`!) and makes `--no-default-features` 100% safe Rust!

### 2.4 What About `ibex-vm` A3 (`laser-arith-dispatch`) Default-On Graduation? (`[observed]`)

Checked Phase 9 Step 9.1 dossier (`LLP 0024.000 §5`):
- `laser-arith-dispatch` (`targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr`, `11/11` Lean, `0` checks emitted) is ALREADY tested in `expo/ibex` CI on BOTH Linux x86_64 (`C ASan + UBSan` `--all-features`) AND **Apple Silicon `macos-arm64`** (running native `fjcvtzs`!).
- On Linux x86_64, it shrunk `ibex_dispatch_enter` by `-1,587 B` (`133,036 -> 131,449 B`), passed 73/73 conformance + 107/107 test262-core + 5/5 real-libs, and scored **`0.960×` geomean (4.0% faster)** across 20 interleaved exec+micro workloads!
- **Why was it held opt-in in Phase 9?** Layout sensitivity on `j1-2shape` (`1.210×`) vs `j1-4shape` (`0.734×`), lack of PGO-vs-PGO numbers, and 18 reverse deps.
- **Reassessment:** Does graduating A3 delete any `unsafe` in Rust? No — `dispatch_arith.inc.c` is C code (which stays in `#else` as long as `--no-default-features` exists, OR if deleted removes C code duplication). Still worth asking the panel whether A3 graduation belongs in Phase 13 or remains opt-in while we focus Phase 13 on real Rust `unsafe` elimination + compiler infrastructure (`witness` projection + direct-return ABI).

---

## 3. Candidate Phase 13 Options Compared

| Deliverable | Scope | `lean/` Churn | Concrete Payoff | Key Risk |
|---|---|---:|---|---|
| **Step 13.0a** | Projected index-only witness cutpoints (`laser3@94d5d130` + `d9e8494f`) | `0` | Cuts `.lsrw` bytes and `laser verify --lean` latency on multi-local verifiers (`ibc_decode`, `ibc_cfg`, `conn_machine`) with automatic fail-closed fallback | Must catch ALL Lean operand-range requirements in `needs_full_ranges` and prove exact `SiteId` `CheckMask` identity across all 16+ targets |
| **Step 13.0b** | Direct-value return ABI (`@export_abi(direct)` or automatic for `certify: no_trap` total no-`fail` no-`requires` exports?) | `0` | Eliminates `out_ret` stack spill + status-word branch on total Lean-certified leaf kernels (`vm_simd`, `ascii_simd`, `std.utf8`), cutting FFI overhead from ~`2 ns` toward ~`0.5–1 ns`! | **Design fork for panel:** Opt-in attribute vs automatic? How does `force_all_checks` (Arm 2 ASan/UBSan) / `audit_deleted_checks` stay sound if a direct-return function cannot return `LASER_TRAP_*`? (Answer: abort/trap handler in Arm 2 or keep dual wrapper / restrict to `0`-check-site or `certify: no_trap` + `__builtin_trap()` under `force_all_checks`!) |
| **Step 13.1** | `ibex-vm` SSE2-only SIMD cleanup (`json_helpers.rs::scan_json_string_ascii` 64B-unrolled `v128` + `simd.rs::equal_u8_u16_le` re-test with direct ABI) + delete redundant `ibex-seam/src/lib.rs` `is_ascii_{sse2,avx2,neon}` (`10` `unsafe`) | `0` | Deletes **10 `unsafe`** in `ibex-seam` immediately + up to **6 `unsafe`** in `json_helpers.rs` (`JSON.parse` hot loop!) + **6 `unsafe`** in `simd.rs::equal_u8_u16_le` (up to **22 more production `unsafe` removed**, `-270` LOC across `ibex-seam` + `ibex-vm`!), gated strictly by paired micro + end-to-end `JSON.parse`/`String` benchmarks | Short-string (`< 32 B`) latency on `JSON.parse` keys/values — MUST benchmark real `JSON.parse` workloads (short keys + long strings) before graduating `scan_json_string_ascii` or `equal_u8_u16_le`! |
| **Option D (Panel Question)** | Graduate `ibex-vm` A3 (`laser-arith-dispatch`) default-on? | `0` | Makes `dispatch_arith_laser.h` default in `ibex-vm` | Zero Rust `unsafe` removed; needs PGO + layout-noise check across 18 reverse deps |

---

## 4. Open Design Questions for the Phase 13 Panel

1. **Step 13.0a (Projected index-only witness cutpoints):** Is porting `laser3@94d5d130` + `d9e8494f`'s `index_vars` projection with fail-closed retry safe and worthwhile on `main` (`0` lines in `lean/`)? Are there any additional `needs_full_ranges` sites in `witness.rs` / `witness_stmt.rs` (e.g., checked `Add`/`Sub`/`Mul`, signed `Div`/`Rem`, `WrapAdd`, `Cast`, `SwitchInt`, `ArenaGet`) that `94d5d130` missed?
2. **Step 13.0b (Direct-value return ABI for total `no_trap` exports):**
   - Should a direct-return C ABI (`Ret fn(...)` returning `bool`/`u32`/`u64` directly in registers instead of `uint32_t fn(..., Ret *out_ret)`) be:
     - **(a) An explicit opt-in export mode** (e.g., `@export_abi` keeping `uint32_t` status-code ABI unchanged for backwards compatibility, plus an explicit direct entry point or `@export_direct` / `direct_abi` attribute strictly gated by `Lean-certified 0 checks emitted && fail.is_none() && requires.is_empty() && Scalar/small-Copy return`), **OR**
     - **(b) Automatic on `@export_abi` whenever `certify: no_trap` + no `fail` + no `requires`**, **OR**
     - **(c) Skip direct-value ABI completely in Phase 13** (keep the uniform `uint32_t` status-code ABI everywhere because `1–2 ns` is already hidden behind the `< 32 B` safe Rust SWAR threshold, and avoid splitting Laser's C ABI into two conventions!)?
   - Crucially: if direct-return ABI IS added, how should Arm 2 (`force_all_checks` / `audit_deleted_checks`) behave when a direct-return function has no status return code?
3. **Step 13.1 (`scan_json_string_ascii` + `equal_u8_u16_le` + `ibex-seam` dedup):**
   - Is migrating `ibex-vm/src/json_helpers.rs::scan_json_string_ascii` (the real `JSON.parse` hot loop, SSE2/NEON-only, `6` `unsafe` blocks, returning packed `u64 = pos | (all_ascii << 32)`) + re-evaluating `equal_u8_u16_le` + deleting the 10 dead handwritten `is_ascii_{sse2,avx2,neon}` `unsafe` blocks in `ibex-seam/src/lib.rs` the highest-leverage consumer work for Phase 13?
   - For `scan_json_string_ascii` in Laser `vm_simd.lsr`, do we need any new `v128` builtin (e.g., `v128_movemask_u8(v) -> u32` so SSE2 checks `(himask & ((1 << tz) - 1)) == 0` in 2 instructions instead of a scalar `0..tz` byte loop, OR is the existing 10-builtin set + `for k in 0..tz` on the cold match exit already fast enough on both SSE2 and NEON — note NEON in `json_helpers.rs:277` ALREADY uses a `0..tz` loop on the cold exit!)?
4. **Direction check (`ibex-vm` A3 `laser-arith-dispatch` & broader roadmap):** Should `laser-arith-dispatch` stay opt-in in Phase 13 (recommended unless PGO-vs-PGO is run), and is there any higher-value Phase 13 target we are overlooking across `laser` or `expo/ibex`?
