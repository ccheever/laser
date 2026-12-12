# LLP 0027 — Post-Phase-11 Empirical Reassessment & Phase 12 Options (`laser3@051f9163` Shared Error Cleanup, A2 Sparse `non_any` Bitsets, and `ibex-vm/src/simd.rs` `v128` Benchmark Spike)

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Standard Library, Consumers
**Author:** Antigravity
**Date:** 2026-12-12
**Related:** [LLP 0026.000](0026.000-phase-11-plan.rfc.md), [LLP 0026](0026-post-phase-10-empirical-reassessment-and-phase-11-options.research.md), [LLP 0025.000](0025.000-phase-10-multi-consumer-packaging-and-ibex-bc-stage1.rfc.md), [LLP 0014](0014-ibex3-seam-and-kernel-roadmap.research.md)

---

## 1. Ground-Truth Baseline After Phase 11 (`[observed]` — 2026-12-12)

Both repositories are clean and green on `main`:

- **`ccheever/laser@45511eae` (`main`):**
  - `lean/` is **100% frozen** (`0` lines touched since Phase 6 `c44ec5d0`).
  - Phase 11 (`LLP 0026.000`) shipped:
    - **Step 11.0 (`ae48a751`):** Redundant pairwise octagon-candidate pruning (`-17.4%` `.lsrw` bytes) + race-free parallel `--lean` Sunfish builds (`AtomicU64` + `create_new` staging, atomic `publish_trace`, post-join protected LRU eviction; Target A2 cold `1,626.3 -> 507.0 ms` = **`3.21×`**, warm `527.2 -> 162.5 ms` = **`3.24×`**).
    - **Step 11.1 (`1621d4b0`):** Complete `9.2b` `UpvalDemands` SCC fixpoint + `inst.closure_uninit` across 6 A2 modules (`std.utf8`, `ibc_manifest`, `ibc_header`, `ibc_decode`, `ibc_types`, `ibc_cfg`) at **`739/739` (100.0%) Lean-certified, `0` checks emitted**.
- **`expo/ibex@f74cdf6` (`main`, 10 merged Laser PRs, 7/7 CI green):**
  - Default-on Laser consumers: `ibex-seam` (`default = ["laser-seam"]`, `95/95` Lean) and `ibex-bc` Stage 1 (`default = ["laser-bc-stage1"]`, strictly 3 C files: `std.utf8.c`, `ibc_manifest.c`, `ibc_header.c`).
  - Opt-in Laser consumers: `ibex-bc` Stage 2 (`laser-bc-verify`, **`0` deferred gaps**: `58/58` Step 8.2 parity, `10/10` adversarial `9.2b` tests + `10,000`-case closure-graph fuzz with `7,631/7,631` exact `VerifyError.kind` matches, `17/17` real compiled JS functions `BothAccept`; Verus `verify_core.rs` `285` obligations untouched & authoritative) and `ibex-vm` A3 (`laser-arith-dispatch`, `11/11` Lean).

---

## 2. Three Concrete Empirical Opportunities

### 2.1 Codegen Bloat in Error-Heavy Arena Functions (`laser3@051f9163`) (`[observed]`)

Counting `laser_arena_drop` occurrences in the generated A2 C sources currently committed in `expo/ibex/crates/ibex-bc/src/laser/` reveals massive duplicated failure cleanup:

| Generated C File | Lines | `laser_arena_drop` Calls | `goto _laser_trap` |
|---|---:|---:|---:|
| `ibc_cfg.c` | `3,881` | **`329`** | `0` |
| `ibc_decode.c` | `1,608` | **`96`** | `0` |
| `ibc_types.c` | `1,907` | `0` | `0` |
| `ibc_manifest.c` | `1,318` | `0` | `0` |
| `ibc_header.c` | `1,162` | `0` | `0` |
| `std.utf8.c` | `360` | `0` | `0` |

Every `try` call error check (`IrStmt::Call`, `IrStmt::BuiltinCall`) and every explicit `fail` (`IrStmt::DropLocal*` followed by `IrStmt::Fail`) currently expands inline `laser_arena_drop(&l_k)` sequences before `return _st_N;` / `return LASER_FAIL + v;`. In `analyze_fn_types_92b`, 9 live `Arena` locals are dropped inline at dozens of error exits (`329` inline drop calls in `ibc_cfg.c` alone!).

In reference repo `/home/ccheever/projects/laser3`, commit `051f9163` (*"Share Laser failure cleanup and bound repeated leaf loop inlining"*, 2026-12-12) solves this cleanly in ~65 lines of `crates/laser-emit-c/src/{emit,emit_stmt}.rs` plus a 132-line Pilot-vs-C ASan/UBSan test (`crates/laser-emit-c/src/cleanup_tests.rs`):

- Adds `error_cleanups: BTreeMap<Vec<LocalId>, usize>` to `CEmitter` (reset per function in `emit_fn`).
- Adds `emit_error_return(&mut self, drops: &[LocalId], code: impl Display, pad: &str)`: if `drops.is_empty()` emits `return {code};`, otherwise deduplicates `drops.to_vec()` into a label `_laser_error_{label}` and emits `_error_code = {code}; goto _laser_error_{label};`.
- Factors `IrStmt::Call` and `IrStmt::BuiltinCall` (`__modcall_*`) error paths through `emit_call_error(st, on_err_drops, &pad)` — and on `main` we should ALSO factor the `requires:` call-site contract-trap failure path (`emit_stmt.rs:727, 812`) cleanly (or verify whether `emit_error_return(on_err_drops, trap, ...)` applies identically under `force_all_checks` / `audit_deleted_checks`!).
- Buffers contiguous `IrStmt::DropLocal` runs in `emit_stmts` ONLY when `stmts.peek()` is `DropLocal | Fail`; if immediately followed by `IrStmt::Fail`, routes through `emit_error_return(&drops, ...)`, otherwise flushes inline drops unchanged (preserving exact drop order for returns, moves, loop breaks, and scope exits!).
- Emits `uint32_t _error_code = LASER_OK;` ONLY if `!self.error_cleanups.is_empty()` (zero `-Wunused-variable`), and emits `_laser_error_{label}:` blocks at function end.
- **Zero lines in `lean/`** (pure C lowering; IR, Pilot, and Lean witnesses are untouched).
- **Important nuance vs `laser3@051f9163`:** We do **NOT** port `laser3`'s `crates/laser-sunfish/src/worker/roots.rs` daemon changes (already out of scope per `LLP 0026.000 §2`), and we must check one subtle detail in `emit_stmt.rs`: `self.error_cleanups` must be cleared at the start of every `emit_fn` (and `collect_read_locals_stmts` already marks `on_err_drops` locals as read, while `DropLocal` locals must also be in `read_locals` — verified: `DropLocal` locals are containers initialized by `ArenaNew`/`PoolNew`). Also note `BTreeMap` iteration order is deterministic by `Vec<LocalId>` (sorted), OR we can store `Vec<(Vec<LocalId>, usize)>` / emit sorted by `label` (`0, 1, 2, ...`) so generated C labels appear in clean ascending `_laser_error_0:`, `_laser_error_1:` order!

### 2.2 Stage 2b Real-Corpus Performance Gap: Dense Scan & Generic Arena Slot Overhead (`[observed]` / `[inferred]`)

Re-running `laser_a2_real_corpus.rs` (`500×` paired release timing on all `17/17` real compiled JS functions on clean `expo/ibex@f74cdf6`; note the test runs one per-module `500×` loop and a separate combined 5-module `500×` loop, explaining minor CPU-boost variance between the sum of individual loops and the combined loop) gives the exact reconciled baseline (`[observed]`):

| Real Compiled JS Module | Fns | Rust (ms) | Laser (ms) | Ratio | Candidate Bottleneck (`[inferred]`) |
|---|---:|---:|---:|---:|---|
| `templates_and_rle_arrays` | `2` | `0.38` | `0.34` | **`0.898×`** | Already faster |
| `nested_closures_by_value_and_cell` | `5` | `1.65` | `1.70` | `1.031×` | Near parity |
| `try_catch_and_switch` | `2` | `0.64` | `0.74` | `1.155×` | Multi-block CFG + generic `laser_arena_slot` |
| `schema_validator` | `3` | `0.92` | `1.19` | `1.287×` | Multi-block CFG dense scan + generic `laser_arena_slot` |
| `classes_and_iterators` | `5` | `5.72` | `12.67` | `2.214×` | `fn 0` (`112B, 7 regs`) + `fn 4` (`217B, 22 regs, has_exc=true`) |
| **Sum of per-module loops** | `17` | `9.31` | `16.64` | `1.787×` | |
| **Separate combined 5-module loop** | `17` | `9.99` | `16.70` | `1.673×` | |

**Two observed code-level mismatches (whose relative runtime shares will be measured separately in Step 12.0 — `[inferred]`):**
1. **Dense `num_regs` scan (`ibc_cfg.lsr:349–386, 409–415`) vs Rust sparse `non_any: [u64; 4]` bitset (`verify_types.rs:222–251, 308–339`):**
   - On `for..of` with `try/catch` (`classes_and_iterators` `fn 4`, `22` regs), nearly every instruction inside `try` invokes `propagate_exc_edges -> join_into_leader`, scanning all `22` registers instead of only `0–2` non-`Any` registers.
2. **Redundant bounds/stride overhead in `ArenaGet`/`ArenaSet` C lowering (`emit_stmt.rs:402–453` + `rt_h.rs:587–597`):**
   - Even when Lean proves `idx < arena.len` and deletes the check (`unchecked == true`), non-`u8`/non-`u32` `ArenaGet` (e.g., 8-byte `RegSlot`, 32-byte `Mask256`) and ALL `ArenaSet` sites call `laser_arena_slot_const` / `laser_arena_slot`, which redundantly re-checks `if (idx >= a->len) return NULL;` and recomputes `laser_arena_stride(a->desc)` at runtime on every access. Since `sizeof({ety})` is statically known at C emit time (and C guarantees `sizeof(T)` is a multiple of `_Alignof(T)`), direct `laser_arena_buf_const(a) + (size_t)(idx) * sizeof({ety})` eliminates both on every typed `Arena[T]` consumer!
3. **Additional structural overhead (`[observed]`):** `ibc_cfg.lsr` is at `1,475` LOC (25 below the `1,500`-LOC cap) and allocates fresh per-function `Arena`s + re-decodes bytecode per visit (vs Rust's reused `AnalyzeScratch` + single-pass `DecodedFunction`). Splitting SCC orchestration into `ibc_upvals.lsr` keeps all 7 A2 modules `< 1,200` LOC and lets us measure cleanup, typed `ArenaGet`/`ArenaSet`, and sparse `non_any` independently!

### 2.3 Real `unsafe` Hotspot in `expo/ibex`: `crates/ibex-vm/src/simd.rs` (`1,460` LOC, **`78` `unsafe` blocks**) (`[observed]`)

Surveying all `unsafe`-heavy modules in `expo/ibex`:

| Crate / File | LOC | `unsafe` Count | Notes |
|---|---:|---:|---|
| `ibex-vm/src/simd.rs` | `1,460` | **`78`** | Pure byte/UTF-16 slice scanning leaf kernels (NO GC pointers, NO VM state, NO `extern` callbacks!) |
| `ibex-seam/src/c_leaf.rs` | `924` | `27` | Dynamic C ABI trampolines + GC rooting (cannot replace with pure slice kernel) |
| `ibex-vm/src/ept.rs` | `649` | `27` | External pointer table + GC sweep |
| `ibex-vm/src/json_helpers.rs` | `561` | `11` | Pointer-walking JSON escape helpers (call `simd::find_json_special`) |
| `ibex-vm/src/json.rs` | `1,034` | `6` | Recursive JSON parser + GC heap allocation |

**Exact breakdown of `ibex-vm/src/simd.rs` (`78` `unsafe` occurrences):**
- `mod x86` (SSE2 + AVX2): **`26` `unsafe`**
- `mod neon` (AArch64 NEON): **`18` `unsafe`**
- Public SIMD dispatch wrappers: **`23` `unsafe`**
- `to_int32` / `FEAT_JSCVT` inline asm: `4` `unsafe` (NOT a byte-SIMD kernel; keep untouched in Rust!)
- `mod tests`: `7` `unsafe` (direct `x86::*_sse2` unit tests)
- **Total SIMD byte/u16 kernel `unsafe` surface:** **`67` production `unsafe` blocks** (plus `7` test `unsafe` calls = `74` of `78`) across **8 public functions**:
  1. `find_json_special(bytes: &[u8]) -> usize` — `< 0x20 || b'"' || b'\\'` (used by `json.rs`, `json_helpers.rs`)
  2. `is_ascii_simd(bytes: &[u8]) -> bool` — no byte `>= 0x80` (used by `string.rs`, `json_stringify.rs`, `json_stringify_obj.rs`, `subsystems_init.rs`)
  3. `find_byte_simd(haystack: &[u8], needle: u8) -> Option<usize>` — memchr (used by `string.rs`, `iter_ops_aux.rs`, `regexp_fast.rs`, `regexp_exec_fast.rs`)
  4. `find_byte2_simd(haystack: &[u8], b1: u8, b2: u8) -> Option<usize>` — 2-byte memchr (used by `regexp_exec_fast.rs`)
  5. `find_u16_simd(haystack: &[u16], needle: u16) -> Option<usize>` — 16-bit code-unit search (used by `string.rs`)
  6. `find_u16_le_bytes_simd(bytes: &[u8], needle: u16) -> Option<usize>` — unaligned UTF-16LE search (used by `string.rs`, `regexp_fast.rs`, `regexp_exec_fast.rs`)
  7. `find_u16_line_term_le_bytes_simd(bytes: &[u8]) -> Option<usize>` — `0x000A | 0x000D | 0x2028 | 0x2029` (used by `regexp_exec_fast.rs`)
  8. `equal_u8_u16_le_simd(one: &[u8], two_le: &[u8]) -> bool` — Latin-1 vs UTF-16LE equality (SSE2 + NEON + scalar — **NO AVX2** in `simd.rs`!; used by `string.rs`, `string_ops.rs`)

**Why `v128` byte-search primitives require `0` lines in `lean/` (`[observed]`):**
- `lean/LaserCheck/` has **zero** mentions of `V128`.
- In `crates/laser-verify/src/witness_stmt.rs:238–260`, `IrStmt::V128LoadU` lowers to `(chk {sid} {is} 16 {lv} false)` (proving `0 <= idx && idx + 16 <= slice.len`).
- Pure lane-wise value ops (`V128Or`, `V128AllAscii`) emit **zero** Lean `CheckIr` statements (`witness_stmt.rs:1271–1277` only calls `emit_eval_if_needed` on operands).
- Any pure `v128` op returning a scalar `u32` (such as `v128_movemask_u8(v) -> u32`) or `ctz32(x: u32) -> u32` / `ctz64(x: u64) -> u32` lowers to `(havoc ((dv 0 65535)))` / `(havoc ((dv 0 32)))` / `(havoc ((dv 0 64)))` using the EXISTING `CStmt.havoc` constructor in `lean/LaserCheck/Syntax.lean:124`!
- Crucially, `lean/LaserCheck/BigStepSoundness.lean` quantifies over ALL values within `[lo, hi]` for `CStmt.havoc`, so returning `i +% ctz32(mask)` (or proving `i + ctz32(mask) < bytes.len` when `ctz32` is bounded to `[0, 15]` via `ctz32(mask) & 15`, or `v128_first_nonzero_u8(v) -> u32` returning `[0, 16]`) is **100% Lean-sound with `0` lines touched in `lean/`**!

**The two real technical risks in migrating `ibex-vm/src/simd.rs` (why an empirical benchmark spike MUST precede any migration!):**
1. **AVX2 (256-bit) vs Portable `v128` (128-bit SSE2 on x86-64):**
   - Host CPU is `AMD Ryzen 5 3600` (Zen 2, native 256-bit AVX2 execution units!).
   - On `is_ascii_simd` (`ibex-seam`), Laser's 64B-unrolled 4×`v128` SSE2 beat Rust `std::is_ascii` (`167 ns` vs `266 ns` at 16 KiB), **but** `ibex-vm/src/simd.rs` uses hand-written **AVX2** (`_mm256_loadu_si256` / `_mm256_cmpeq_epi8` / `_mm256_movemask_epi8`) for `len >= 32` on 7 of the 8 functions (all except `equal_u8_u16_le_simd`, which is SSE2-only!).
   - Hypothesis to test empirically (`[inferred]`): On Zen 2 (which has 2×256-bit load pipes), a 64B-unrolled 4×`v128` SSE2 loop may match AVX2 on `16..64 B` or memory-bound sizes (`>= 64 KiB`), while AVX2 could be `1.3–1.8×` faster on L1-resident `256 B..16 KiB` searches — UNLESS either (a) 4×`v128` unrolling matches/beats `simd.rs`'s *un-unrolled* 32B AVX2 loop (note: `simd.rs`'s AVX2 loops process only 32B per iteration with a branch every 32B, whereas 4×`v128` OR-reduces 64B per branch!), OR (b) `laser_rt.h` / C compilation evaluates optional x86-64 AVX2 multiversioning, OR (c) we only graduate kernels where Laser matches/beats `simd.rs` cleanly!
2. **Short-slice FFI call overhead (`len < 16` or `< 32`):**
   - `simd.rs` callers (`json.rs`, `json_helpers.rs`, `string.rs`) call `find_json_special` and `is_ascii_simd` on short JS strings (`4..24` bytes) in tight loops.
   - An out-of-line C FFI call costs ~`2–4 ns`, whereas `#[inline]` safe Rust SWAR (`find_json_special_swar`, `is_ascii_swar`, `find_byte_swar`, `find_byte2_swar`, `find_u16_swar` — notice lines `15–191` of `simd.rs` contain **`0` `unsafe` blocks**!) runs inline in ~`1.5–3 ns`!
   - Therefore, a **hybrid boundary** — keeping `#[inline]` 100%-safe Rust SWAR for `len < 16` (0 `unsafe`!) and calling Lean-certified Laser `v128` C kernels for `len >= 16` — could eliminate **`67` production `unsafe` blocks** with **zero short-string FFI regression**! (And on `aarch64`, where `simd.rs` is already 128-bit NEON with `0` AVX2 gap, 64B-unrolled NEON in Laser `rt_h.rs` can match or beat `simd.rs` at every length!)
3. **NEON `v128_movemask_u8` cost trap (`[observed]`):**
   - On x86-64 SSE2, `_mm_movemask_epi8(v)` is 1 instruction (`pmovmskb`, 16-bit mask).
   - On AArch64 NEON, there is NO native `pmovmskb`! Emulating exact 16-bit `v128_movemask_u8` on NEON takes 4–5 instructions (`vshrq_n_u8` + `vandq` with bit-position table + `vpaddq`), whereas `simd.rs`'s NEON module (`simd.rs:617–632, 652`) uses `vmaxvq_u8(any) != 0` in the hot loop (1 instruction!) and only calls `first_nonzero_u8` (`vshrn_n_u16` + `vget_lane_u64` + `ctz >> 2`, 3 instructions!) on the **cold match-found exit**!
   - **Design insight:** Providing BOTH `v128_any_nonzero(v) -> bool` (SSE2: `_mm_movemask_epi8(v) != 0`; NEON: `vmaxvq_u8(v) != 0`) AND `v128_movemask_u8(v) -> u32` (or `v128_first_nonzero_u8(v) -> u32` returning `0..=16`, using `vshrn_n_u16` on NEON + `ctz(_mm_movemask_epi8(v))` on SSE2 — **requiring comparison lanes to be `0x00` or `0xFF`, or normalizing via `vtstq`/`vceqq`!**) gives optimal 1-instruction hot loops on **both** x86-64 SSE2 AND Apple Silicon / ARM64 NEON!

---

## 3. Candidate Phase 12 Options Compared

| Option | Scope | `lean/` Churn | Real Consumer Value | Key Risk |
|---|---|---:|---|---|
| **Step 12.0** | Port `laser3@051f9163` shared failure cleanup + split `ibc_upvals.lsr` & add sparse 256-bit `non_any` bitset to A2 `ibc_cfg.lsr` | `0` | Shrinks A2 generated C by ~350+ drop expansions AND closes the Phase 11 `classes_and_iterators` (`2.147×`) perf gap toward `< 1.00×` Rust across all 5 real JS modules | Must keep `100%` Lean (`0` checks emitted) and `7,631/7,631` exact parity; `ctz64` / sparse loop bounds must stay under `VarMap::MAX_PACK = 32` |
| **Step 12.1 (Recommended)** | Bounded `v128` byte/u16 SIMD primitives (`0` lines in `lean/`) + `std/bytes_simd.lsr` (`100%` Lean) + **empirical AVX2-vs-`v128` benchmark spike** against `ibex-vm/src/simd.rs`, graduating ONLY kernels that match/beat `simd.rs` (deleting real `unsafe` blocks!) | `0` | Directly attacks `expo/ibex`'s #1 pure-kernel `unsafe` hotspot (`67` production `unsafe` blocks in `simd.rs`!) while proving Laser's portable SIMD story on real VM hot paths | AVX2 (`>= 32B` L1-resident) may beat baseline SSE2 128-bit `v128` on Zen 2; must measure honestly and either unroll/multiversion or gate graduation strictly on data |
| **Option B (Declined)** | `ibex-web-data` (`url` / `base64` / `form_urlencoded`) | `0` | Low urgency (`0` `unsafe` blocks in `ibex-web-data`, already rejected 3/3 by Phase 11 panel) | Churn without `unsafe` elimination or perf bottleneck |
| **Option C (Declined)** | Migrate `ibex-vm/src/json.rs` or `ibex-bc` Stage 2b to default-on | `0` | `json.rs` allocates GC heap objects; `ibex-bc` Stage 2b has Verus `verify_core.rs` (`285` obligations) as authoritative proof | Violates Verus-authoritative fence / GC-boundary fence |

---

## 4. Open Design Questions for the Phase 12 Panel

1. **Step 12.0 (`emit_stmt.rs` shared failure cleanup):** Should we port `laser3@051f9163`'s `error_cleanups` factoring verbatim (handling `Call`, `BuiltinCall::__modcall_*`, and contiguous `DropLocal* + Fail`), and should we ALSO route `Call`/`BuiltinCall` call-site `requires:` failure drops (`emit_stmt.rs:727, 812`) through `emit_error_return`? Are there any edge cases with `DropLocal` followed by non-`Fail` (`Return`, `Break`, `Continue`, `Assign`), `header_inline` mode, or `SwitchInt`/`If` nested blocks?
2. **Step 12.0 (`ibc_cfg.lsr` sparse `non_any` bitset + `ibc_upvals.lsr` split):** Is splitting SCC orchestration into `ibc_upvals.lsr` (7 A2 modules) + introducing `ctz64` (with Lean `(havoc ((dv 0 64)))` or explicit `r < num_regs` guard) the right way to close the `2.147×` `classes_and_iterators` gap while staying `< 1,200` LOC per file and `100%` Lean? What is the cleanest representation of `leader_non_any` (`Arena[Mask256]` reusing `ibc_types.Mask256`!) without blowing `VarMap::MAX_PACK = 32`?
3. **Step 12.1 (Minimal `v128` primitive set & NEON parity):** What is the smallest, cleanest, bit-exact `v128` primitive set (e.g., `v128_splat_u8`, `v128_splat_u16_le`, `v128_and`, `v128_cmpeq_u8`, `v128_cmpeq_u16_le`, `v128_le_u8`, `v128_any_nonzero`, `v128_movemask_u8`, plus `ctz32`/`ctz64`) that covers `find_json_special`, `is_ascii_simd`, `find_byte_simd`, `find_byte2_simd`, `find_u16_le_bytes_simd`, `find_u16_line_term_le_bytes_simd`, and `equal_u8_u16_le_simd` (via `v128_zero_extend_lo_u8_u16` / `hi` or `v128_cmpeq_u8`?) with `0` lines in `lean/`, fast 1-instruction hot loops on BOTH SSE2 and AArch64 NEON, and clean scalar fallback?
4. **Step 12.1 (AVX2-vs-`v128` graduation policy):** On x86-64 with AVX2 (Zen 2 host), should Step 12.1:
   - **(a) Pure portable `v128` spike first** (measure 64B-unrolled 4×`v128` SSE2 vs `simd.rs`'s 32B AVX2 across `0 B..64 KiB`, plus hybrid safe-Rust `< 16 B` SWAR + Laser `>= 16 B` FFI), graduating ONLY the kernels that meet a hard perf gate (e.g., `<= 1.05×` across short/medium/long, or beating AVX2/SSE2) and holding any AVX2-dominated kernel behind an opt-in feature or documenting the exact gap; **OR**
   - **(b) Add bounded C-backend x86-64 AVX2 multiversioning** (`__attribute__((target("avx2")))` in `laser_emit_c` / `ibex-vm/build.rs`) if and only if the spike proves 64B-unrolled SSE2 loses to AVX2 by `> 1.15×` on L1-resident slices?
   - Also: how should `ibex-vm/src/simd.rs` handle `is_ascii_simd` (already shipped in `ibex-seam`!), Miri (`#[cfg(not(miri))]`), `len > u32::MAX` (`> 4 GiB` graceful safe-SWAR fallback), and symbol prefixing (`--symbol-prefix ibex_vm_simd_`) so `libibex_standalone_aot_rt.a` links cleanly with `ibex_seam_*` + `ibex_bc_*`?
