# Blind Panel Review — Neon Seat (Pass 1)

**Document reviewed:** [LLP 0019](../0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md) & [LLP 0019.000](../0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md)
**Seat:** Neon (`self` blind read-only subagent, conversation `7cdad94d-ef79-4ff3-849a-c72f8dc909e4`)
**Date:** 2026-12-11
**Input artifact:** [`0019-phase-5-plan.pass1.panel-input.md`](0019-phase-5-plan.pass1.panel-input.md)

---

## Fundamental Issues (Most Serious First)

### 1. `Semantics.lean` and `Checker.lean` have structural soundness bugs that either make `checkModuleMask_bigstep_sound` unprovable as written or render a proof against the current `Semantics.lean` vacuous/dishonest

**Issue.** Direct inspection of `lean/LaserCheck/LaserCheck/{Semantics,Checker,Soundness}.lean` and `crates/laser-verify/src/witness.rs` shows at least six load-bearing mismatches between `Checker.lean`, `Semantics.lean`, and real Laser/C11 execution — not just the `opaque` caveat mentioned in §1.1:

1. **Unchecked wrap/narrowing in `applyAssignHyps` (`Soundness.lean:645`, `Checker.lean:265–281`).** `applyAssignHyps_sound` currently cheats with an unproved side hypothesis `hWrapEq : ∀ le, linearizeWithWrap ... = some le → wrapTy ty v = v`. In `Checker.lean:268–277`, `linearizeExact` accepts any `var`, `lit`, or `add`/`sub` without verifying `v ∈ [ty.minVal, ty.maxVal]` for the destination `ty`! Example: `dst : u8 := x` where `x : u32 = 300`, or `dst : u32 := lit (-1) u32`, or `iv` in `forCounted` (`Semantics.lean:187,194` wraps `sv`, whereas `Checker.lean:374` shifts `iv` by `+1` in unbounded `Int` without proving `iv + 1 ≤ ivTy.maxVal` — for `for i in 0 .. u32::MAX` or `i32::MAX`, `sv + 1` wraps in C11/Pilot!). Big-step induction cannot discharge `hWrapEq` unless `Checker.lean` enforces type/range compatibility or proves `ty.minVal ≤ le ≤ ty.maxVal`.
2. **Unsound `Call` semantics & postcondition substitution (`Semantics.lean:207–227`, `Checker.lean:395–419`).**
   - `Semantics.lean:207` ignores `havocVars` (`_`) and never updates `inout`/`out` caller variables — so a theorem over `Semantics.lean` wouldn't even test havoc soundness! Worse, `witness.rs:1001–1012` only adds `Ty::Scalar` to `havocVars` and completely omits `Arena`/`Pool` `lenVar`s passed `inout` (contrast `crates/laser-verify/src/lib.rs:193` which explicitly tests `inout Arena[u8]` havoc in `verify_t1`!).
   - `Checker.lean:406–416` appends `calleePost` **after** `havocVars`, substituting actual `args` into `cf.ensures`. If `dst` or any `inout` var in `havocVars` also appears in `args` (e.g., `x = f(x)`), `calleePost` equates the **new** `x` with `args` evaluated at the **new** `x` instead of the pre-call value!
   - `Checker.lean:411` hardcodes `ScalarTy.u32` for `rv`, `Semantics.lean:216` drops `cf.lenParams` and does not check `params.length == vals.length` or parameter type ranges, and `Semantics.lean:211` collapses all argument traps into `.trap (some sid) .overflow` instead of preserving the argument's own `SiteId` (so a certified call-site `sid` can still trap in `Semantics.lean` if an uncertified arg expression traps!).
   - `Checker.lean:413` adds `calleePost` even when `rOk == false`! If `cf.requires` fails at runtime (`Semantics.lean:218`), the call traps at `sid`; if `rOk == false`, `sid` is unapproved, so execution stops at the trap — **except** `witness.rs` emits `CheckIr` where `rOk` is only proved for linear `requires` and non-linear `requires` drop silently (`witness.rs:1320–1325` drops non-linear `req`s from `reqs_s`, meaning `Semantics.lean` won't trap on a violated non-linear `requires` even though `cf`'s body assumed it — wait: in `Checker.lean` `cf` also only gets `reqs_s`, so that part stays consistent within `CheckIr`, **but** `witness.rs:1025` only passes `after_hyps` without `calleePost` today, whereas `Checker.lean` actually adds `calleePost`).
3. **`ForCounted` `endE` re-evaluation & `continue` semantics (`Semantics.lean:181–194`, `Checker.lean:367–382`).**
   - `Semantics.lean:182` evaluates `endE` ONCE on entry and recurses with `.lit ev ivTy`, whereas `Checker.lean:372,377` re-assumes `iv < endE` and `¬(iv < endE)` at every iteration and exit — unsound if the loop body mutates any variable mentioned in `endE` (because `endE` in `emit.rs:1144` is cached in `_end_tmp`, NOT re-read, so `iv < endE` in post-body `ρ` is false if `endE`'s variable changed!).
   - `Checker.lean:373` passes `contCut := some headCut` to `forCounted`'s body, and `Checker.lean:437–441` checks `contStmt` directly against `headCut` **without** the `shiftVarInIneq iv 1` increment — whereas `Semantics.lean:189–190` increments `sv + 1` on `.cont`! That is a direct soundness bug in `Checker.lean` for any `for` loop containing `continue`.
   - `Semantics.lean:190` passes `sv + 1` as `.lit (sv + 1) ivTy` while `e2` may have modified `iv` inside the body (if `iv` is assignable) or wrapped `iv`.
4. **Deterministic `opaque` & `Cond.opaque` (`Semantics.lean:43,92`).** `evalCond ρ .opaque` always returns `some (.inr false)`! Any proof over `evalStmts` as currently written **never executes the `then` branch of any `if opaque`** (including every `Match` / non-linear `if` / `SwitchInt` multi-value arm lowered to `opaque`!) and **never enters any `while opaque` loop body**. A "big-step soundness theorem" proved against `evalCond ρ .opaque = false` would be formally true while leaving `then` branches and opaque `while` loops completely unproved!
5. **Alias / missing-statement gaps in `CheckIr` (`Checker.lean:322–350`, `witness.rs:1096–1166`).**
   - `sliceTail`/`sliceTake` (`Checker.lean:326–350`): if `dstLen == srcLen` (rebinding `s = s.tail(off)`), `dropVar dstLen hyps` runs, then `mkLe dstLen (srcLen - off)` asserts `dstLen == dstLen - off` (forcing `off == 0`, contradictory when `off > 0`!).
   - `witness.rs:1096–1102` (`IrStmt::Match`) serializes arms **and discards their emitted `CStmt`s** (`let _ = self.ser_stmts_with_breaks(...)`), allocating `SiteId`s that never appear in `ModIr`! Meanwhile `witness.rs:1154` silently ignores `IrStmt::ArenaPush` (which mutates `arena.len`!) — meaning `CheckIr` thinks `arena.len` is unchanged across `arena.push(...)`! (And in `witness.rs:588–599`, `SliceStore` drops `value`'s `CExpr` after allocating its `SiteId`s, so any arithmetic site inside `value` is unreachable in Lean!)
   - `Checker.lean:196–205` checks `CExpr.neg` only for `ty.minVal + 1 ≤ ie` (fine for signed), and `lean_mask.rs:261–267` sets `unchecked` on `UnaryOp::Neg`, **yet `emit_expr.rs:227–242` ignores `unchecked` on `UnaryOp::Neg` completely** (harmlessly conservative, though inconsistent with the bijection story).

**Why it is fundamental.** Step 5.0 is pitched as closing the "critical honesty gap" with an unassailable end-to-end PCC theorem. Proving `checkModuleMask_bigstep_sound` against a `Semantics.lean` where `Cond.opaque` is always `false`, `call` ignores `havocVars`, and `witness.rs` silently drops `ArenaPush` length mutations and `Match` bodies would replace an honest gap with a **misleading theorem**.

**What to do instead.** Before writing `BigStepSoundness.lean`, upgrade `Semantics.lean` to a **relational / oracle-indexed big-step semantics** (parameterized by an arbitrary `Oracle` stream supplying any in-range `Int` for `.opaque ty`, any `Bool` for `Cond.opaque`, and arbitrary in-range values for `havocVars`), fix the 4 real `Checker.lean` bugs above (`applyAssignHyps` width check, `forCounted` `continue` + immutable `endE` binding, `call` pre-call arg eval + `havocVars` ordering + arg trap `SiteId` propagation, `sliceTail`/`sliceTake` self-alias), and fix `witness.rs` (`ArenaPush` length havoc, `Match` lowering, `SliceStore` value expression, `inout` container len havoc). Keep a thin deterministic wrapper (`defaultOracle`) for the 4th differential arm.

---

### 2. `exact-svg-filter` is structurally mismatched with Laser v2's current type system, runtime, and FFI — it will force either a fake "codec-only" rewrite or unplanned compiler expansion

**Issue.** Reading `/home/ccheever/projects/exact/svg-filter/src/lib.rs` (553 LOC) directly shows why the RFC's Step 5.2 claim ("Port `exact-svg-filter` ... into pure Beam ... achieving 100% Lean certification and bit-for-bit wire compatibility") hides four concrete blockers in the actual Laser compiler:

1. **Laser v2 barely implements `f32`!** Direct grep across `crates/` shows:
   - `rt_h.rs:43–52` has **no `LaserSliceF32` / `LaserMutSliceF32`** (`ffi.rs:39` silently falls back to `LaserSliceU8` for `Slice[f32]`!).
   - `crates/laser-pilot/src/lib.rs:24` stores all floats in `Val::Float(f64)` (not `f32`), so Pilot arithmetic does `f64` rounding instead of `f32` rounding — breaking 4-arm bit-for-bit parity on `reach()` and float ops!
   - Laser has **no `f32` bitcast/math intrinsics** (`f32_to_bits`, `f32_from_bits`, `is_finite`, `is_nan`, `abs`, `fract`, `f32_to_u32` — `lib.rs:222,240,261,383,514,545,551` depend heavily on `v.is_finite()`, `v.fract() == 0.0`, `v.is_nan()`, `v.abs()`, `f32::NAN`, `v as u16`, `n as f32`!).
2. **`exact-svg-filter` is NOT a `no_alloc` Tier-1 kernel — it is a heap-allocating recursive/nested AST (`Vec<Primitive>` containing `Vec<f32>`, `Vec<Input>`, `Box<[Transfer; 4]>`, `Box<Convolve>`, `Box<Lighting>`).**
   - Look at `svg-filter/src/lib.rs:50–150, 200–206, 393–535`: `Filter::decode(&[f32]) -> Option<Filter>` allocates a `Vec<Primitive>` where each `Primitive` can hold variable-length `Merge(Vec<Input>)`, `ComponentTransfer(Box<[Transfer; 4]>)` with 4 variable-length `Vec<f32>` tables, or `Convolve(Box<Convolve>)` with `Vec<f32>` kernel.
   - Its actual callers in `exact` (`host/svg-raster/src/abi.rs:51`, `host/svg-raster/src/filter.rs:9`, `kernel/src/svg/filter.rs:9`) pattern-match directly on Rust `Filter`, `Primitive`, `Op`, `Transfer`, `Convolve`, `Lighting`.
   - Laser v2's `no_alloc` Tier-1 subset cannot represent nested `Vec`/`Box` sum trees (`Arena[T]` uses `malloc`/`realloc` in `rt_h.rs:448–455` and cannot run under `-nostdlib` freestanding `wasm32` without an allocator!). So a Laser `no_alloc` port of `exact-svg-filter` can only build a **flat validator / caller-buffered arena decoder** with a totally different API that `exact` itself cannot drop in without rewriting `svg-raster` and `kernel`.
3. **The RFC's freestanding `clang --target=wasm32` command fails out of the box on this host.**
   - Tested directly (read-only): `~/.elan/toolchains/leanprover--lean4---v4.36.0/bin/clang --target=wasm32 -nostdlib -ffreestanding` fails immediately with `fatal error: 'stdint.h' file not found` (the Lean-bundled Clang 23.1.1 ships without target/resource C headers for `wasm32`, whereas system `clang 18.1.3` compiles `-ffreestanding` with `<stdint.h>`).
   - Furthermore, `rt_h.rs` unconditionally `#include <string.h>` (line 24), `#include <math.h>` (line 279, calling `trunc`/`fmod`/`isfinite`), and `#include <stdlib.h>` (line 393, calling `malloc`/`realloc`/`free`), and `emit.rs` emits `memcpy`/`memset`/`memcmp` — none of which exist under `-nostdlib` without providing freestanding shims (or `__builtin_memcpy`/`__builtin_memset` + a tiny `memcmp` loop + gating `<math.h>` and `<stdlib.h>`).
4. **Even as a verification benchmark, `exact-svg-filter` is low-signal for Tier-1 Octagons.** Almost every interesting invariant in `exact-svg-filter` is IEEE-754 float classification (`is_finite`, `fract == 0.0`, `NaN` sentinel for `Light::Spot`), NOT integer octagon bounds — and `exact-svg-filter` doesn't even have unit tests in its own crate (`Cargo.toml:16` has `test = false`; its tests live in `host/svg-raster/src/filter.rs`).

**Why it is fundamental.** Picking `exact-svg-filter` as the flagship Step 5.2 consumer either drags Phase 5 into ad-hoc `f32` language/Pilot/FFI expansion + wasm allocator work, OR produces a toy flat-validator port that `exact` cannot actually consume.

**What to do instead.** If you want a real freestanding native + `wasm32` prove-it target in Phase 5, pick a **zero-alloc integer/byte binary kernel** that actually fits Tier-1 Beam AND exercises Octagon/Lean proofs meaningfully — specifically **`snapback6-wire` zero-alloc strict wire validator/scanner + canonical `codec.rs`/`row.rs` (`CanonicalF64` bit validation + ascending field-number + length-prefixed big-endian framing, plus `std/sha256` chain hashing!)** exposed as a freestanding C11 + Wasm32 validation/codec kernel (usable from `snapback6-ffi` AND from `@expo/snapback6` TS/Wasm or conformance harness against `conformance/vectors/v1/wire_v1.json`), **OR** defer a second repo entirely until `ibex3` actually merges `feat/laser-phase2-optin` (see Open Question 3). If `exact` is chosen later, add proper `f32` (Pilot `Val::F32`, `LaserSliceF32`, `f32_to_bits`/`is_finite`) intentionally rather than as collateral damage.

---

### 3. Step 5.1's Clang 23 `preserve_none` / `musttail` gate tests an architecture that Target A3 (`ibex-vm/src/dispatch.c`) does not have

**Issue.** Direct inspection of `/home/ccheever/projects/ibex3-laser-optin/crates/ibex-vm/src/dispatch.c`, `dispatch_arith.inc.c`, and `targets/target_a3_dispatch/` proves that **neither `ibex-vm` nor `laser-emit-c` uses `preserve_none` or `musttail` anywhere**:
- `dispatch.c` is a single computed-goto function (`ibex_dispatch_enter`, lines 1188–1492) using `static void *const jt[256]` and `goto *jt[*ip]`.
- `targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr` has zero `tailcall` statements (`IrStmt::Tailcall` is not even emitted by `emit.rs` — it hits the `_ => {}` wildcard at `emit.rs:1453`!).
- `dispatch_arith_laser.h` emits `static LASER_ALWAYS_INLINE` helper functions (`laser_arith_binop_fast`, `laser_cmp_fast`, `laser_inc_and_jless_n_fast`) that inline straight into `dispatch.c`'s computed-goto blocks via `NUM_BINOP`/`NUM_UNOP` (`dispatch.c:1080–1120`) and `dispatch_arith.inc.c:225–289, 356–368`.
- Worse, notice a real bug/perf tax already visible in `dispatch.c:1080–1099`: in the Laser branch, `NUM_BINOP` passes `ArithFastResult _lr = {0};` by address (`&_lr`) to `laser_arith_binop_fast`, and on the `else` path (`inline_prim_to_f64`) it ignores Laser's own `prim_to_f64` and duplicates the C slow path. Meanwhile `dispatch_arith_laser.h:754–799` declares 46 zero-initialized locals inside `laser_arith_binop_fast` (counting on Clang SROA + inlining to fold them away).

**Why it is fundamental.** Gating `dispatch_arith_laser.lsr` on `musttail call preserve_nonecc` in emitted LLVM IR is **literally impossible without either (a) inventing a synthetic standalone tail-call demo unrelated to `ibex-vm`, or (b) rewriting `ibex-vm/src/dispatch.c` from computed-goto to tail-call threaded dispatch** (which is a major `ibex3` VM architecture change that touches all 4 `.inc.c` files and `build.rs`, outside Laser's scope fence). And gating on a synthetic benchmark while claiming Edge-4 closure for Target A3 would be theater.

**What to do instead.** Separate the two concerns honestly:
- **For `ibex3` graduation (Step 5.1):** Keep `dispatch_arith_laser.h` as `static LASER_ALWAYS_INLINE` inside `dispatch.c`, and write the **right** disassembly/perf gate for A3's actual architecture: compile `dispatch_harness.c` (and `ibex-vm`'s `dispatch.c`) with both system Clang 18 and Clang 23, and verify (1) zero calls to `laser_arith_*` remain un-inlined, (2) zero stack-spill regressions (`sub rsp` / callee-saved spills) in `L_add`/`L_inc_jless8` hot blocks vs. the C baseline, and (3) `m-loop` / `j1` throughput parity (`>= 99%` of hand-written C).
- **For `preserve_none` + `musttail`:** Only build `IrStmt::Tailcall` C11 lowering (`__attribute__((preserve_none))` + `__attribute__((musttail)) return ...`) and a Clang 23 `musttail call preserve_nonecc` gate if/when `ibex3` actually decides to move off computed-goto (or for a Laser-native VM/state-machine target) — do NOT tie it to A3 graduation.

---

### 4. Step 5.3's custom 1–2k LOC Core-C11 parser/lift-back validator is high-complexity, fragile, and solves Edge 3 from the wrong end

**Issue.** Step 5.3 proposes writing a standalone Rust parser for emitted C11 + a sidecar hint map to lift C11 back to `TypedIR`/`CheckIr` and verify 1-to-1 structural equivalence and guard soundness. Look at `crates/laser-emit-c/src/{emit.rs,emit_expr.rs,rt_h.rs}`:
- `emit.rs` + `emit_expr.rs` currently generate C11 directly by `writeln!` string formatting (`1,458 + 583` LOC). Writing a **second** 1–2k LOC string parser to reverse-engineer `writeln!` output (including `static const uint8_t _ndl_*`, short-circuit `_sc_*` blocks, `_rec_*`/`_sum_*` compound initializers, `laser_*_checked` helpers, pointer vs. value `->`/`.` syntax, `switch`, `for`, `while(1)`, `_laser_trap:` goto cleanup) creates a tightly coupled mirror of `emit.rs` written by the same codebase in the same language (Rust).
- **Worse, look at what it STILL trusts:**
  1. `rt_h.rs` (`696` LOC of hand-written C11 helpers — e.g., `laser_ranges_disjoint`, `laser_i64_mul_checked`, `laser_f64_to_js_i32`, `laser_arena_*`, `laser_pool_*`). Look at `rt_h.rs:275`: `(sa + a_bytes <= sb) || (sb + b_bytes <= sa)` can wrap `uintptr_t` near the top of the address space! Look at `emit_expr.rs:545–569`: `emit_contract_expr` emits raw signed `+`/`-`/`*`/`/`/`<<`/`>>` inside `@export_abi` `requires:` checks with **no overflow/divzero/shift guards** (so a malicious C caller passing `a = INT32_MAX, b = 1` to `requires: a + b <= 10` triggers C11 signed-overflow UB in the entry guard itself!). Look at `emit_expr.rs:326–336`: unchecked `i32` `+`/`-` emits raw `((l) + (r))`, which is UB-free ONLY if `CheckIr` proved no overflow, **and** unchecked `u8` `+` promotes to `int` in C11 without `(uint8_t)` cast unless assigned!
  2. `TypedIR -> CheckIr` lowering (`witness.rs`, `1,423` LOC) — which is ALREADY part of Edge 2/3 and currently has the `Match`/`ArenaPush`/`SliceStore` drops noted in Issue #1! A lift-back validator checking C11 against `CheckIr` or `TypedIR` won't catch `witness.rs` drift unless it validates `TypedIR <-> CheckIr` too, and checking C11 against `TypedIR` doesn't close the `TypedIR -> CheckIr` gap at all!

**Why it is fundamental.** A custom C11 text parser + sidecar hint map is the worst point on the assurance-per-LOC curve: high maintenance burden (every `emit.rs` change breaks the parser), same-author Rust TCB, and blind to both `rt_h.rs` UB and `TypedIR -> CheckIr` lowering bugs.

**What to do instead.** Either defer Edge 3 to Phase 6, OR if doing Edge 3 in Phase 5, use a **materially simpler and higher-assurance design**:
1. **Refactor `laser-emit-c` into a small typed `CoreC` AST + tiny deterministic pretty-printer (~200 LOC)**, and make the **Lean checker itself (or a tiny Lean-verified emitter/validator from `CheckIr` directly to `CoreC`)** own the Tier-1 kernel lowering — or validate `CoreC` AST directly against `CheckIr` + `approvedSites` without ever parsing C strings!
2. Pair that with **two immediate, zero-parser Edge-3 bug-killers** that catch real bugs right now:
   - Fix `emit_contract_expr` UB (`emit_expr.rs:545–569`) and audit `rt_h.rs` under Clang `-fsanitize=undefined,address,integer` (including `-fsanitize=unsigned-integer-overflow` on non-wrap helpers) + exhaustive property harness on every `rt_h.rs` helper.
   - Audit `TypedIR -> CheckIr` (`witness.rs`) totality and add a **4th-arm differential test over `Semantics.lean` vs. `Pilot` vs. `Native -O3`** on *every* Lean-certified module (including `Match`, `SwitchInt`, `Call`, `SliceTail`, `ForCounted`, `Arena`), which directly catches `TypedIR <-> CheckIr` semantic drift that C11 lift-back cannot see.

---

### 5. Phase 5 bundles four unrelated bets (formal proof rewrite, `ibex3` graduation, new `wasm32` target + `exact` port, and a new Edge-3 C11 parser) with no forcing dependency between them

**Issue.** Track 4 in LLP 0019 / LLP 0019.000 tries to do almost all of Track 1 (Steps 5.0 + 5.3) AND all of Track 2 (Steps 5.1 + 5.2) in one phase. Once you account for the real code-level blockers discovered above:
- **Step 5.0** requires fixing `Semantics.lean` (relational/oracle semantics), `Checker.lean` (4 real soundness fixes), `witness.rs` (`Match`/`ArenaPush`/`inout` havoc + A1/A2 `WhenIs`/`ensures` coverage), and proving `BigStepSoundness.lean` (`0 sorry`, `leanchecker` + `nanoda_bin`).
- **Step 5.1** requires closing A2's `ibc_header` (`41/72`), `ibc_decode` (`13/57` + line 545 `Div`), and `ibc_cfg` (`20/62`) Lean gaps (`191` sites total, with heavy Tier-2 `Arena`/`Pool` + bitmask + wrapping arithmetic!), resyncing `ibex3-laser-optin`, and running real `ibex3` benchmarks + disassembly checks.
- **Step 5.2** (as proposed with `exact-svg-filter`) would require `f32` compiler/Pilot/FFI support, freestanding `rt_h.rs` without libc/libm, `wasm32` toolchain header handling, AND porting a heap-allocating recursive AST.
- **Step 5.3** adds a 1–2k LOC C11 parser/validator on top of an emitter that Step 5.2 is actively changing for freestanding `wasm32`!

**Why it is fundamental.** Trying to land all four in one phase guarantees either shallow shortcuts (e.g., proving `BigStepSoundness` over broken deterministic `opaque`, or writing a toy `exact-svg-filter` validator instead of a real drop-in crate, or shipping a brittle regex-level C11 parser) or unbounded phase creep. Worse, Step 5.3 (C11 lift-back) is directly destabilized by Step 5.2 (changing C11 emission for freestanding `wasm32`).

**What to do instead.** Cut Phase 5 to a **sharp 2-pillar phase** and explicitly defer the rest to Phase 6:
- **Pillar A (Steps 5.0 + 5.1 — Close Edge 2 for real & graduate `ibex3`):** Fix `Semantics.lean`/`Checker.lean`/`witness.rs`, prove genuine relational `checkModuleMask_bigstep_sound` (`leanchecker` + `nanoda_bin`), close Target A1/A2/A3 `--lean` certification (or explicitly fence A2's Tier-2 `Arena`/`Pool` sites if `ArenaPush` modeling isn't justified yet — be honest rather than silently ignoring `ArenaPush`), fix `emit_contract_expr` UB, and make `ibex3-laser-optin` PR-ready with honest inline-dispatch disassembly & benchmark parity.
- **Pillar B (Step 5.2 — Freestanding `--target=wasm32` + ONE genuinely Tier-1-fit consumer):** Clean up `rt_h.rs` for freestanding Tier-1 C11 (`no_alloc`, zero `<stdlib.h>`/`<math.h>`/`<string.h>` dependency using `__builtin_memcpy`/`__builtin_memset` + Clang 18/23 resource headers), add a Node 24 Wasm differential arm, and port a **truly Tier-1-shaped** binary wire/validation kernel (recommended: `snapback6-wire` zero-alloc strict frame/row validator + canonical codec core, NOT `exact-svg-filter`).
- **Defer Step 5.3 (Edge-3 Core-C validation) to Phase 6**, redesigned around a typed `CoreC` AST (not a C text parser) after freestanding C11 settles.

---

## Explicit Answers to the 5 Open Questions (LLP 0019.000 §3)

### Q1. Ordering & Scope
**Too broad and mis-scoped at Steps 5.1 (preserve_none), 5.2 (`exact-svg-filter`), and 5.3 (C11 lift-back).**
- **Keep first:** **Step 5.0 (Relational Big-Step Soundness)** — yes, do this FIRST before adding any new targets or consumers, because fixing the real `Checker.lean`/`witness.rs` bugs (Issue #1) protects every downstream `--lean` artifact including `ibex3`.
- **Keep second, rescoped:** **Step 5.1 (`ibex3` graduation)** — drop the inapplicable `preserve_none`/`musttail` gate on A3 and replace it with an inline-dispatch spill/throughput gate on `dispatch.c` + `dispatch_harness.c`. Also decide upfront whether A2's `Arena`/`Pool` (`ibc_cfg`) gets sound `ArenaPush` length-havoc modeling in Lean or stays honestly partial-certified with runtime bounds checks on `ArenaGet`.
- **Keep third, re-targeted:** **Step 5.2 (Freestanding `wasm32` + 1 real consumer)** — swap `exact-svg-filter` for a Tier-1-native integer/byte wire kernel (see Q3), and fix `rt_h.rs` freestanding compilation (including the missing `stdint.h` in elan's Clang 23).
- **Cut / Defer to Phase 6:** **Step 5.3 (Core-C lift-back parser)**. Replace its Edge-3 budget in Phase 5 with two small, high-leverage fixes: `emit_contract_expr` signed-overflow/divzero UB fix + UBSan/property audit of `rt_h.rs`.

### Q2. Big-Step Soundness (`5.0`) Pitfalls in `Semantics.lean` / `Checker.lean`
**Yes — six concrete traps verified directly in code (detailed in Issue #1):**
1. **`Cond.opaque` (`Semantics.lean:92`) always returns `false`**, and **`CExpr.opaque` (`Semantics.lean:43`) always returns `ty.minVal`**. As written, any theorem over `evalStmts` is vacuous on `then`-branches of opaque `if`s and bodies of opaque `while` loops! Fix: parameterize `evalExpr`/`evalCond`/`evalStmts` by a nondeterministic `Oracle` (or relational `Prop` step) quantifying over ALL in-range ints and ALL booleans.
2. **`applyAssignHyps` (`Checker.lean:265–281`, `Soundness.lean:645`) assumes `wrapTy ty v = v` (`hWrapEq`) without checking it!** Any narrowing assignment (`u8 := u32`) or unguarded `add`/`sub` RHS breaks `applyAssignHyps_sound`. Fix: either check `[ty.minVal, ty.maxVal]` certs (just like `WrapAdd`) or require `rhs` type == `dst` type (after proving checked ops stay in range) and forbid bare `lit` out-of-range.
3. **`ForCounted` (`Semantics.lean:181–194`, `Checker.lean:367–382`):**
   - `contStmt` in a `forCounted` body checks `headCut` **without** shifting `iv` by `+1`, while `Semantics.lean:189` increments `sv + 1` on `.cont` — **unsound**.
   - `Semantics.lean` freezes `endE` once on entry, whereas `Checker.lean` re-uses `endE` in `guardHyps`/`normExitHyps` — **unsound** if the body modifies a variable occurring in `endE`.
   - `Checker.lean:374` shifts `iv` by `+1` in unbounded `Int`, whereas `Semantics.lean:187` wraps `sv + 1` via `wrapTy ivTy` — **unsound** if `endE == ivTy.maxVal` (well, if `sv < ev ≤ ivTy.maxVal`, then `sv + 1 ≤ ivTy.maxVal`, which IS provable ONLY if `ivTy.minVal ≤ sv` and `ev ≤ ivTy.maxVal` are tracked!).
4. **`Call` (`Semantics.lean:207–227`, `Checker.lean:395–419`):**
   - `Semantics.lean` ignores `havocVars` completely; `witness.rs:1001–1012` omits `inout` `Arena`/`Pool` `lenVar`s from `havocVars`.
   - `Checker.lean:415–416` adds `calleePost` AFTER havoc, allowing `dst` or a havocked `inout` var in `args` to refer to post-call values instead of pre-call values.
   - `Semantics.lean:211–213` overwrites argument expression trap `SiteId`s with the call's `sid`, breaking site-precise trap attribution.
   - `Semantics.lean:215–216` leaves `cf.lenParams` at `0` instead of binding them from args and does not enforce `cf.params.length == vals.length`.
5. **`SliceTail`/`SliceTake` (`Checker.lean:322–350`):** Unsound when `dstLen == srcLen` (`dropVar dstLen` then `dstLen == srcLen - off` asserts `off == 0`, deriving False on `off > 0`!). Fix: require `dstLen ≠ srcLen` in `Checker.lean` (or use `shiftVarInIneq` / reject self-alias).
6. **`TypedIR -> CheckIr` soundness gaps (`witness.rs`):** `IrStmt::ArenaPush` is silently dropped (`witness.rs:1154`) without havocing `arena.len`; `IrStmt::Match` drops emitted arm `CStmt`s (`witness.rs:1100`) while still incrementing `next_site`; `IrStmt::SliceStore` drops `value`'s `CExpr` (`witness.rs:591`). Even a 100%-sound Lean theorem over `CheckIr` is undermined if `witness.rs` drops state mutations!

### Q3. Real Consumer Choice (`5.2`)
**Ranking of the four options (after reading `exact/svg-filter/src/lib.rs`, `exact/num/src/lib.rs`, `snapback6/crates/wire/src/{codec,row}.rs`, and `snapback6/AGENTS.md`):**

1. **Best single-phase focus if risk-averse: Finish `ibex3` graduation first, then ONE zero-alloc integer/byte wire kernel from `snapback6-wire` (strict binary frame/row validator + `CanonicalF64` + SHA-256 chain hash) compiled to BOTH native C11 and freestanding `wasm32`!**
   - Why `snapback6-wire` (zero-alloc validation/streaming decode + canonical `f64` bit checks + big-endian framing + `std/sha256`) beats `exact-svg-filter`:
     - Pure integer + byte-slice + `f64` bit-level logic — **zero `f32` compiler gap**, **zero nested `Vec<Box<...>>` AST**, **high Octagon/Lean bounds-check density** (multi-level length-prefixed framing, ascending `field_number` checks, `MAX_*` caps, big-endian `u16`/`u32`/`u64`/`i64` reads), and immediately reuses Laser's already-certified `std/sha256.lsr`!
     - Respects `snapback6/AGENTS.md` Hard Invariant #1 (`#![forbid(unsafe_code)]` on core crates): it lives cleanly behind `snapback6-ffi` (which already exists as the isolated C11 FFI leaf!) and/or as a standalone Wasm/JS validation oracle tested byte-for-byte against `snapback6/conformance/vectors/v1/wire_v1.json` + `cargo test -p snapback6-wire`!
     - Caveat: be honest about scope — port the **zero-alloc validator + streaming cursor/encoder** for `codec.rs` + `row.rs` (`CanonicalF64`, `Row`, `SyncRequest`, `SyncReply`), NOT the `BTreeMap`/`String`/`Vec` Rust ownership types.
2. **Runner-up: `exact-num` (`parse_f64` decimal-to-float parser only, ~300 LOC subset of `exact/num/src/lib.rs`).** Also zero-alloc, pure integer/byte + `f64` bits, genuinely wasm-size-critical (its whole raison d'être in `exact` is saving 10–33 KB of wasm!), and exercises real big-int / array bounds in Lean. However, `exact-num` uses `u128` (`lib.rs:8`) which Laser doesn't have yet, AND enforces `#![forbid(unsafe_code)]`, so it would need `u64x2` emulation and couldn't drop into `exact-num` via Rust FFI without an unsafe boundary.
3. **Worst choice right now: `exact-svg-filter`.** Heavy `f32` (`is_finite`/`fract`/`abs`/`NaN`) + nested heap `Vec`/`Box` sum tree + low bounds-check verification signal + cannot replace `exact-svg-filter` in `exact` without rewriting `svg-raster`/`kernel`.
4. **Staying 100% on `ibex3` until merge** is also defensible and cleaner than forcing a bad consumer — only add Step 5.2 in Phase 5 if you pick a genuinely Tier-1-shaped kernel like the `snapback6-wire` validator/codec (plus freestanding `wasm32`).

### Q4. Edge-3 Lift-Back (`5.3`) vs. Alternatives
**A 1–2k LOC custom Rust Core-C text parser is the wrong design — defer it to Phase 6 and redesign around a typed `CoreC` AST (or Lean-verified emitter).**
- Against existing 3-arm differential fuzzing + `edge3_matrix` + `LASER_TRAP_UNSOUND_DELETION`: a C11 text parser **would** catch static codegen omissions on rare/unhit branches that fuzzing misses, **but** writing a reverse-parser for `writeln!` C strings in the same Rust codebase is fragile, doubles maintenance on every `emit.rs` change, and completely misses two bigger real Edge-3 holes we just found in code:
  1. `emit_contract_expr` (`emit_expr.rs:545–569`) emits unguarded C11 signed `+`/`-`/`*`/`/`/`<<`/`>>` (direct UB on adversarial `@export_abi` inputs!).
  2. `rt_h.rs` (`696` LOC, e.g. `laser_ranges_disjoint` pointer-wrap at line 275) and `witness.rs` (`TypedIR -> CheckIr` drops of `ArenaPush`/`Match`/`SliceStore` value).
- **Materially simpler design for Phase 6:** Split `laser-emit-c` into `(TypedIR -> small CoreC AST)` + `(tiny ~200 LOC CoreC printer)`. Then either validate `CoreC` AST directly against `CheckIr` + Lean's `CheckMask` (zero C parsing!) or — better still — emit Tier-1 `CoreC` from a small Lean-verified compiler pass over `CheckIr` (reusing `BigStepSoundness.lean`!). Checking LLVM IR is strictly harder because Clang optimizations destroy structural correspondence.

### Q5. Clang 23 `preserve_none` (`5.1`)
**`musttail`/`preserve_none` is the wrong test for A3 as currently architected.**
- `ibex-vm/src/dispatch.c` is a single computed-goto function (`IBEX_USE_CGOTO`), and `dispatch_arith_laser.h` emits `static LASER_ALWAYS_INLINE` functions (`emit.rs:472`) with zero tail calls. `ibex-vm` gets **zero** benefit from `preserve_none`/`musttail` unless `dispatch.c` itself is converted to tail-call threaded dispatch across all opcode handlers (`dispatch_{arith,obj,call,shared}.inc.c`) — which is a major `ibex3` VM rewrite, not a Laser compiler gate.
- Even more importantly, `emit.rs` does not even implement `IrStmt::Tailcall` (`emit.rs:1453` silently drops it!).
- **What Step 5.1 should gate instead:** Verify on real `dispatch.c` + `dispatch_harness.c` (compiled with Clang 18 and Clang 23) that (a) every `laser_*_fast` handler inlines completely into `ibex_dispatch_enter`, (b) hot arithmetic/loop-counter blocks (`L_add`, `L_inc_jless8`) have zero extra stack spills vs. the hand-written C baseline (and consider returning `ArithFastResult` by value or checking SROA on `&_lr` + `laser_arith_binop_fast`'s 46 locals), and (c) live `ibex3` `m-loop`/`j1` benchmarks match hand-written C within noise. Save `preserve_none` + `musttail` for when `IrStmt::Tailcall` is actually lowered and a real tail-call threaded consumer exists.

---

## Overall Verdict & Confidence

- **Verdict:** `Needs revision`
- **Confidence:** `88`
