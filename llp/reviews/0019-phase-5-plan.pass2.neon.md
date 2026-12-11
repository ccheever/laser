# Blind Panel Review — Neon Seat (Pass 2)

**Document reviewed:** [LLP 0019](../0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md) & [LLP 0019.000](../0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md) (Revised Pass 2 Draft)
**Seat:** Neon (`self` blind read-only subagent, conversation `09c1d2d9-8d1b-4f38-8f04-afc126a84e99`)
**Date:** 2026-12-11
**Input artifact:** [`0019-phase-5-plan.pass2.panel-input.md`](0019-phase-5-plan.pass2.panel-input.md)

---

# Pass 2 Panel Review — Neon Seat (LLP 0019 / LLP 0019.000 Revised Draft)

## Overall Assessment

The Pass 1 revision did genuine, substantive work: dropping `exact-svg-filter`, cutting the custom C11 text parser, replacing the inapplicable A3 `preserve_none`/`musttail` gate with an honest `dispatch.c` inline/frame/spill gate, adding intrinsic `SiteId`s on `TypedIR`, moving `Semantics.lean` to oracle-indexed evaluation, scoping the Edge-2 TCB honestly to `CheckIr`, and committing to `CalleeSound` + `envWellTyped` for `checkModuleMask_bigstep_sound`.

The direction is now **largely sound and well-scoped**, with **three remaining structural blockers** I verified directly in the codebase that will bite during implementation if not corrected in the spec before coding begins.

---

## Remaining Fundamental / Structural Blockers

### 1. [Blocker] `CStmt.call` Semantics & `witness.rs` Encoding Still Conflate `params`, `lenParams`, and `FixedArray` Lengths (Will Stall `BigStepSoundness.lean` on Real Calls)
**Verified directly in `crates/laser-verify/src/witness.rs:966–976, 1265–1300` and `lean/LaserCheck/LaserCheck/Checker.lean:401, 486–488`:**
- In `witness.rs:1265–1300`, `build_module_lsrw` puts slice/container `lenVar`s into **both** `fn.params` (as `(lv u32)`) **and** `fn.lenParams` (as `(lv max_len)`), while `call` passes `(var lv u32)` in the flat `args` list in parameter position (`witness.rs:966–976`).
- Meanwhile, the revised Step 5.0b spec (§1.1.2.2(b)) says:
  > `CStmt.call`: enforce `cf.params.length == vals.length` and bind `cf.lenParams` cleanly from the caller's passed length values (wrapping scalar params via `wrapTy`).
- **Why this breaks the big-step proof on day 1:**
  1. **Duplicate / non-matching length binding & `i32::MAX` vs `u32::MAX` invariant mismatch:** `cf.lenParams` has entries for `Arena`/`Pool` with `maxLen = i32::MAX` (`2147483647`), and `FixedArray` with `maxLen = N`, whereas `cf.params` types all of them as `ScalarTy.u32` (`[0, 4294967295]`). In `checkFnMask`, the callee's entry proof assumes `lHyps` (`0 ≤ lv ≤ maxLen`, e.g., `≤ i32::MAX` for `Arena`/`Pool` or `≤ N` for `FixedArray`!), **without** requiring the caller to prove `arg ≤ maxLen` in `checkOneStmt .call`! Under `envWellTyped` + `CalleeSound`, a caller passing an arbitrary `u32` (or an untracked `FixedArray`/record-typed arg whose `ser_cexpr` produced `(opaque u32)`) violates the callee's `lHyps` — so the `.call` case of `checkStmts_eval_sound` will be **unprovable** unless:
     - either `CStmt.call` explicitly checks/proves `0 ≤ arg_i ≤ maxLen_i` for every `lenParam` (or `envWellTyped` ties each container `lenVar` in the caller to its own `maxLen`, and `call` enforces well-typed arg-to-param correspondence),
     - AND **all** `f.params` (including records/structs like `IbcHeaderView`, `FuncMetaView`, or `bool`s!) have an exact, uniform representation in `cf.params` so `cf.params.length == args.length` actually holds! Look at `witness.rs:1267–1281` right now: record/bool/f64 parameters are **silently omitted** from `fn.params` (`params_s`), whereas `IrStmt::Call` (`witness.rs:966–976`) emits an `arg_str` for **every** argument in `args`! So `cf.params.length == vals.length` is **currently false** on real functions (`ibc_decode`, `ibc_header`, `slab_scan` with `f64`, `dispatch_arith_laser`)!
  2. **Same problem for `CheckIr` `envWellTyped` on `FixedArray` and `Arena`:** `witness.rs:1335–1345` emits leading `(flen lv N)` statements, and `Checker.lean:352` emits `dstLen = n` without checking `0 ≤ n ≤ maxLen`; meanwhile `witness.rs:1153–1165` drops `ArenaNew`, `PoolNew`, `PoolInsert`, `PoolRemove` entirely — so if a local `Arena`/`Pool` is created or mutated by `PoolInsert`/`PoolRemove`, its `lenVar` is never initialized or havocked in `CheckIr`!
- **Required spec fix (small, concrete):** In §1.1 (Stage 5.0b/5.0c), explicitly specify:
  1. Every `f.params` slot maps 1-to-1 to a `cf.params` entry (with non-scalar/non-len params like `Record`/`f64`/`bool` given a placeholder dummy `(varId, u32)` or filtered identically on both callee `cf.params` and call-site `args` so `cf.params.length == args.length` is an invariant), and clarify how `lenParams` `maxLen` bounds are discharged at call sites (either via `envWellTyped` on caller length vars + explicit `lenArgs` or by checking `0 ≤ arg ≤ maxLen` when `maxLen < u32::MAX`).
  2. Extend the `witness.rs` totality list in Stage 5.0c to include `ArenaNew` (`(flen lv 0)`), `PoolNew` (`(flen lv 0)`), `PoolInsert` / `PoolRemove` (`(havoc lv 0 i32::MAX)`), and `BuiltinCall` with `inout`/`out` scalar or container args (currently `witness.rs:1163` drops `BuiltinCall` completely — including cross-module `__modcall_*` calls that mutate `inout` buffers or `Arena`s!).

---

### 2. [Blocker] Three Unresolved Edge-2/Edge-3 Alignment Bugs That Directly Contradict Step 5.0 / Step 5.1 Claims
Verified directly in the current code — each one is either missed or mis-stated in the revised draft:

1. **Pilot `eval_pure.rs` vs. `emit_expr.rs` shift-mask discrepancy (RFC §1.1.2.4 mis-cites Pilot!):**
   - The RFC (§1.1.2.4) claims: *"mask shift count by `ty.bitWidth - 1` (`7` for `u8`, `31` for `u32`/`i32`, `63` for `u64`/`i64`), matching Pilot (`eval_pure.rs:64–65`) and `emit_expr.rs`!"*
   - **Code fact (`crates/laser-pilot/src/eval_pure.rs:73–74`):** Pilot currently masks BOTH `Shl` and `Shr` by **`& 63`** (not `bitWidth - 1`), and uses `(a as u64) >> ...` for `Shr` (logical right shift even for signed `i32`/`i64`, whereas `emit_expr.rs:320, 322` also casts to `uint32_t`/`uint64_t` logical right shift — AND in `Semantics.lean:86–87`, `a.toNat` clamps negative signed `a` to `0`!).
   - Fixing `Semantics.lean` to mask by `ty.bitWidth - 1` without also fixing `eval_pure.rs:73–74` (and clarifying signed `a` two's-complement bit conversion in `Semantics.lean` `band`/`bor`/`bxor`/`shl`/`shr`) will cause the 4th differential arm (`Semantics.lean == Pilot == C11`) to **diverge** on `u8`/`u32`/`i32` shifts and negative bitwise ops!
2. **`Sunfish` `--lean` cache bypasses `certify:` gates and mixes `v5` with `header_inline` / `emit-abi`!**
   - **Code fact (`crates/laser-sunfish/src/lib.rs:428, 473`):** `build_module_object_lean` hardcodes `certify_ok: true` and never enforces `certify: no_alloc, bounds_eliminated, no_trap` against Lean's `mask`! Worse, in `crates/laser-cli/src/main.rs:601–631, 775–783`, on a `--lean` build, `emit_inline_hdr` and `emit_abi_dir` emit from `m` AFTER `apply_lean_mask_fail_closed` (good), **except** when `laser build --release --lean` is run on Target A3 (`dispatch_arith_laser.lsr`), `build_module_object_lean` compiles a standalone `.o` with `header_inline: false` while `emit_inline_hdr` emits `header_inline: true` without any `v5` hash coverage of the inline header itself. For Step 5.2 (`ibex3` graduation), `laser build --release --lean` must honestly check `certify:` obligations against Lean's approved mask (not hardcode `certify_ok: true`!).
3. **Edge-3 Step 5.1 misses `emit_export_disjointness_checks` (`emit_expr.rs:128`) and `emit.rs:568, 1292, 1371` `requires:` guard pointer-wrap / short-circuit UB:**
   - Step 5.1 fixes `rt_h.rs:275` (`laser_ranges_disjoint`), which is good — **but `emit_expr.rs:128` duplicates the exact same wrapping pointer addition bug inline**:
     `({p1}) < ({p2}) + ({s2}) && ({p2}) < ({p1}) + ({s1})` (plus `l_i.len * sizeof(T)` in `emit_expr.rs:89, 97` without `laser_mul_size_ok`!). It should call the fixed `laser_ranges_disjoint` + `laser_mul_size_ok` directly instead of duplicating an insecure expression.
   - Similarly, `emit_contract_expr` is used not just at `@export_abi` entry (`emit.rs:568`) but also at call-site `requires:` guards (`emit.rs:1292, 1371`), and returns a single C expression string — whereas checked arithmetic (`laser_i32_add_checked`) requires out-param statements or statement-safe helpers (and must preserve short-circuit `&&`/`||` inside `requires: (b != 0) && ((a / b) <= 10)`!). Step 5.1 should explicitly note using helper functions or statement lowering so short-circuit `requires:` guards stay UB-free in strict ISO C11 (no GNU statement-expressions `({ ... })`).

---

### 3. [Blocker] Step 5.3 Freestanding `wasm32` Spike Has an Unchecked `LASER_RT_H` & ABI Gap on `examples/slab_scan.lsr`
**Verified directly in `examples/slab_scan.lsr:3–16`, `crates/laser-emit-c/src/rt_h.rs:24, 279, 393`, and `crates/laser-emit-c/src/emit.rs:554`:**
- Step 5.3 commits to compiling **`examples/slab_scan.lsr`** and **`std/sha256.lsr`** via `clang --target=wasm32 -nostdlib -ffreestanding -O3 ... -DLASER_FREESTANDING` and running Node.js 24 `WebAssembly.instantiate` parity.
- Two concrete snags in the code right now:
  1. **`examples/slab_scan.lsr` has `score: f64` (`MessageRow`) and `in min_score: f64` (`filter_messages`)**, plus `SlabView[MessageRow]` and `out out_ids: Slice[u64]` passed as **C structs by value** (`LaserSliceU64`, `SlabView_MessageRow`, `LaserFixed_u8_32` returned by value in `std/sha256.lsr:194`!). Under the C ABI for `wasm32`, multi-word structs (`{ ptr, len }`) passed by value are lowered to **indirect stack-pointer arguments** (or scalarized differently across Clang flags), and `filter_messages` has an `out` slice parameter + `sum_prefix` isn't `@export_abi` (`static` linkage in `emit.rs:476` won't even be exported by `-Wl,--export-all`!). Neither `filter_messages` nor `sum_prefix` in `examples/slab_scan.lsr` has `@export_abi`!
  2. **`emit.rs` emits `memcpy` / `memset` directly in generated C code** (e.g., `emit.rs:554` `memset`, `rt_h.rs` `memcpy` in `laser_read_*_le` / `laser_i32_*_wrap` / `laser_f64_to_bits`, and Clang `-O3` itself can synthesize calls to libc `memcpy`/`memset` for struct copies like `LaserFixed_u8_64` in `std/sha256.lsr`!). Under `-nostdlib -ffreestanding`, LLVM's `wasm-ld` will **fail to link** with `undefined symbol: memcpy` / `memset` unless the freestanding runtime either exports tiny C `memcpy`/`memset` definitions under `#ifdef LASER_FREESTANDING` or links a freestanding shim (note: `__builtin_memcpy` lowers to `memory.copy` ONLY with `-mbulk-memory`, or falls back to an external `memcpy` call!). Also `std/sha256.lsr` uses `FixedArray[u8, 64]` and `FixedArray[u32, 64]` stack allocations + `verify_hmac_sha256_hex` (`@export_abi` taking 3 `LaserSliceU8` structs), so the Node.js 24 harness needs a defined linear-memory calling convention (either a tiny C wasm-export shim taking `(ptr, len)` scalar pairs or documented wasm32 C-ABI marshalling).
- **Why this matters for the RFC:** This is easy to resolve cleanly (add `LASER_FREESTANDING` `memcpy`/`memset` or `-mbulk-memory`, clarify `@export_abi` or thin wasm-export C harness for `slab_scan` & `sha256`), and calling it out now keeps Step 5.3 strictly within its **1-day spike budget** instead of discovering linker/ABI friction mid-spike.

---

## Minor Observations (Non-Blocking)
- **Step 5.0 `checkStmts_eval_sound` return-value statement:** In §1.1.4's code sketch, `.ret rv o' ρ' => ∀ ei ∈ res.ensOk, ensuresHolds fn ei rv ρ'` should also enforce `envWellTyped fn ρ'` (or specify `rv` is wrapped / matches `fn.retTy`), and `forCounted`'s `bodyDoesNotAssign` must also reject `havocVars` inside `.call` modifying `iv` or `exprVars endE` (and `sliceTail`/`sliceTake`/`fixedLen` writing `iv` or `endE` vars, if `VarId`s share one namespace).
- **Step 5.2 `ibc_decode.lsr:545`:** Verified in code: line 545 is `let mid: u32 = lo +% ((hi -% lo) / 2)`. That's an unsigned `/ 2` (`div` by positive constant `2`); checking why `verify_t1` left a residual there (likely `verify_t1` vs `Checker.lean` or `div` constant check) looks very clean and well-scoped.
- **`NOT-DOING.md` scope reset:** Verified in `rules/NOT-DOING.md:211–224` — adding a brief scope-movement note for freestanding C11→`wasm32` via system Clang (no custom backend) is clean and consistent with the repo's process rules.

---

## Verdict

**Ready with minor fixes** — **Confidence: 88 / 100**

The revised Phase 5 strategy (dropping `exact-svg-filter`, dropping the C11 text parser, replacing A3 `preserve_none` with an honest inline-dispatch gate, and centering the phase on oracle-indexed `CheckIr` big-step soundness + surgical Edge-3 UB closure + `ibex3` graduation + a detached 1-day `wasm32` spike) is cohesive, honest, and directly grounded in the codebase. Fixing the three concrete technical gaps above before implementation—(1) uniform `fn.params`/`lenParams`/`args` arity & `maxLen` alignment plus `ArenaNew`/`Pool*`/`BuiltinCall` totality in `witness.rs`, (2) `Pilot` shift-mask parity (`eval_pure.rs:73–74`), `Sunfish` `--lean` `certify:` enforcement, and `emit_export_disjointness_checks` / short-circuit `emit_contract_expr` alignment, and (3) freestanding `wasm32` `memcpy`/`memset` + struct-ABI harness clarity for `slab_scan`/`sha256`—will make execution smooth with no architectural surprises.
