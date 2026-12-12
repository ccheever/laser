# LLP 0024 — Post-Phase-8 Empirical Reassessment & Phase 9 Options (A3 `ibex-vm` Default-On, A2 `ibex-bc` Full Parity vs Verus Architecture, & Third Consumer `snapback7/crates/wire`)

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Codegen, Consumers
**Author:** Antigravity (empirical post-Phase-8 codebase, benchmark, & consumer audit)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0023](0023-post-phase-7-empirical-reassessment-and-phase-8-options.research.md), [LLP 0023.000](0023.000-phase-8-ibex-seam-default-on-and-ibc-upval-demands.rfc.md)

---

## Summary

Phase 8 ([LLP 0023.000](0023.000-phase-8-ibex-seam-default-on-and-ibc-upval-demands.rfc.md)) achieved Laser v2's **first default-on production graduation** in `expo/ibex` and closed every intraprocedural soundness bug in Laser A2 while keeping `lean/` **100% frozen** (`0` lines touched since Phase 7):

- **6 merged PRs on `expo/ibex` `main` (`#16`, `#20`, `#21`, `#22`, `#23`, `#24` — all 7/7 CI green):**
  - **`ibex-seam` (A1) is now DEFAULT-ON (`default = ["laser-seam"]`, `c763aae`, PR #23):** `85/85` Lean-certified (`0` interior checks emitted), `1.27×–2.00×` faster than Rust across all 4 slab text classes (ASCII, ASCII-heavy UTF-8, mixed multilingual UTF-8, pure multibyte CJK/emoji UTF-8) and `is_ascii_simd`, Clang `-fsanitize=fuzzer-no-link,address` instrumented under `CARGO_CFG_FUZZING` (verified in `fuzz_web_seam`), zero `laser_test_*` symbols in `libibex_standalone_aot_rt.a`, and `--no-default-features` Rust fallback continuously tested in CI.
  - **`ibex-bc` (A2) is opt-in (`97a44c3`, PR #24):** **`346/346` (100%)** Lean-certified (closed the final `ibc_cfg` residual), widened to full 256-register `Mask256` (`r0..r255`), 148-opcode `OPCODE_ROM` (adding `IncDec` `0xA3` + `DST_WRITE`/`DST_READ`/`CAN_THROW`) verified exhaustively against `ibex_bc::spec::OPCODE_SPECS`, fixed `IterNext`/`IterNext8` done-branch cell preservation, frame windows (`NewRestArray`, `Call`/`Construct`, `CallBuiltin` incl. `415`), and `try`/`catch` CFG edges, with a 58-fixture per-function 3-way classified differential suite (`0` unexplained `LaserUncheckedAccept`, `0` unexplained `LaserConservativeReject`).
  - **`ibex-vm` (A3) is opt-in (`dispatch_arith_laser.h`, `8/8` Lean):** header-inlined `static LASER_ALWAYS_INLINE` arithmetic/bitwise/comparison/`IncAndJLessN8` handlers.
- **`exact3` (Target C):** `caltrain_map.wasm` (`74/74` Lean, `1,273 B` Brotli) validated locally against `exact_static_web::build` + `drawingWorker` JS.
- **`ccheever/laser` `main` (`2888cd15`):** `elaborate_expr.rs` split (`487` LOC) + `elaborate_calls.rs` (`975` LOC); fail-closed A1/A2 generated-artifact staleness gate passing in `cargo test --workspace`; `npm run check` (`22/22` caps, `178` LLPs, `111` refs, `0` errors).

---

## 1. Hard Empirical Findings Post-Phase-8 (`[observed]`, 2026-12-12)

### 1.1 Finding 1 — `ibex-vm` A3 (`laser-arith-dispatch`) Fresh Head-to-Head Benchmark & Concrete Defects Caught (`[observed]`)
We built isolated release binaries of `expo/ibex` `main` (`97a44c3`) — hand-written C dispatch (default) vs `--features ibex-vm/laser-arith-dispatch` — and ran 7-sample medians across 10 workloads (`bench/workloads.mjs` + a new arithmetic/bitwise/comparison stress loop `m-arith-mix`):

| Workload | Hand-Written C (ms) | Laser A3 (ms) | Ratio (Laser/C) | Parity |
|---|---:|---:|---:|---|
| `j1-1shape` | 5.68 | 5.74 | 1.009× | OK |
| `j1-4shape` | 10.96 | 9.17 | **0.837×** | OK |
| `j4-schema` | 16.98 | 18.57 | **1.094×** | OK |
| `j5-gen` | 4.93 | 4.27 | **0.867×** | OK |
| `j7-u8-16m` | 187.11 | 180.63 | **0.965×** | OK |
| `m-loop` | 7.66 | 7.86 | 1.026× | OK |
| `m-call0` | 15.25 | 14.19 | **0.930×** | OK |
| `m-call1` | 15.38 | 15.22 | **0.990×** | OK |
| `m-alloc-obj4` | 29.20 | 28.73 | **0.984×** | OK |
| `m-arith-mix` | 112.32 | 115.15 | 1.025× | OK |

**Three concrete technical bugs/gaps discovered by inspecting `dispatch_arith_laser.h`, `dispatch_abi.h`, and `dispatch_arith.inc.c`:**
1. **`laser_f64_to_js_i32` misses ARM64 `fjcvtzs` (`__ARM_FEATURE_JSCVT`) AND uses 2 FP compares instead of `fabs(d) < 2^63` (`rt_h.rs`):**
   - `ibex-vm/src/dispatch_abi.h:567–579` uses hardware `ibex_fjcvtzs(d)` on Apple Silicon ARM64 and `fabs(d) < 9223372036854775808.0` (1 FP compare + `cvttsd2si`, handling `u32` values `2^31..2^32-1` without calling the `trunc`/`fmod` slow path!).
   - `laser_rt.h:342–347` checks `d >= -2147483648.0 && d <= 2147483647.0` (2 compares, falls to slow path on `[2^31, 2^32)` such as `>>>` results, and has NO `fjcvtzs` on ARM64!). Upgrading `laser_f64_to_js_i32` in `rt_h.rs` to match `dispatch_abi.h` (including `fabs(d) < 9223372036854775808.0` + `IBEX_HAVE_JSCVT`-style `__ARM_FEATURE_JSCVT` guarded out under `__CPROVER__`) eliminates both the x86_64 slow-path cliff and a real Apple Silicon ARM64 regression!
2. **Stale exported test helper in `dispatch_arith_laser.h:760`:** Just like Step 8.0's `test_ascii_simd_basic`, `dispatch_arith_laser.lsr:242` declares `pub fn test_a3_arith_and_inc_jless_parity()`, emitting an unused `static LASER_ALWAYS_INLINE` test function into `dispatch_arith_laser.h` (lines 1311–1475) and forcing `-Wno-unused-function` in `ibex-vm/build.rs`. Dropping `pub` removes it cleanly.
3. **Partial opcode wiring in `dispatch_arith.inc.c`:** `dispatch_arith_laser.lsr` ALREADY defines `arith_imm_fast` (`AddI8N`, `BitAndI8N`, `ShlI8`, `ShrI8`, `UShrI8`, `BitAndU16N`) and `prim_to_f64`, AND `cmp_fast` ALREADY implements `STRICT_EQ`/`STRICT_NEQ` — yet `dispatch_arith.inc.c` doesn't wire `arith_imm_fast` or `IncDec` yet! Wiring `arith_imm_fast` + `IncDec` + fixing `laser_f64_to_js_i32` + checking why `j4-schema` measured `1.094×` (likely code-layout / I-cache variance from `dispatch_arith_laser.h` `always_inline` expansion or `cmp_fast` branch shape on `Lt`/`Gt`) makes A3 both wider and cleaner.
4. **Reverse-dep & CI check for `ibex-vm`:** Unlike `ibex-seam` (4 reverse deps, 0 Miri), `ibex-vm` is imported by **13 crates** across `expo/ibex` AND `miri` runs `cargo +nightly miri test -p ibex-vm --lib miri_dispatch_reentry_single_active_context` (though that test mocks Rust reentry without calling C `dispatch.c`), AND `ibex-vm/build.rs` already builds `dispatch.c` with Clang on Linux/macOS and checks `IBEX_PGO_GEN`/`IBEX_PGO_USE` + `fuzz_ibc_vm` + `CBMC` (CBMC includes `dispatch_abi.h` + `dispatch_fast_inline.h`, not `dispatch.c`). Note: flipping `default = ["laser-arith-dispatch"]` in `ibex-vm` would also need `--no-default-features` CI coverage (just like `ibex-seam`) AND a strict noise-controlled benchmark across **all** `workloads.mjs` + `real-libs` proving `<= 1.03×` on Linux x86_64 (and inspecting generated ARM64/x86_64 assembly for `NUM_BINOP`/`OP_INC_AND_JLESS_N8`!).

### 1.2 Finding 2 — `ibex-bc` A2 Remaining Deferred Gaps & The Verus-vs-Lean Assurance Question (`[observed]`)
Step 8.2 eliminated every intraprocedural silent-accept bug in `ibc_decode.lsr` + `ibc_cfg.lsr` and reached **`346/346` (100%) Lean certification**. Exactly **4 deferred Phase 9+ gaps** remain between Laser A2 and Rust `ibex-bc::verify`:
1. **Stage 1 `CapManifest` + SLP object/array templates (`ibc_header.lsr`):** `manifest.rs` is only `216` LOC (`required_profiles`, `num_caps`, UTF-8 string validation — reusing `ibsl_v1`'s UTF-8 logic!) and `pack.rs::validate_obj_tmpl`/`validate_arr_tmpl` is `~160` LOC of ULEB + literal-tag scanning. Straightforward, 100% Lean-certifiable.
2. **`CallBuiltin(405)` (`HostCapResolve`) `ConstStr` validation (`ibc_cfg.lsr`):** Needs tracking `ConstStr(sid)` per register (`Arena[u32]` alongside `BlockState` or a lightweight `const_str_mask` + `sid` array) and comparing against `meta.package_str` + `CapManifest` entries.
3. **Per-closure `nuv` + `cell_init` tracking (`inst.upval` on `SetClosureUpval`, `inst.closure_uninit`):** Needs per-register closure metadata `(fn_id, nuv, cell_init: Mask256)` — significantly heavier per-block state than `Mask256` bitsets alone.
4. **Inter-procedural `UpvalDemands` fixpoint (`verify_types.rs:100–210`):** Multi-function monotone worklist tracking `Upval(idx)` / `MaybeUpvals(Mask256)` registers, child `demands.{cell, value}`, SCC cycles (self-recursive & mutually recursive closures), and `VerifyCache` memoization.

**Architectural honesty (`Verus` vs `Laser+Lean`):**
- In `expo/ibex`, `crates/ibex-bc/src/verify_core.rs` (`960` LOC) is one of `expo/ibex`'s **5 Verus-verified shared cores** (`./scripts/verify-proofs.sh` verifies `>= 285` Verus obligations on every PR!).
- Verus proves **functional specifications** of the verifier's lattice operations (`upval_mask_*_spec`, `join_reg_type_core`, `check_cell_operand_kind`, `check_js_val_operand_kind`, `check_call_window`), whereas Laser+Lean proves **memory/bounds/overflow/trap freedom** (absence of UB/traps/OOB) of the compiled C implementation, NOT functional soundness of the `.ibc` type lattice itself!
- Therefore, replacing Rust `verify.rs` (which calls Verus-verified `verify_core.rs`) with Laser A2 would **trade functional-spec verification (Verus) for memory/bounds verification (Lean) + speed** unless either (a) Laser A2 stays an optional fast/differential verifier (or handles Stage 1 + Stage 2a structural decode while Rust/Verus keeps Stage 2b lattice semantics), OR (b) we explicitly decide how much functional parity is worth porting into Laser to prove Laser handles complex inter-procedural static analysis!

### 1.3 Finding 3 — Third Product Consumer: `snapback7/crates/wire` (`[observed]`)
Inspecting `/home/ccheever/projects/snapback7/crates/wire` (`snapback6-wire`, `#![no_std]`):
- `codec.rs` (`373` LOC): strict big-endian wire framing for `SyncRequest` / `SyncReply` / `WireRefusal` / `UpdateRequiredInfo`.
- `row.rs` (`538` LOC): `CanonicalF64` (rejects `NaN`, `±Inf`, and non-canonical `-0.0` bits `0x8000_0000_0000_0000` on wire!), `FieldValue` (6 tags: `Int`, `Text` UTF-8, `Bool`, `Bytes`, `Enum`, `Float`), ascending-field-number `Row`, canonical `PutIfAbsent` / `Join`.
- `tier3_wire.rs` (`1,640` LOC) & `rules.rs` (`5,763` LOC): Tier-3 binary framing and closed-form rule bytecode validator/VM.
- **Note on Laser stdlib/builtins:** Does Laser have big-endian `read_u16_be` / `read_u32_be` / `read_u64_be` (or byte-swap helpers) yet? Worth checking, though `u16`/`u32`/`u64` big-endian reads are trivially 4–8 lines in pure Laser (`as_u32(b.at(p)) << 24 | ...`) with 100% Lean bounds elision — AND `snapback6-wire` exercises **strict big-endian wire validation + IEEE-754 `CanonicalF64` + UTF-8 + `rules.rs` validator** in a completely independent third product codebase!
- **Trade-off:** Unlike `ibex-seam` and `ibex-vm`, `snapback7` is currently in active feature development (`d9263df`), and `snapback6-wire` decodes into heap-allocated Rust `BTreeMap`/`Vec`/`String`, so Laser would either be a **zero-alloc wire validator / pre-flight parser** (like `ibsl_v1` / `http1_parse`) or a **canonical `rules.rs` bytecode validator** (exact analog of `ibex-bc`!), not a drop-in replacement for `BTreeMap` allocation.

### 1.4 Finding 4 — Compiler Health & Sibling `laser3` Branch (`[observed]`)
- **File size headroom in `ccheever/laser` (`1,500`-LOC cap):**
  - `crates/laser-verify/src/witness_stmt.rs`: `1,354` LOC (`146` lines headroom)
  - `crates/laser-verify/src/witness.rs`: `1,323` LOC (`177` lines headroom)
  - `crates/laser-verify/src/verify_t1.rs`: `1,251` LOC (`249` lines headroom)
  - All other files `< 1,200` LOC. No immediate cap crisis unless we touch `laser-verify`.
- **Staleness coverage gap in Step 8.0 test:** `edge3_hardening.rs` checks `target_a1_seam/generated/` and `target_a2_ibc/generated/`, but does NOT yet check `target_a3_dispatch/generated/` (`dispatch_arith_laser.h`) or `target_c_exact_drawer`!
- **Sibling `laser3` worktree (`/home/ccheever/projects/laser3`, `a7391762`):** Codex's parallel branch now has 6 commits (ownership tracking for frame writers, warm `laser worker` daemon, batched SHA-256, parallelized checked builds). Leaving `laser3` untouched avoids cross-branch merge collisions unless we explicitly want to port a specific compiler optimization later.

---

## 2. Strategic Options for Phase 9 (`[inferred]`)

| Option | Scope | Pros | Risks |
|---|---|---|---|
| **Track A — `ibex-vm` A3 (`laser-arith-dispatch`) Fix, Expand, & Graduate to Default-On** | Fix `laser_f64_to_js_i32` (`fabs(d) < 2^63` + ARM64 `__ARM_FEATURE_JSCVT`), hide `test_a3_arith_and_inc_jless_parity`, wire `arith_imm_fast` + `IncDec`, diagnose `j4-schema` (`1.094×`) via assembly/repeated pinned benchmarks, add A3 staleness check + `--no-default-features` CI, and flip `default = ["laser-arith-dispatch"]` in `ibex-vm` ONLY IF all workloads meet `<= 1.02×` (or hold opt-in honestly). | **Second default-on production crate in `expo/ibex`** (proves Laser replaces hand-written C inside a hot VM interpreter loop, not just FFI parsers); fixes a real `laser_f64_to_js_i32` ARM64/x86_64 perf bug in `rt_h.rs`! | `ibex-vm` has 13 reverse deps + PGO + Miri + macOS arm64; `always_inline` code-layout sensitivity in a giant computed-goto function (`dispatch.c`) can cause 5–10% swings unrelated to arithmetic quality. |
| **Track B — `ibex-bc` A2 Complete Feature Parity (All 4 Deferred Gaps) + Honest Architecture Decision** | Close the 4 remaining deferred gaps in `ibc_header`/`ibc_decode`/`ibc_cfg`: (1) Stage 1 `CapManifest` + SLP object/array templates, (2) `CallBuiltin(405)` `ConstStr` capability validation, (3) per-closure `nuv`/`cell_init` (`inst.closure_uninit`), (4) inter-procedural `UpvalDemands` fixpoint. Drive the differential suite from 58 fixtures (6 deferred) to **100% of `verify_tests.rs` + `pass12_verify.rs` with `0` deferred gaps**, benchmark full-module verification vs Rust, and document the Verus-vs-Lean assurance boundary clearly (keeping `verify_core.rs` Verus intact!). | Proves Laser can express a **complete real inter-procedural static analyzer** (`UpvalDemands` SCC fixpoint + `ConstStr` + `CapManifest`) at `>= 99%` Lean with zero deferred gaps — decisive proof that Laser scales well beyond leaf parsers! | Moderate-high complexity in `ibc_cfg.lsr` (currently 735 LOC; may need a 4th module `ibc_upvals.lsr` to stay cleanly under 1,500 LOC!); must be careful not to regress A2's `346/346` (100%) Lean coverage or claim it supersedes Verus functional proofs. |
| **Track C — Third Real Product Consumer: `snapback7/crates/wire` Zero-Alloc Wire & `CanonicalF64` Validator** | Add `targets/target_d_snapback_wire/laser/wire_validate.lsr` (100% Lean-certified, zero interior checks) validating `SyncRequest`/`SyncReply`/`Row`/`CanonicalF64`/`FieldValue` (and optionally `rules.rs` bytecode validator), tested differentially against `snapback7/crates/wire`'s real corpus & adversarial mutations. | Proves Laser across **all 3 product codebases** (`ibex`, `exact3`, `snapback7`), exercising big-endian binary parsing + strict IEEE-754 canonicalization (`-0.0`/NaN/Inf). | Validation-only (cannot replace `BTreeMap`/`Vec` deserialization in `snapback6-wire`), and `snapback7` is a fast-moving active branch where an upstream PR may be premature. |
| **Track D — Compiler & Verification Polish (Split `witness*.rs`, A3/C Staleness Gates, `laser_f64_to_js_i32` Fix, Shared `std/utf8.lsr`)** | Extract reusable `std/utf8.lsr` (sharing Phase 8's 100%-Lean SWAR+SIMD UTF-8 validator across `ibsl_v1` + `ibc_header` `CapManifest` + future consumers), fix `laser_f64_to_js_i32` in `rt_h.rs`, add A3 staleness test, split `witness_stmt.rs` if touched. | High-leverage shared infrastructure with zero Lean proof churn; directly serves both Track A and Track B. | Housekeeping alone doesn't prove a new consumer milestone unless paired with Track A/B/C. |

---

## 3. Open Directional Questions for the 3-Seat Blind Panel (`Astra 6.3`, `Fable`, `Neon`)

1. **Primary Phase 9 direction:** Given that `ibex-seam` (A1) is now default-on in `expo/ibex` and `lean/` should stay frozen, what is the highest-leverage Phase 9 plan?
   - **(a) Deepen `expo/ibex` to 2/3 default-on + 100%-parity A2:** Track A (`ibex-vm` A3 `laser_f64_to_js_i32` fix + wiring `arith_imm_fast`/`IncDec` + rigorous benchmark & default-on graduation if `<= 1.02×`) + Track B (close all 4 deferred gaps in `ibex-bc` A2 — Stage 1 `CapManifest`/SLP templates, `CallBuiltin(405)`, `closure_uninit`/`nuv`, and inter-procedural `UpvalDemands` — reaching `0` deferred gaps across `verify_tests.rs` + `pass12_verify.rs`, while honestly keeping Verus `verify_core.rs` as the functional-spec baseline).
   - **(b) Track A (`ibex-vm` A3 default-on) + Track C (`snapback7/crates/wire` 3rd consumer)** instead of full `ibex-bc` `UpvalDemands`.
   - **(c) Track B (full `ibex-bc` A2 closure) ONLY** (holding `ibex-vm` A3 opt-in because computed-goto code layout in `dispatch.c` is fragile and `j4-schema` showed `1.094×`).
   - **(d) Something else entirely?**
2. **`ibex-vm` A3 (`laser-arith-dispatch`) default-on bar & `rt_h.rs` `laser_f64_to_js_i32`:**
   - Is graduating `ibex-vm` A3 to `default = ["laser-arith-dispatch"]` genuinely worthwhile, or is `ibex-vm/src/dispatch.c` too I-cache/code-layout sensitive (and too heavily coupled to 13 crates + PGO + macOS arm64) to flip default-on without first fixing `laser_f64_to_js_i32` (adding `fabs(d) < 2^63` + ARM64 `__ARM_FEATURE_JSCVT`) and diagnosing `j4-schema`'s `1.094×`?
   - What exact benchmark & CI gates must hold before flipping `ibex-vm` default-on?
3. **`ibex-bc` A2 — Full 4-gap closure vs Verus-verified `verify_core.rs`:**
   - Should we close all 4 deferred gaps in Phase 9 (`CapManifest`/SLP templates, `CallBuiltin(405)`, `closure_uninit`/`nuv`, `UpvalDemands`) — likely splitting Stage 2b into `ibc_cfg.lsr` + `ibc_upvals.lsr` (or `ibc_manifest.lsr`) — to prove Laser can express complete inter-procedural static analysis at `>= 99%` Lean?
   - Or should we close only the Stage 1 + intraprocedural pieces (`CapManifest`, SLP templates, `CallBuiltin(405)`, `SetClosureUpval` `nuv`) and deliberately NOT duplicate `UpvalDemands` in Laser given Verus already verifies `verify_core.rs`?
4. **Shared `std/utf8.lsr` & `rt_h.rs` hygiene:**
   - Should Phase 9 extract Phase 8's 100%-Lean SWAR+SIMD `validate_utf8_range` into `std/utf8.lsr` (reused by both `ibsl_v1.lsr` and `ibc_header.lsr` `CapManifest` — and potentially `snapback7`), and fix `dispatch_arith_laser.lsr`'s leaked `pub fn test_a3_arith_and_inc_jless_parity` + add an A3 staleness gate in `edge3_hardening.rs`?
