# LLP 0029 — Post-Phase-13 Empirical Reassessment and Phase 14 Options

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Runtime, Ibex3
**Author:** Charlie Cheever (with Antigravity)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0027.000](0027.000-phase-12-plan.rfc.md), [LLP 0028](0028-post-phase-12-empirical-reassessment-and-phase-13-options.research.md), [LLP 0028.000](0028.000-phase-13-plan.rfc.md)

---

## 1. Where Things Stand After Phase 13 (`[observed]`)

As of 2026-12-12 (`ccheever/laser@ede0ee2a`, `expo/ibex@9b1ce39`), Laser v2 has shipped **12 squash-merged PRs on `expo/ibex`** (PRs #20–#31), **7/7 CI jobs green** (`Checks/Linux x86_64`, `macOS arm64`, `Formal Proofs`, `Miri`, `LibFuzzer + ASan Smoke`, `C ASan + UBSan`, `RustSec`), while keeping **`lean/` 100% frozen** (`0` lines touched since Phase 6) and Verus `crates/ibex-bc/src/verify_core.rs` (`285` obligations) **100% untouched & authoritative**:

1. **Default-on production Laser crates in `expo/ibex` (`3` of `3` active consumers):**
   - `ibex-seam` (`default = ["laser-seam"]`): `ibsl_v1.c` (`33/33` Lean, `0` checks emitted) + `std.utf8.c` (`45/45` Lean). Phase 13 deleted dead handwritten `is_ascii_{sse2,avx2,neon}` and duplicate `is_ascii_swar` (`-9` `unsafe`, `-136` net LOC) and fixed the latent Miri `#[cfg]` fallback.
   - `ibex-bc` Stage 1 (`default = ["laser-bc-stage1"]`): strictly 3 C files (`std.utf8.c`, `ibc_manifest.c`, `ibc_header.c` — `226/226` Lean, `0` checks emitted).
   - `ibex-vm` A4 (`default = ["laser-vm-simd"]`): `vm_simd.c` (`147/147` Lean, `0` checks emitted, 10 existing `v128` builtins) graduated BOTH `simd.rs::is_ascii_simd` (Phase 12, `-10` `unsafe`, 24–33% faster than AVX2 at `1–64 KiB`) AND `json_helpers.rs::scan_json_string_ascii` (Phase 13, `-6` `unsafe`, end-to-end `JSON.parse` `0.824×`, `0.984×`, `0.884×` across all 3 workloads). Total net production `unsafe` removed across Phases 12–13: **`-25` occurrences** (`-10` Phase 12, `-15` Phase 13).
2. **Opt-in Laser consumers in `expo/ibex` (`2` remaining):**
   - `ibex-bc` Stage 2 (`laser-bc-verify`): 7-module DAG (`std.utf8`, `ibc_manifest`, `ibc_header`, `ibc_decode`, `ibc_types`, `ibc_cfg`, `ibc_upvals`), `760/760` Lean (`0` checks emitted), `0` deferred gaps (`7,631/7,631` exact parity).
   - `ibex-vm` A3 (`laser-arith-dispatch`): `dispatch_arith_laser.h` (`11/11` Lean, `0` checks emitted), wired into `dispatch_arith.inc.c` + `dispatch_aot_helpers.c` and tested under CI on Linux x86_64 and macOS arm64.
3. **Compiler verification latency (Phase 13 Step 13.0):**
   - Shared-graph `Prover<'a>` + projected `[0..index_vars)` cutpoint witnesses cut `laser verify --lean` latency by **29–42%** across large modules (`ibc_cfg.lsr` `238.1 → 137.8 ms`, `ibc_manifest.lsr` `94.6 → 57.1 ms`, `conn_machine.lsr` `31.8 → 19.1 ms`, `ibc_decode.lsr` `163.4 → 115.1 ms`, `http1_parse.lsr` `180.9 → 128.6 ms`) with `0` lines touched in `lean/`.

---

## 2. Empirical Bottlenecks & Opportunities Discovered Now (`[observed]`)

A fresh inspection of `ccheever/laser@ede0ee2a`, `expo/ibex@9b1ce39`, and `/home/ccheever/projects/laser3@a1945a7c` surfaced four concrete findings:

### 2.1 Critical File-Cap Headroom Hazard: `crates/laser-verify/src/witness.rs` = `1,498` LOC (`[observed]`)
- `crates/laser-verify/src/witness.rs` sits at **`1,498` LOC** — **2 lines** under the hard `1,500`-LOC `caps` ceiling (`crates/laser-verify/src/witness_stmt.rs` is `1,378` LOC; `targets/target_a2_ibc/laser/ibc_cfg.lsr` is `1,278` LOC).
- Any future edit to `witness.rs` will trip `npm run check`. Splitting expression serialization & linearization helpers (`ser_cexpr`, `ser_cond`, `cond_to_hyps`, `linearize_exact`, `expr_value_fits_ty`, `expr_mentions_var`, `expr_has_trap_site`, `explain_non_linear_expr`, `detect_nonlinear_guard`) cleanly into `crates/laser-verify/src/witness_expr.rs` drops `witness.rs` from `1,498` LOC to **`~750` LOC** with zero semantic change.

### 2.2 Target A2 Stage 2b Real-JS-Corpus Bottleneck (`1.16×–1.23×` Rust, dominated by `classes_and_iterators` at `1.48×–1.51×`) (`[observed]`)
Fresh 3-run paired release measurements (`cargo test --release -p ibex-compile --features laser-bc-verify --test laser_a2_real_corpus -- --nocapture`) on `expo/ibex@9b1ce39`:

| Real Compiled JS Module | Fns | Rust (500×) | Laser A2 (500×) | Ratio |
|---|---:|---:|---:|---:|
| `templates_and_rle_arrays` | 2 | `0.38–0.41 ms` | `0.36–0.39 ms` | **`0.94×–0.99×`** |
| `try_catch_and_switch` | 2 | `0.65–0.88 ms` | `0.63–0.64 ms` | **`0.72×–0.99×`** |
| `nested_closures_by_value_and_cell` | 5 | `1.64–1.70 ms` | `1.71–1.79 ms` | `1.04×–1.08×` |
| `schema_validator` | 3 | `0.91–1.38 ms` | `1.06–1.59 ms` | `1.15×–1.17×` |
| **`classes_and_iterators`** | **5** | **`5.45–5.64 ms`** | **`8.23–8.39 ms`** | **`1.48×–1.51×`** |
| **5-module combined** | **17** | **`9.91–10.48 ms`** | **`12.20–12.39 ms`** | **`1.16×–1.23×`** |

Disassembling `classes_and_iterators` (`ibex3c --disasm`) and inspecting `ibc_decode.lsr`, `ibc_cfg.lsr`, `ibc_upvals.lsr`, and Rust's `verify_types.rs` reveals **exactly why** `classes_and_iterators` takes `8.3 ms` vs Rust's `5.6 ms` (`+2.7 ms` across 500×, i.e. `~5.4 µs` per module call; note the 5 per-module ranges and the combined range above came from separate loops inside `laser_a2_real_corpus.rs` without CPU pinning, so Phase 14 measurements will use pinned-CPU alternating 5-run medians):

1. **Pass structure parity & `collect_closure_targets` extra scan (`[observed]`):**
   - `classes_and_iterators` has 5 functions: `fn#0` (112 B, 4 `NewClosure*` -> `fn#1,2,3,4`), `fn#1` (13 B), `fn#2` (36 B), `fn#3` (43 B, 1 jump), `fn#4` (`run`, 217 B, 22 regs, `for..of` loop + `try/catch` exc handlers + 12+ jumps).
   - Both Rust (`verify.rs:425-432`) and Laser (`ibc_upvals.lsr`) run Stage 2a + `analyze_fn_types` on `fn#4` once during `fn#0`'s SCC fixpoint (`enforce_complete = false`) and again when the outer loop reaches `fid = 4` (`enforce_complete = true`, semantically required for `inst.closure_uninit` parity!). Rust's `VerifyCache` caches only converged `UpvalDemands`, not structural decode.
   - Where Laser pays extra work compared to Rust: (a) `collect_closure_targets` rescans bytecode for `NewClosure*` because `verify_function_stage2a` returns packed flags rather than target lists, and (b) Rust's `AnalyzeScratch` reuses `Vec` allocations with `leader_states.clear(); leader_states.resize(nl * nr, RegType::Any)` (single bulk fill) instead of element-by-element `push` loops!
2. **Per-element `push` loops & SBO spills in `ibc_decode.lsr` and `ibc_cfg.lsr` (`[observed]`):**
   - **`ibc_decode.lsr:576–595`:** Pushes `1` byte into `pc_valid: Arena[u8]` for **every byte of bytecode** (`217` `push` calls for `fn#4`, `1–7` pushes per instruction!; `217 B` still fits in `1 KiB` SBO, so the cost on `classes_and_iterators` is push traffic rather than spilling, while larger `> 1 KiB` functions spill SBO). Porting **`laser3@94d5d130`'s packed 1-bit-per-byte `pc_valid: Arena[u32]`** (1 push per 32 bytecode bytes, fitting `8 KiB` in SBO, flushing tail word only when `jumps.len > 0 || (meta.has_exc != 0 && hdr.num_exc > 0)`) + compact `check_extra_operand` + `ibc_header.lsr::check_table_bounds` redundant-check cleanup (note `main` already uses 64-bit `count64 *% stride64`, no division) eliminates ~97% of `pc_valid.push` calls (strictly preserving `main`'s `has_jumps`, `has_closures`, and `needs_types` bit-packing in `s2a_packed` on all return paths!).
   - **`ibc_cfg.lsr:251–254, 977–999, 1020–1025`:**
     - `discover_leaders` pushes `U32_MAX` `code_len` times (`217` `laser_arena_push_u32` calls on `fn#4`)!
     - `init_cfg_arenas` pushes `local_slot_any()` `num_leaders * num_regs` times (`~15 × 22 = 330` `laser_arena_push_sized(..., 8)` calls on `fn#4`, spilling `1 KiB` SBO through multi-step `64 -> 128 -> 256 -> 512` `malloc`/`realloc` cascades **on every single call**!), PLUS `num_leaders` pushes each to `leader_non_any`, `leader_visited`, `in_worklist`, PLUS `num_regs` pushes to `cur_regs`!
   - **High-leverage compiler primitive (`0` lines in `lean/`):**
     - Adding **`a.clear()`** (reset `len = 0` keeping capacity; exact `(flen lv 0)` in Lean) and **`a.fill(n, val) -> bool`** (destructive bulk-fill of `[0..n)` with a typed `Copy` value `val`, checking `INT32_MAX`, `n * stride` overflow, and unified `bytes_budget` BEFORE mutating, with one exact allocation if `n > cap` and single `memset`/vectorized store loop!) replaces **~600 individual `push` calls + multi-step `realloc` cascades** in `fn#4` — including `pc_to_leader.fill(code_len, U32_MAX)` with **zero** 1-based re-encoding and **zero** POD/zero-validity type classification!

### 2.3 `ibex-vm` A3 (`laser-arith-dispatch`) PGO-vs-PGO Graduation Dossier Is Now Fully Unblocked! (`[observed]`)
- Prior phases held `ibex-vm` A3 (`laser-arith-dispatch`, `11/11` Lean, `0` checks emitted) opt-in because non-PGO computed-goto builds of `dispatch.c` showed code-layout noise (`j4-schema` `1.094×`), and Fable's Phase 13 Q4 set an explicit graduation bar:
  > *"Graduation criterion for A3: PGO-versus-PGO geomean at or below `0.98×` with no workload above `1.05×`."*
- **Discovery on this host (`[observed]`):**
  - `expo/ibex/rust-toolchain.toml` pins **`rustc 1.99.1`** — and `/home/ccheever/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata` **IS ALREADY INSTALLED**, alongside `/usr/bin/llvm-profdata` (LLVM 18.1.3) and `/usr/lib/llvm-18/lib/clang/18/lib/linux/libclang_rt.profile-x86_64.a`!
  - That means **`./scripts/build-pgo.sh` (full Clang C-PGO + Rust PGO + fat LTO)** works out of the box on this machine RIGHT NOW, and `bench/run.mjs --engines ibex3 --samples 5` exercises all **21 canonical JS workloads** (3 boot, 8 exec, 10 micro)!
  - Running a controlled paired **PGO-vs-PGO A/B benchmark** (`IBEX_LASER_ARITH_DISPATCH=0` vs `1`, trained identically with `bench/pgo-train.mjs`) will **finally settle A3 graduation empirically**:
    - If PGO-vs-PGO clears the bar (geomean `<= 0.98×`, max workload `<= 1.05×`, or strict non-regression `<= 1.00×` if the panel prefers — note A3 deletes `0` Rust `unsafe` and keeps C `#else` for `--no-default-features`), we have hard PGO data to decide.
    - If PGO-vs-PGO is neutral/slower (e.g. `~1.00×` or any workload `> 1.05×`), we close the A3 graduation question honestly with permanent PGO evidence instead of carrying it as an open question into Phase 15!

### 2.4 Remaining Pure-Kernel `unsafe` & `laser3` Cherry-Picks (`[observed]`)
1. **`expo/ibex` remaining `unsafe` audit:**
   - `ibex-vm/src/json_helpers.rs` (`6` `unsafe`): 5 are GC heap/nursery pointer ops (`ascii_chars`, `StringInlineCell`, `ObjectCell`, `object_inline_slots_mut`); 1 is `bytes_eq_short` (small unaligned slice compare). Not a Laser SIMD target.
   - `ibex-vm/src/simd.rs` (`63` prod `unsafe`): 5 AVX2-faster search kernels (`find_byte`, `find_two_bytes`, `find_three_bytes`, `find_u16`, `find_utf8_non_ascii`, intentionally held until AVX2 multiversioning) + `equal_u8_u16_le` (honestly held in Phase 13 due to `+5.5 ns` small-string FFI cost) + `to_int32` (`fjcvtzs` inline asm).
   - `ibex-vm/src/string.rs` (`44` `unsafe`), `json_stringify*.rs` (`39`), `ibex-web-core/src/text_codec.rs` (`23`), `url_api.rs` (`23`): all overwhelmingly GC cage/heap cell dereferences (`string_parts`, `CellHeader`, `ObjectCell`), NOT standalone slice-only SIMD/parser leaves.
   - `ibex-bc/src/compact.rs` (`1,009` LOC, `0` `unsafe`) & `pack.rs` (`984` LOC, `0` `unsafe`): pure safe Rust, `0` `unsafe`.
2. **`laser3@c129fc45` cherry-picks:**
   - `targets/target_b_edge_router/laser/http1_parse.lsr`: `header_eq_ci` length pre-check + skip `HTTP/1.0` check when `HTTP/1.1` already matched + `test_header_lengths_case_and_http_versions` (clean, ~40 LOC, `0` lines in `lean/`, keeps `31/31` Lean).
   - `crates/laser-emit-c/src/cc_driver.rs`: `-Xclang -disable-lifetime-markers` in `laser3` only applies to `laser3`'s `worker_object_command` (which `main`'s `cc_driver.rs` does not have — `main` uses `compile_c_to_object`). Low relevance for `main` unless benchmarked on `compile_c_to_object`.

---

## 3. Candidate Phase 14 Options & Decision Matrix (`[inferred]`)

| Option | Scope | `lean/` Delta | Expected Payoff | Risk / Trade-off |
|---|---|---:|---|---|
| **Track 14.0 — Compiler Hygiene (`witness_expr.rs` split) + `Arena` Bulk-Zero & Reuse (`resize_zero` / `clear`) + `laser3@94d5d130` A2 Decoder/Header Port** | Split `witness.rs` (`1,498 -> ~750` LOC); add `Arena::resize_zero(n)` + `Arena::clear()` (POD/checked `drop_fn`, single `memset(0)` + capacity reuse in `rt_h.rs`, Pilot, Tier-1/witness); port `laser3@94d5d130` packed 1-bit `pc_valid: Arena[u32]` + `check_extra_operand` + `ibc_header::check_table_bounds`; use `resize_zero`/`clear` + 1-based `pc_to_leader` in `ibc_cfg.lsr` (and optional scratch reuse across functions in `ibc_upvals.lsr`). | `0` lines | Eliminates the 2-LOC cap cliff in `witness.rs`; adds a genuinely reusable Tier-2 systems-language `Arena` primitive (`resize_zero` + `clear`); targets pushing **A2 Stage 2b (`ibex-bc --features laser-bc-verify`) to `< 1.00×` Rust across ALL 5 real compiled JS modules** (currently `1.16×–1.23×`, `classes_and_iterators` `1.48×`) with `100%` Lean (`0` checks emitted) and `7,631/7,631` exact parity. | Touches IR/verify/pilot/emit-c for 2 new `Arena` ops (must preserve `drop_fn` safety, `len <= i32::MAX`, `bytes_budget`, 3-arm + 4th-arm `--eval-trace` parity, ASan/UBSan, and exact `ibex-bc` error-code parity). |
| **Track 14.1A — `ibex-vm` A3 (`laser-arith-dispatch`) Full PGO-vs-PGO Empirical Dossier (& Conditional Graduation)** | Run `./scripts/build-pgo.sh` cleanly for `IBEX_LASER_ARITH_DISPATCH=0` vs `1` (both Clang C-PGO + Rust 1.99.1 PGO + fat LTO), run paired 5-sample `bench/run.mjs --engines ibex3` across all 21 workloads (+ `bench/real-corpus.mjs` if quick), record complete PGO-vs-PGO dossier. Graduate default-on ONLY if it clears the panel's gate; otherwise honestly record the hold and close the open A3 graduation question. | `0` lines | Uses already-installed `1.99.1` + Clang 18 PGO toolchains to definitively answer the multi-phase A3 graduation question with real PGO numbers instead of non-PGO layout noise. | Zero Rust `unsafe` removed even if graduated; PGO builds take ~5–8 min per arm. |
| **Track 14.1B — `http1_parse.lsr` (`laser3@c129fc45`) Header-Matching Speedup** | Port `header_eq_ci` length pre-check + `HTTP/1.1`-first branch + `test_header_lengths_case_and_http_versions` to `targets/target_b_edge_router/laser/http1_parse.lsr`. | `0` lines | Clean ~15 min speedup on Target B edge router with zero compiler risk. | Internal Laser target (not consumed by `expo/ibex`). |
| **Track 14.1C — Defer A2 `ibc_decode` Stage 2a Graduation Question (`verify_core.rs` Constraint)** | Reminder: `expo/ibex` Verus `verify_core.rs` (`285` obligations) is authoritative for Stage 2 and stays 100% untouched. Even if A2 Stage 2b beats Rust (`< 1.00×`), `laser-bc-verify` remains opt-in (preserving Verus authority and `ibex-bc`'s 3-file default Stage 1 build) unless a human explicitly changes the Verus policy. | `0` lines | Preserves clear TCB/Verus boundaries while proving Laser's verified A2 verifier matches or beats handwritten Rust at full 9.2b fidelity. | No new default-on `expo/ibex` feature flipped unless A3 clears PGO gate. |

---

## 4. Open Questions for the Blind Panel

1. **Scope & Direction for Phase 14:** Do you agree with pairing **Step 14.0** (`witness.rs` split + Tier-2 `Arena` `resize_zero`/`clear` + `laser3@94d5d130` A2 decoder/header port + A2 Stage 2b `< 1.00×` real-JS push) with **Step 14.1A** (`ibex-vm` A3 full PGO-vs-PGO dossier & strict conditional graduation) + **Step 14.1B** (`http1_parse.lsr` `header_eq_ci` port)? Or should any piece be cut, re-scoped, or replaced by a higher-leverage alternative?
2. **Exact Semantics & Soundness of `Arena::resize_zero(n)` and `Arena::clear()` (`0` lines in `lean/`):**
   - Should `resize_zero(n)` be strictly **POD-only** (compile-time check rejecting any element type whose `drop_fn != NULL`, or rejecting non-zero-valid types like `Pool` handles if any exist), or should `clear()` run `drop_fn` and `resize_zero` require POD (`ArenaScalar` / POD `Record`)?
   - Notice: `ArenaHandle` (`Handle[T]`) has a non-zero generation (`gen >= 1` for live handles, `0` = invalid/null). Should `resize_zero` allow `ArenaScalar` + POD `Record` only (forbidding `ArenaHandle` or allowing all-zero invalid handles)?
   - What should the exact Tier-1 & Lean (`Checker.lean` frozen!) length post-condition be for `a.resize_zero(n) -> bool` and `a.clear()`? (E.g. `clear()` emits `(assign len_var (lit 0 u32))` — exact `len == 0`! — while `resize_zero(n)` checks `n` against `i32::MAX` & `budget_bytes`, updates `len = n` on `true` / leaves `len` unchanged on `false`, and in Lean conservatively emits `(havoc ((len_var 0 2147483647)))` — matching `ArenaPush` with `0` lines in `lean/` — OR can it avoid needing `resize_zero` in `ibc_cfg` bounds checks by keeping `if idx < a.len` guards?)
   - Also: for `clear()` vs `resize_zero(n)`, what is the exact `Pilot` (`exec_containers.rs`) + `--eval-trace` (`record_int`) contract so 4th-arm trace replay stays 100% deterministic?
3. **A2 Stage 2b Performance Architecture (`classes_and_iterators` `1.48× -> < 1.00×`):**
   - Look closely at the 3 sources of overhead in `classes_and_iterators`: (a) `ibc_decode.lsr` per-byte `pc_valid.push`, (b) `ibc_cfg.lsr` per-element `init_cfg_arenas` + `discover_leaders` `push` loops + repeated SBO spills (`leader_regs` `~2.6 KiB`), and (c) `verify_ibc_module_full` re-running `verify_function_stage2a` + `analyze_fn_types_92b` on closure children that were ALREADY verified during `fn#0`'s SCC fixpoint (AND re-initializing arenas per function!).
   - Is **`AnalyzeScratch` reuse via `Arena::clear()` + `Arena::resize_zero(n)`** enough by itself, or should we ALSO avoid re-verifying already-validated `stage2a` / `pc_to_leader` work inside `verify_ibc_module_full` (while keeping `verify_function_stage2b` standalone parity 100% identical to Rust `verify_function_cached`)?
4. **A3 (`laser-arith-dispatch`) PGO-vs-PGO Graduation Gate:**
   - Given that graduating A3 removes `0` Rust `unsafe` (and keeps C `#else` for `--no-default-features`), what exact PGO-vs-PGO criterion justifies flipping `ibex-vm` `default = ["laser-vm-simd", "laser-arith-dispatch"]` vs keeping A3 opt-in and closing the question? Specifically: is Fable's `geomean <= 0.98×` & `max <= 1.05×` the right bar, or should parity (`geomean <= 1.00×`, `max <= 1.03×`, zero regressions on tight arithmetic microbenchmarks `m-loop` / `j4-schema` / `j7-u8-16m`) suffice — or should A3 stay opt-in UNLESS it actually beats handwritten C (`<= 0.98×`)?
