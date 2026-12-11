<a id="llp-0019-post-phase-4-empirical-reassessment-and-phase-5-options"></a>

# LLP 0019: Post-Phase-4 Empirical Findings, TCB & Consumer Audit, and Phase 5 Strategic Options

**Type:** Research
**Status:** Draft
**Systems:** Verification, Compiler, Language, Interop, Sunfish, Runtime, Tooling
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0016, LLP 0017, LLP 0017.000, LLP 0017.001, LLP 0018, LLP 0018.000, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Across Phases 0–4 (`727e5872` through `22f7bd43`), Laser v2 has delivered every originally planned compiler and verification milestone in [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md) through [LLP 0018.000](0018.000-phase-4-sound-contracts-and-lean-edge2-witness-checker.rfc.md):
- **Compiler & Runtime (`27,484` LOC zero-external-crate Rust + `2,532` LOC zero-dependency Lean 4.36.0):** lossless CST + Beam syntax, Tier-0 Laws 1–6 + explicit `DropLocal`, Tier-1 Octagons + Farkas + `WhenIs` unfolding + multi-var linear invariants, Pilot checked interpreter, Alive2-clean Core-C11 + safe Rust FFI emitter, and Sunfish `v5` BLAKE3 CAS (`2.9 MiB` total `~/.cache/laser` vs. `12 GiB` `ibex3-laser-optin/target` and `22 GiB` `snapback6/target`!).
- **Soundness & Edge-2 Lean 4 Closure (`0383d131`, `f7206222`, `22f7bd43`):** `0` unsound deletions across 400+ adversarial `LASER_TRAP_UNSOUND_DELETION` executions; pure Lean 4.36.0 cutpoint witness checker (`lean/LaserCheck/`) with **`0 sorry`**, **`#print axioms checkModuleMask_sound` = `[propext, Classical.choice, Quot.sound]`**, independently checked by `leanchecker`, pure Lean kernel replay (`by decide`, zero `native_decide`) on `slab_scan`, executable 4th differential arm (`Semantics.lean == Pilot == ASan -O0 == Native -O3`), **8/8** adversarial witness mutations rejected, and **`259/259` (`100.0%`)** Lean-certified site coverage across `slab_scan`, `std/{fmt_bytes,sha256}`, and all 3 Target B modules (`324/338 = 95.9%` across 10 modules including `examples/http_head` & Target A1/A3).
- **Live Systems & Performance Proof:** Live Target B (`a2-edge-router`) rebuilt under `laser build --release --lean` emits **`0 LASER_TRAP_*`** across all 5 generated `.c` files, passes 1,000-seed swarm DST + 10,000-conn sweep (`cov=11/11`), and sustains **`201.5k–207.7k req/s`** (`p50 = 36.6–37.7 µs`, `p99 = 54.9–62.3 µs`, `40,000/40,000` OK across 3 runs). Local `ibex3-laser-optin` (`feat/laser-phase2-optin`, commit `27b9e78`) passes **`108/108`** unit tests with and without opt-in Laser features across A1 (`ibex-seam`), A2 (`ibex-bc`), and A3 (`ibex-vm`).

**Now that Phases 0–4 are complete, Laser faces a real strategic fork.** Rather than drifting into ad-hoc feature accumulation, this research document records concrete `[observed]` facts across the compiler, the remaining TCB edges, the local toolchain, and our actual sibling products (`ibex3`, `snapback6`, `exact`), and frames the Phase 5 directional decision.

---

## 1. Empirical Audit of Current State (`[observed]`, 2026-12-11)

### 1.1 Codebase, Cache, and Verification Baseline

| Component | Files | LOC | Observed Status |
|---|---:|---:|---|
| `crates/laser-syntax` | 6 | 3,499 | Lossless CST, formatter, no-cascade recovery |
| `crates/laser-ir` | 10 | 6,679 | `TypedIR`, Laws 1–6, explicit `DropLocal`, multi-module DAG, `std.*` |
| `crates/laser-verify` | 11 | 6,464 | Octagons, Farkas, `WhenIs` unfolding, `.lsrw v1` witness + `SiteId` mask |
| `crates/laser-pilot` | 2 | 1,537 | Checked reference interpreter + PBT falsifier |
| `crates/laser-emit-c` | 6 | 4,177 | Core-C11 (`emit.rs` + `emit_expr.rs`), `@export_abi` C/Rust FFI, `rt_h.rs` (`696` LOC) |
| `crates/laser-sunfish` | 2 | 1,689 | BLAKE3 CAS (`v5` post-verify `ir_hash` Lean replay); `~/.cache/laser = 2.9 MiB` |
| `crates/laser-cli` | 1 | 1,421 | `check`, `verify [--lean]`, `build [--lean]`, `test`, `fmt`, `query`, `spec-lock`, `audit [--lean]` |
| Integration test suites | 4 | 2,071 | `fuzz_3arm` (1k fns), `edge3_matrix` (200 fns), `verify_soundness_fuzz` (400+), `lean_edge2` (10 mods + 8 mutations + 4th arm) |
| `lean/LaserCheck` | 8 | 2,532 | Zero-dep Lean 4.36.0; `0 sorry`, 3 core axioms, `leanchecker` green |
| `std/` | 2 | 481 | `std/fmt_bytes.lsr` (`100%` Lean), `std/sha256.lsr` (`100%` Lean) |

### 1.2 Honest Audit of Remaining Gaps (What Is Still Weak or Unfinished!)

1. **Edge-2 Lean Theorem Depth (`lean/LaserCheck/LaserCheck/Soundness.lean`):**
   - `[observed]` `Soundness.lean` (741 LOC) proves machine-checked soundness of `checkCert` (`FarkasCG` + `HaveCut` + `Contradiction`), `wrapTy_in_range`, `checkRangeObl_sound`, `checkAdd_no_trap`, `checkSub_no_trap`, `condHyps_sound`, `applyAssignHyps_sound`, and `checkFnMask_fail_closed` — **all with `0 sorry`**.
   - **Critical honesty gap:** `checkModuleMask_sound` (`Soundness.lean:699–712`) currently packages those component lemmas as a **conjunction** rather than a single end-to-end **big-step induction over `evalStmts`** proving `checkModuleMask mod w = mask → ∀ fn fuel ρ, evalStmts ... ≠ .trap (some approvedSite) _`. That means `checkStmts` / `checkOneStmt`'s loop-cutpoint plumbing (`forCounted`, `whileLoop`, `ifElse`, `call`, `breakStmt`) is checked by 4th-arm differential tests and 8 adversarial mutations, **not yet by a single end-to-end big-step Lean induction theorem**!
   - `[observed]` Also on Edge 2: Target A2 (`ibc_header` `41/72`, `ibc_decode` `13/57` + 1 `verify_t1` `Div` residual on line 545, `ibc_cfg` `20/62`) and `examples/http_head` (`7/10` sites; `ensures:` proved in `verify_t1` but not yet serialized into `.lsrw` `ensures` for Lean) are NOT yet at `100%` Lean coverage. And `laser-lean-check` currently has no packaging story outside `lean/LaserCheck/.lake/build/bin/`.

2. **Remaining TCB Edges (Edges 3, 4, & 5) vs. Installed Host Tools:**
   - `[observed]` Local tool inventory on this Linux machine (`x86_64-pc-linux-gnu`):
     - **Installed:** `lean 4.36.0`, `leanchecker`, `leanchecker-paranoid`, `lean4lean`, `nanoda_bin`, `cadical`, **`clang 23.1.1`** (bundled inside `~/.elan/toolchains/leanprover--lean4---v4.36.0/bin/clang` — verified live to emit `preserve_nonecc` + `musttail call preserve_nonecc` with `-Werror=unknown-attributes`!), system `clang 18.1.3`, `ld.lld`.
     - **ABSENT:** `cbmc`, `alive-tv`, `z3`, `cvc5`, `compcert`.
   - `[observed]` **Edge 3 (`TypedIR` → C11, `4,177` LOC + `696` LOC `laser_rt.h`):** Still trusted (mitigated by 3-arm parity + 4,800-exec fuzzing + `edge3_matrix`, but zero independent machine-checked check of emitted C11 or `laser_rt.h` UB-freedom). Note that **`ibex3` already has `formal/cbmc/dispatch_abi_proofs.c`**, whereas `cbmc` is not currently installed on this box; meanwhile a **Lean-verified or Rust-independent Core-C lift-back validator** (or Clang `-fsanitize=undefined,address` + property harness on `laser_rt.h`) requires zero external tools.
   - `[observed]` **Edge 4 (C11 → Machine):** System `clang` is 18.1.3 (lacks `preserve_none`), **but `~/.elan/.../bin/clang` is LLVM/Clang `23.1.1`**, which natively compiles `preserve_none` + `musttail` right now on this machine! Target A3 (`dispatch_arith_laser.h`) has never yet been gated on real `musttail call preserve_nonecc` + zero-frame disassembly using Clang 23.1.1.
   - `[observed]` **Edge 5 (Seam & `raw`):** `ibex3` already maintains an **`8,472`-LOC Lean 4 formalization** (`formal/IbexFormal/{Gc,CapSec,CoreIsa,ShapePic,Verifier,FarkasChecker,IbexTsSoundness}.lean`), whereas Laser's `ibex3` seam state machine (`FrameBuffer`, `HostArenaLease`, `Ptr32` `no_gc`) is tested by an executable lockstep model and `IBEX_GC_STRESS=1`, not yet formalized in Lean.

3. **Real Product Adoption & Sibling Consumer Reality (`ibex3`, `snapback6`, `exact`):**
   - `[observed]` **Consumer 1 — `ibex3` (`/home/ccheever/projects/ibex3-laser-optin`, branch `feat/laser-phase2-optin`, local `27b9e78`):**
     - Already has working opt-in Laser integration across 3 real production crates (`ibex-seam`, `ibex-bc`, `ibex-vm`, `108/108` tests green), **30 files changed (`+11,417/-12` lines)** — **not yet merged or opened as a PR**, and `ibex-bc` (`ibc_header`/`ibc_decode`/`ibc_cfg`) is still behind Step 4.0's `verify_t1` rather than `--lean` fail-closed output (`ibc_decode.lsr:545` still has 1 `Div` residual).
     - Also `ibex3` `target/` is **`12 GiB`**, and `targets/ibex_embed_c` in `laser` is a wrapper crate linking `ibex3` rather than a native C embedding ABI upstreamed into `ibex3`.
   - `[observed]` **Consumer 2 — `snapback6` (`/home/ccheever/projects/snapback6`, `target/` = `22 GiB`!):**
     - `crates/wire` (`snapback6-wire`, `#![no_std]` + `alloc`, `5` files, `8,845` LOC total) contains self-contained, zero-I/O, strict-binary canonical wire codecs (`codec.rs` 373 LOC, `row.rs` 538 LOC — `CanonicalF64` + LLP 1202 row values, `tier3_wire.rs` 1,640 LOC, `rules.rs` 5,763 LOC) plus `sha2` (which Laser already has 100% Lean-certified in `std/sha256.lsr`!).
     - **Important constraint (`snapback6/AGENTS.md`):** `snapback6` enforces **`#![forbid(unsafe_code)]`** on every core/server/client crate except the isolated leaf `crates/ffi` (`snapback6-ffi`), AND requires `wasm32` / zero-Wasm JS SDK parity. That means replacing a Rust core crate inside `snapback6` with C11 FFI collides directly with `snapback6`'s `#![forbid(unsafe_code)]` rule unless either (a) it plugs into `snapback6-ffi` / standalone native server or (b) Laser targets Wasm or safe-boundary isolation!
   - `[observed]` **Consumer 3 — `exact` (`/home/ccheever/projects/exact`):**
     - Contains pure, zero-dependency, wire-format & numeric leaf crates (`exact-svg-filter` `553` LOC — zero deps, flat binary encode/decode crossing Apple module ABI; `exact-num` `2,190` LOC — zero deps, `#![forbid(unsafe_code)]`, `wasm32`; `exact-color` `2,719` LOC; `exact-textflow` `3,963` LOC; `exact-route` `1,767` LOC).
     - **Critical deployment-feasibility finding (surfaced during Pass 1 panel audit):** `exact-svg-filter` has only two callers — `exact`'s kernel/web host (the `wasm32` path, which enforces **`#![forbid(unsafe_code)]`**!) and `host/svg-raster` (Apple native-only, FFI-tolerant). Moreover, `exact-svg-filter` is float-heavy (`Vec<f32>`, `[f32; 4]`, `is_finite`/`fract`/`abs`/`NaN`) with nested heap ASTs (`Vec<Primitive>`, `Box<Convolve>`), whereas Laser v2's Pilot/FFI/Lean checker are integer-first (`Val::Float(f64)`, no `LaserSliceF32`).
     - **Strategic architectural fork for Phase 6 (non-`ibex3` consumers):** Every pure-Rust core crate in `exact` and `snapback6` enforces `#![forbid(unsafe_code)]`. Replacing them in-place later therefore faces a real three-way fork: (a) target FFI-tolerant native leaves (`ibex3`, `host/svg-raster`, `snapback6-ffi`), (b) target standalone freestanding `wasm32` modules consumed directly from JS/Web/host boundaries (zero Rust `unsafe extern`), or (c) add a safe-Rust emitter backend (already noted historically in LLP 0007 D37).

5. **Additional Code-Level Findings Surfaced by Blind Pass 1 Audit (`[observed]`, verified in code):**
   - **Oracle gap & checker/semantics mismatches in `lean/LaserCheck/`:**
     - `Semantics.lean:43,92` evaluates `CExpr.opaque` to `ty.minVal` and `Cond.opaque` to `false` — any big-step proof over deterministic `opaque` never executes `then` branches of opaque `if`s or opaque `while` bodies!
     - `Soundness.lean:645` assumes an unproved `hWrapEq` side hypothesis in `applyAssignHyps_sound`; `Checker.lean:437–442` checks `contStmt` inside `forCounted` without shifting `iv` by `+1`; `Checker.lean:367–382` lacks a well-formedness check that `forCounted`'s body never assigns `iv` or variables in `endE`; `Checker.lean:448` leaves `ensures` alive on body fall-through even though `Semantics.lean:225` does not write `dst`; `Checker.lean:296` (`substIneq`) leaks non-parameter callee `VarId`s; `Checker.lean:406–416` substitutes `args` into `calleePost` after `havocVars`; `Checker.lean:326–350` (`sliceTail`/`sliceTake`) is unsound when `dstLen == srcLen`; `Semantics.lean:86–87` masks `shl`/`shr` by `63` instead of `width - 1`, ignores `havocVars` on `.call`, drops `cf.lenParams`, collapses arg trap `SiteId`s into the call's `sid`, and maps callee `.brk`/`.cont` to `.next`.
   - **`TypedIR → CheckIr` & Edge-3 codegen findings:**
     - `witness.rs` drops `IrStmt::ArenaPush` length mutations, drops `IrStmt::Match` arm `CStmt`s after allocating `SiteId`s, drops `IrStmt::SliceStore` `value` `CExpr`, omits `inout` container `lenVar`s from `havocVars`, and relies on positional `SiteId` recounting between `witness.rs` and `lean_mask.rs`!
     - `emit_expr.rs:545–569` (`emit_contract_expr`) emits unguarded C11 signed `+`/`-`/`*`/`/`/`<<`/`>>` inside `@export_abi` entry `requires:` guards (potential C11 UB on adversarial C caller inputs), `rt_h.rs:275` (`laser_ranges_disjoint`) has potential `uintptr_t` addition wrap, and `leanchecker`/`nanoda_bin` are not yet invoked by an automated Cargo test.
   - **Host `wasm32` header reality:** `~/.elan/.../bin/clang` 23.1.1 lacks `<stdint.h>` for `--target=wasm32 -nostdlib -ffreestanding`, whereas system `clang 18.1.3` supplies freestanding `<stdint.h>` cleanly once `rt_h.rs` gates `<stdlib.h>`/`<math.h>`/`<string.h>`.
   - **Target A3 dispatch reality:** `ibex-vm/src/dispatch.c` is a single computed-goto function (`IBEX_USE_CGOTO`), and `dispatch_arith_laser.h` emits `static LASER_ALWAYS_INLINE` functions with zero tail calls (`IrStmt::Tailcall` is not lowered by `emit.rs`). Therefore `musttail`/`preserve_none` does not apply to A3 as currently architected.

4. **Language & Ergonomics Ceiling for Real Applications:**
   - `[observed]` Writing Target B (`conn_machine.lsr`, `http1_parse.lsr`, `webhook_json.lsr`, `std/sha256.lsr`) and the 6 blind authoring tasks (`LLP 0017.001`) exposed four real language/tooling ceilings that will recur on ANY real-world systems crate:
     1. **Manual state machines (`machine`/`yield` not yet lowered by compiler):** `conn_machine.lsr` hand-encodes phases as `u32` integers + flat `ConnState` records instead of compiler-checked `machine`/`yield` with Law-3 cross-yield liveness.
     2. **No `Slice` / `FixedArray` record-field hoisting & limited `std`:** `LLP 0017.001` showed agents hitting friction when record fields (`s.max_tokens - cur`) weren't auto-tracked in Octagons, and `std/` only has `fmt_bytes` and `sha256` (no `std/utf8`, `std/json`, `std/codec_be_le` binary reader/writer, or `std/simd` 12+4 `v128` primitives).
     3. **No `wasm32` target yet:** Both `exact` leaf crates and `snapback6` clients require `wasm32` alongside native x86-64/ARM64. (Because Laser already emits freestanding `-fno-strict-aliasing` C11 with zero libc dependency in Tier-1 kernels, `clang --target=wasm32` — especially with Clang 23.1.1 already in `~/.elan` — may be dramatically cheaper than a bespoke Wasm backend!)
     4. **No first-class multi-file package/manifest (`laser.toml`) or bundled `laser-lean-check` distribution:** Building a multi-module project currently passes `--std-dir std` and relies on `lean/LaserCheck/.lake/build/bin/laser-lean-check` being prebuilt in the repo tree.

---

## 2. Candidate Strategic Forks for Phase 5

| Option / Track | Core Hypothesis | What It Unlocks | Key Risk / Opportunity Cost |
|---|---|---|---|
| **Track 1: Close Edge 2 End-to-End Big-Step Soundness + Edge 3/5 Formal TCB** | Finish what Phase 4 started: turn `checkModuleMask_sound` into a genuine end-to-end big-step theorem over `evalStmts` (zero induction gap!), add Lean-certified Target A2 (`ibc_*`) + `http_head` `WhenIs` `ensures:`, build a cooperating **Core-C lift-back validator** (Edge 3) and **Lean-mechanized `ibex3` seam model** (Edge 5), and run Clang 23 `musttail`/`preserve_none` disassembly gate on A3 (Edge 4). | Unassailable formal story across Edges 2–5 ("zero-gap PCC systems compiler"); removes the biggest honest critique of Phase 4 (`Soundness.lean` conjunction vs. big-step induction). | Risk of spending a full phase inside formal methods without landing a single new real-world consumer or testing Laser on non-`ibex3` production code. |
| **Track 2: Real Production Landing (`ibex3` Graduation + First Real Consumer in `exact` or `snapback6`)** | Ship Laser into real production use: close A2's 1 residual + Lean-certify A1/A2/A3 + Clang 23 `preserve_none` gate so `ibex3` opt-in branch is PR-ready, AND port one real production leaf crate from `exact` (e.g. `exact-svg-filter` or `exact-textflow` / `exact-color`) or `snapback6` (`snapback6-wire` binary codec/row validator) with **both native C11 and `wasm32` (`clang --target=wasm32`) parity**! | Proves Laser replaces real Rust crates in real apps (including Web + Apple + Linux via freestanding C11 → `wasm32`!), immediately surfacing real-world language/ABI gaps instead of synthetic benchmarks. | Leaves `Soundness.lean`'s big-step induction gap open unless paired with a tight Edge-2 proof closure step; `#![forbid(unsafe_code)]` in `snapback6` / `exact-num` requires careful FFI boundary design. |
| **Track 3: Language & Platform Completeness (`machine`/`yield`, `12+4` SIMD, `std`, `laser.toml`, Copy-and-Patch JIT)** | Invest in making Laser a richer standalone systems language: compiler-lowered `machine`/`yield`, full `12+4` `v128` SIMD (`simdjson`/`simdutf`), `std/{utf8,json,codec}`, auto-packed record fields, `laser.toml` workspaces. | Broadens what agents can write cleanly in Laser without hand-rolling state structs or codecs. | High risk of building language features ahead of proven consumer demand (classic premature compiler expansion before closing the big-step soundness gap or shipping a real consumer). |
| **Track 4: Focused Hybrid — "Big-Step Soundness Closure + Real Consumer + Freestanding Wasm32 Proof-Point" (Recommended Hypothesis)** | Combine the highest-leverage slice of Tracks 1 & 2 while deferring speculative Track 3 features: **(5.0)** Close `Soundness.lean` into a real end-to-end big-step `evalStmts` theorem (`0 sorry`, 3 axioms, `leanchecker` + `nanoda_bin`) and fix A2's remaining `ibc_decode` residual + A1/A2/A3 `--lean` certification; **(5.1)** Gate A3 on live Clang 23.1.1 `musttail call preserve_nonecc` + zero-frame disassembly and finalize `ibex3-laser-optin` PR-readiness; **(5.2)** Add freestanding `--target=wasm32` via `clang --target=wasm32` (3-arm + Wasm 4-arm parity!) and port ONE real production leaf crate (e.g., `exact-svg-filter` or `snapback6-wire` codec) end-to-end with native + Wasm + Lean Edge-2 certification + head-to-head size/speed/build benchmark vs. Rust; **(5.3)** Build a targeted Edge-3 Core-C lift-back validator (or `laser_rt.h` UB proof) ONLY on the verified Tier-1 core! | Eliminates Phase 4's one real formal gap, proves Laser on a second real repo + `wasm32` without a custom backend, tests `preserve_none` for real on Clang 23, and advances Edge 3 honestly. | Must guard against scope sprawl across 4 steps — needs panel scrutiny on which step is truly load-bearing vs. what should be cut or re-ordered! |

---

## 3. Confidence & Open Questions for Panel Review

- **High confidence (`[observed]`):**
  - `Soundness.lean` currently proves component lemmas as a conjunction rather than end-to-end big-step safety over `evalStmts`.
  - Clang `23.1.1` is already installed locally (`~/.elan/.../bin/clang`) and compiles `preserve_none` + `musttail` cleanly.
  - `exact` and `snapback6` have strict constraints (`wasm32-unknown-unknown` in `exact`; `#![forbid(unsafe_code)]` in `snapback6` core crates and `exact-num`).
  - `cbmc` and `alive-tv` are not installed locally, whereas `lean`, `leanchecker`, `leanchecker-paranoid`, `lean4lean`, `nanoda_bin`, `cadical`, and `clang 23.1.1` ARE installed.
- **Open directional questions to take to the blind panel (`LLP 0019.000`):**
  1. Should Phase 5 close the `Soundness.lean` end-to-end big-step theorem **first** (before adding any new features/consumers), or is it premature?
  2. Which real non-`ibex3` consumer is the sharpest prove-it target (`exact-svg-filter`, `exact-textflow`/`exact-color`, `snapback6-wire` behind `snapback6-ffi`, or staying 100% focused on `ibex3` until `ibex3` merges Laser)?
  3. Is freestanding C11 → `clang --target=wasm32` the right way to unlock Web/`exact` consumers without violating `NOT-DOING.md`'s ban on a custom backend, or is Wasm premature?
  4. Between Edge 3 (cooperating Core-C lift-back validator), Edge 4 (`preserve_none` Clang 23 gate), and Edge 5 (Lean `ibex3` seam proof), which single TCB closure gives the highest assurance per unit of complexity right now — and what should be explicitly deferred to Phase 6?
