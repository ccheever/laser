You are one reviewer on a 4-seat blind Pass 2 panel reviewing the REVISED Phase 5 RFC (LLP 0019.000) and updated empirical findings (LLP 0019). Pass 1 caused a major directional change (dropping exact-svg-filter, dropping the custom C11 lift-back parser, replacing A3 preserve_none with an honest inline-dispatch gate, and redesigning Step 5.0 around oracle-indexed semantics, intrinsic SiteIds, and mutual/inductive CalleeSound).

Do not spawn agents, clone anything, run remote commands, or edit files. Read only.
You may inspect files in `/home/ccheever/projects/laser/` read-only to verify claims directly against code.

---
# Document 1: LLP 0019 (Updated Empirical Reassessment)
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


---
# Document 2: LLP 0019.000 (Revised Phase 5 Draft RFC — Pass 2)
<a id="llp-0019000-phase-5-big-step-soundness-real-consumer-and-edge3"></a>

# LLP 0019.000: Phase 5 Plan — Oracle-Indexed Big-Step Edge-2 Soundness (Over `CheckIr`), Intrinsic `SiteId`s & Edge-3 Hardening, `ibex3` Graduation, and Freestanding `wasm32` Spike

**Type:** RFC
**Status:** Draft
**Systems:** Verification, Compiler, Runtime, Interop, Sunfish, Tooling
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised substantially after Pass 1 blind 4-seat panel convergence (`Astra: Needs revision 72`, `Fable: Needs revision 85`, `Opus: Ready with minor fixes 72`, `Neon: Needs revision 88`; `Grok` timed out in non-interactive CLI mode — recorded as absent, never fabricated; §4.1): (1) cut scope cleanly from 4 heterogeneous tracks down to **two tightly coupled pillars + one detached 1-day `wasm32` spike** (dropping both the mismatched `exact-svg-filter` port and the high-TCB custom C11 text parser / lift-back validator); (2) redesigned Step 5.0 as an **oracle-indexed semantics + checker/producer co-evolution + mutual/inductive `CalleeSound` big-step proof** over `CheckIr` (honestly scoping the Edge-2 TCB to `TypedIR → CheckIr` lowering, eliminating positional recounting via **intrinsic `SiteId`s on `TypedIR`**, fixing 10 code-verified bugs across `Semantics.lean`, `Checker.lean`, and `witness.rs`, and scripting `leanchecker` + `nanoda_bin` in Cargo tests); (3) replaced Step 5.3's C11 parser with targeted high-leverage Edge-3 hardening (`emit_contract_expr` UB closure, `laser_rt.h` pointer-wrap fix + Clang UBSan/ASan/`-fsanitize=integer` property harness); (4) replaced the inapplicable Clang 23 `preserve_none`/`musttail` A3 gate with an **honest `ibex-vm/src/dispatch.c` inline-dispatch frame-size, spill, & throughput gate**, preserving justified Tier-2 `Arena`/`Pool` residual checks rather than forcing fake 100% coverage; and (5) decoupled freestanding Tier-1 `--target=wasm32` into a bounded 1-day spike on `std/sha256` & `examples/slab_scan` using system Clang 18 + Node.js 24 Wasm parity.
**Parent:** LLP 0019
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0013.003, LLP 0014, LLP 0016, LLP 0017, LLP 0017.000, LLP 0018, LLP 0018.000, LLP 0019, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0019-phase-5-plan.pass1.panel-input.md), [Astra](reviews/0019-phase-5-plan.pass1.astra.md), [Fable](reviews/0019-phase-5-plan.pass1.fable.md), [Opus](reviews/0019-phase-5-plan.pass1.opus.md), [Neon](reviews/0019-phase-5-plan.pass1.neon.md)).

## Summary

[observed] Following Phase 4 (`0383d131`..`22f7bd43`), Laser v2 achieves `259/259` (`100.0%`) Lean-certified site coverage across `slab_scan`, `std/{fmt_bytes,sha256}`, and all 3 Target B modules (`201.5k–207.7k req/s` live under `laser build --release --lean`, `0 LASER_TRAP_*`), `0` unsound deletions across 400+ adversarial fuzz runs, and `108/108` passing tests on `ibex3-laser-optin`.

Pass 1 blind code inspection across four model families uncovered **why the original 4-track Phase 5 draft had to be narrowed and hardened before implementation**:
1. Proving big-step soundness against current `Semantics.lean` (where `Cond.opaque = false` and `CExpr.opaque = ty.minVal`) would be **mostly vacuous** on real modules, and `Checker.lean` / `Semantics.lean` / `witness.rs` contain **ten real soundness/alignment bugs** that must be fixed in lockstep with the proof.
2. `ibex-vm/src/dispatch.c` uses computed-goto with `static inline` A3 helpers (`dispatch_arith_laser.h`), so `musttail`/`preserve_none` tests an architecture A3 does not have.
3. Custom 1–2k LOC C11 string parsing adds TCB without closing real bugs already visible in `emit_contract_expr` and `rt_h.rs`, while intrinsic `SiteId`s on `TypedIR` eliminate a real Edge-2 positional-mismatch soundness class for far less complexity.
4. `exact-svg-filter` pairs a float-heavy, heap-allocating Rust AST with a `#![forbid(unsafe_code)]` web kernel vs. a native-only Apple rasterizer — the wrong consumer to pair with `wasm32` before `ibex3` graduates.

Phase 5 therefore executes as **two core pillars + one bounded freestanding `wasm32` spike** (in strict dependency order):

1. **Step 5.0 — Oracle-Indexed Big-Step Edge-2 Soundness (Over `CheckIr`) & Intrinsic `SiteId`s:**
   - Replace positional `SiteId` recounting with **intrinsic `SiteId`s assigned once on `TypedIR`**.
   - Upgrade `Semantics.lean` to **oracle-indexed semantics** (quantifying over ALL arbitrary in-range opaque ints, ALL opaque branch booleans, and ALL in-range havoc values) and fix all 10 code-verified bugs in `Semantics.lean`, `Checker.lean`, and `witness.rs`.
   - Prove **`checkModuleMask_bigstep_sound`** via mutually cooperating `checkStmts_eval_sound` (parameterized by `CalleeSound`) and `checkModuleMaskAux_sound` (bottom-up induction on the acyclic callee list) — `0 sorry`, `[propext, Classical.choice, Quot.sound]` only, with an **automated Cargo test running both `leanchecker` and `nanoda_bin`**!
   - Re-measure the 10-module corpus coverage curve honestly after hardening and upgrade the 4th differential arm to drive real slice bytes through the oracle.
2. **Step 5.1 — Surgical Edge-3 Hardening (`emit_contract_expr` UB Closure + `laser_rt.h` Sanitizer/Property Harness):**
   - Replace unguarded C11 signed arithmetic/shifts in `emit_contract_expr` (`emit_expr.rs:545–569`) with overflow/divzero/shift-safe helpers, fix `rt_h.rs:275` `laser_ranges_disjoint` pointer-addition wrap, align `UnaryOp::Neg` `unchecked` handling, and land an exhaustive **Clang ASan + UBSan + `-fsanitize=integer` property test harness** covering every helper in `laser_rt.h`.
3. **Step 5.2 — `ibex3` Graduation to PR-Ready `--lean` Parity (Honest Inline-Dispatch Gate & Checker Packaging):**
   - Fix `ibc_decode.lsr:545` (`Div` residual) and maximize honest `--lean` coverage across Target A1/A2/A3 (explicitly preserving any justified Tier-2 `Arena`/`Pool` runtime checks rather than forcing fake 100% deletion!).
   - Resync `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`) onto `laser build --release --lean` artifacts, verify `108/108` unit tests (with & without Laser features), and gate A3 on **actual `dispatch.c` codegen & performance**: 0 un-inlined `laser_*_fast` calls, stack-frame/spill non-regression vs. hand-written C on Clang 18 & Clang 23, and live `ibex3` benchmark parity (`m-loop`/`j1`, `ibc` verify, `ibsl_v1`).
   - Add reproducible `laser-lean-check` lookup/build UX (`laser setup-lean` / sibling-binary lookup) so `feat/laser-phase2-optin` is cleanly PR-ready (kept local until human approval).
4. **Step 5.3 (Detached 1-Day Spike, Zero Consumer Coupling) — Freestanding Tier-1 `--target=wasm32` Proof-Point:**
   - Gate `<stdlib.h>`/`<math.h>`/`<string.h>` in `LASER_RT_H` under `#ifdef LASER_FREESTANDING` (using `__builtin_memcpy`/`__builtin_memset` + tiny inline `laser_memcmp`) for `no_alloc` Tier-1 modules.
   - Compile `examples/slab_scan.lsr` and `std/sha256.lsr` via `laser build --target=wasm32 --lean` using system Clang 18 (`--target=wasm32 -nostdlib -ffreestanding -O3`), run Node.js 24 `WebAssembly.instantiate` as a **Wasm differential arm** (`Native -O3 == ASan -O0 == Pilot == Wasm32`), and publish exact `.wasm` byte sizes & latency (requires a brief scope-movement note in `NOT-DOING.md` for freestanding C11→wasm32 only).

---

## 1. Detailed Architectural Contracts & Hard Exit Gates

### 1.1 Step 5.0 — Oracle-Indexed Big-Step Soundness Over `CheckIr` & Co-Evolved Checker/Producer

**Honest TCB Boundary (Explicitly Stated in `LLP 0019`, `LLP 0019.000`, and `laser audit --lean`):**
> `checkModuleMask_bigstep_sound` proves **end-to-end big-step safety over `CheckIr` for ALL oracles, ALL well-typed initial environments, and ALL fuels**. The `TypedIR → CheckIr` serializer (`witness.rs`) and `SiteId` mask applicator (`lean_mask.rs`) remain **explicitly named in the Edge-2 TCB** — hardened in Step 5.0 by intrinsic `SiteId`s on `TypedIR`, totality fixes (`ArenaPush`, `Match`, `SliceStore`, `inout` containers), and oracle-driven 4th-arm differential testing against `Pilot` and C11!

**Mandatory Staging Order Inside Step 5.0 (`Fable #2`):**
1. **Stage 5.0a — Intrinsic `SiteId`s on `TypedIR` (`Fable #3`):**
   - Add `pub site_id: Option<u32>` (or `SiteId`) directly on every trap-capable `IrStmt` (`SliceLoad`, `SliceStore`, `SliceEqAt`, `SliceReadLe`, `V128LoadU`, `SliceTail`, `SliceTake`, `ArenaGet`, `ArenaSet`, `Call`, `BuiltinCall`, `CageLoad`, `CageStoreBarrier`) and `PureExpr` (`Binary` trapping int ops, `Unary::Neg` signed), populated once deterministically by `assign_site_ids(&mut IrModule)` right after elaboration.
   - Both `witness.rs` and `lean_mask.rs` read the intrinsic `SiteId` directly (zero parallel recounting!), and `lean_mask.rs` verifies every `SiteId` in `CheckIr` maps 1-to-1 to a unique node in `IrModule`.
2. **Stage 5.0b — Oracle-Indexed `Semantics.lean` & Semantics Bug Fixes (`Astra #1`, `Fable #1/#2`, `Neon #1`):**
   - Introduce a pure, kernel-reducible `Oracle` state (`structure Oracle where nextInt : Nat → ScalarTy → Int; nextBool : Nat → Bool; ...`, stepped deterministically by a monotonically advancing counter `step : Nat`, with every integer read immediately wrapped via `wrapTy ty` so in-range holds automatically!).
   - Fix all five `Semantics.lean` defects:
     1. `CExpr.opaque ty` reads `wrapTy ty (oracle.nextInt step ty)` instead of `ty.minVal`; `Cond.opaque` reads `oracle.nextBool step` instead of `false`.
     2. `CStmt.call`: (a) evaluate args preserving each argument's own `SiteId` on trap (never collapsing arg traps into the call's `sid`!); (b) enforce `cf.params.length == vals.length` and bind `cf.lenParams` cleanly from the caller's passed length values (wrapping scalar params via `wrapTy`); (c) execute `havocVars` by updating each `(v, ty) ∈ havocVars` with `wrapTy ty (oracle.nextInt ...)` (covering `inout`/`out` scalars and container lengths!); (d) treat a callee returning `.brk`/`.cont` as `.trap none .contract` (ill-formed callee cannot silently become `.next`); (e) write `dst` with `wrapTy rty rv` ONLY on `.ret (some rv) _`.
     3. `CStmt.forCounted`: fix loop execution so `iv` is bounded by `ivTy` (`sv < ev` checked against frozen `ev`, updating `iv := wrapTy ivTy (sv + 1)` on `.next` and `.cont`) AND preserve `headCut`/`exitCut` cleanly.
     4. `BinOp.shl` / `BinOp.shr`: mask shift count by `ty.bitWidth - 1` (`7` for `u8`, `31` for `u32`/`i32`, `63` for `u64`/`i64`), matching Pilot (`eval_pure.rs:64–65`) and `emit_expr.rs`!
     5. Keep a thin `defaultOracle` + byte-slice-fed oracle wrapper in `Main.lean` so `laser-lean-check --eval` executes real inputs in the 4th differential arm!
3. **Stage 5.0c — `Checker.lean` & `witness.rs` Co-Evolution Fixes (`Fable #2`, `Opus #2`, `Neon #1`):**
   - **Well-typed environment invariant (`envWellTyped`):** Define `envWellTyped (fn : FnIr) (ρ : Env) : Prop` requiring every declared variable to lie in its declared `ScalarTy` / container length range; ensure `fixedLen`, `sliceTail`, `sliceTake`, `assign`, and `call` preserve `envWellTyped` (and reject out-of-range literals in `fixedLen` / `assign`).
   - **`applyAssignHyps` range verification:** Discharge `hWrapEq` genuinely! For `.assign dst ty rhs`, only retain linear equality `dst = le` when `Checker.lean` verifies `ty.minVal ≤ le ≤ ty.maxVal` (either directly via `wrapCerts` or structurally when `rhs` is a `var` of identical/narrower `ty`, an in-range `lit`, or a checked `add`/`sub` of identical `ty` — eliminating the unproved `hWrapEq` side premise in `Soundness.lean`!).
   - **`forCounted` well-formedness & `continue` fix:** Add decidable structural checks in `checkOneStmt`: (a) `bodyDoesNotAssign iv body = true`; (b) `bodyDoesNotAssignVars (exprVars endE) body = true` (so frozen `endE` matches `endE` on every iteration and exit!); (c) `checkExprSites`/`checkCert` proves `ivTy.minVal ≤ start` and `endE ≤ ivTy.maxVal` (so `sv < ev ⇒ sv + 1 ≤ ivTy.maxVal`, zero wrap!); and (d) pass a dedicated `contShift : Option (VarId × Int)` so `contStmt` inside `forCounted` checks `hyps.map (shiftVarInIneq iv 1) ++ varRangeHyps iv ivTy` against `headCut`!
   - **`call` & `ensures` soundness fixes:**
     - **Fall-through `ensures` fix (`Fable #2`):** On a function returning a value (`fn.retTy.isSome`), if `res.postHyps` is NOT provably unreachable (body can fall through without `.ret`), clear `certifiedEns := []`!
     - **`substIneq` leakage fix (`Fable #2`):** `substIneq` returns `none` if ANY variable in `ineq.terms` with non-zero coeff is NOT in `params` (never passing callee local `VarId`s through into the caller!).
     - **`calleePost` vs. `havocVars` ordering fix (`Neon #1`):** Only substitute `args` into `cf.ensures` when no variable appearing in `args` (other than `rv → dst`) is modified by `havocVars` or equals `dst` (otherwise conservatively omit `calleePost`, never confusing pre-call and post-call values!). And only emit `calleePost` when `rOk == true` (or fail closed cleanly).
   - **`sliceTail`/`sliceTake` self-alias fix (`Neon #1`):** Require `dstLen ≠ srcLen` before emitting `dstLen = srcLen - off` / `dstLen = lenE` (if `dstLen == srcLen`, conservatively drop `dstLen` and keep only `[0, u32::MAX]`).
   - **`witness.rs` totality fixes (`Fable #3`, `Neon #1`):**
     - `IrStmt::ArenaPush` emits a length-havoc `(havoc arena_len 0 2147483647)` statement in `CheckIr` (so Lean NEVER believes `arena.len` is unchanged after `push`!).
     - `IrStmt::Call` includes `inout`/`out` `Arena`/`Pool` `lenVar`s in `havocVars`.
     - `IrStmt::Match` lowers arms faithfully as nested `(if opaque ...)` in `CheckIr` (never discarding arm bodies!) and `IrStmt::SliceStore` includes `value`'s `CExpr` in `CheckIr` so any arithmetic site inside `value` is checked and reachable.
4. **Stage 5.0d — `BigStepSoundness.lean` (`Opus #1` Mutual/Inductive Structure) + Automated CI Gate:**
   - First land a clean `sorry`-outlined theorem skeleton with `CalleeSound` and `envWellTyped`, verify every case lines up with `Checker.lean`, re-run the 10-module corpus coverage curve, then discharge **every `sorry` to 0**:
     ```lean
     /-- Inductive callee contract: every `(cf, certEns)` in `callees` exists in `fns`,
         never traps at its approved sites (for all oracles & fuels), and on `.ret (some rv)`
         satisfies every `ei ∈ certEns`! -/
     def CalleeSound (fns : List FnIr) (callees : List (FnIr × List Nat)) : Prop := ...

     theorem checkStmts_eval_sound ... (hCallees : CalleeSound fns callees) ... :
       ∀ (fuel : Nat) (o : Oracle) (ρ : Env) (stmts : List CStmt) ...,
         hypsHold ρ hyps → envWellTyped fn ρ →
         (res := checkStmts callees fn w breakCut contCut contShift hyps stmts ensAlive tagBase) →
         res.cutsOk = true →
         match evalStmts fns fuel o ρ stmts with
         | .trap (some sid) _ => sid ∉ res.sites
         | .next o' ρ'        => hypsHold ρ' res.postHyps ∧ envWellTyped fn ρ'
         | .brk o' ρ'         => ∀ bc, breakCut = some bc → hypsHold ρ' (lookupCut w bc)
         | .cont o' ρ'        => ∀ cc, contCut = some cc → contHolds contShift ρ' (lookupCut w cc)
         | .ret rv o' ρ'      => ∀ ei ∈ res.ensOk, ensuresHolds fn ei rv ρ'
         | .trap none _       => True

     theorem checkModuleMaskAux_sound ... : CalleeSound mod.functions certified → ...
     theorem checkModuleMask_bigstep_sound ... : ...
     ```
   - **Hard Verification Gate (Automated in Cargo Tests!):**
     - `0 sorry`, zero `native_decide`/`@[extern]`/`@[implemented_by]`, every `.lean` file `<= 800` LOC.
     - Automated Cargo test in `crates/laser-sunfish/tests/lean_edge2.rs` runs:
       1. `leanchecker LaserCheck.BigStepSoundness` (exit 0),
       2. `nanoda_bin` (or `lean4lean` fallback if `nanoda_bin` CLI format differs, recorded honestly!) on the compiled `.olean`s,
       3. `lean --stdin` asserting `#print axioms LaserCheck.checkModuleMask_bigstep_sound` = `[propext, Classical.choice, Quot.sound]`,
       4. `by decide` kernel replay on `examples/slab_scan.lsr`,
       5. Expanded oracle-driven 4th differential arm (`Semantics.lean == Pilot == ASan -O0 == Native -O3`) covering real slice reads, `Match`, `SwitchInt`, `Call` + `inout`, `SliceTail`, `ForCounted` + `continue`, and `ArenaPush`,
       6. Re-measured 10-module corpus coverage curve + 8/8 (extended to 10/10 with `continue`-in-`for` and `ArenaPush` havoc!) adversarial mutation tests.

---

### 1.2 Step 5.1 — Surgical Edge-3 Hardening (`emit_contract_expr` UB + `laser_rt.h` Sanitizer/Property Harness)

Replacing the dropped 1–2k LOC C11 text parser with two concrete, zero-TCB Edge-3 bug fixes:
1. **`emit_contract_expr` UB Closure (`emit_expr.rs:545–569`):** Lower arithmetic/div/rem/shift operators inside `@export_abi` runtime `requires:` entry guards using safe checked/masked C11 helpers (returning `LASER_TRAP_CONTRACT` cleanly on overflow/divzero rather than triggering C11 signed-overflow or shift UB on adversarial C inputs!).
2. **`rt_h.rs` Hardening & Exhaustive Property Harness:**
   - Fix `laser_ranges_disjoint` (`rt_h.rs:275`) to check `(a_bytes <= (uintptr_t)(-1) - sa)` / safe non-wrapping range comparison (`sa < sb ? (sb - sa) >= a_bytes : (sa - sb) >= b_bytes`) — zero `uintptr_t` wrap!
   - Align `emit_expr.rs` `UnaryOp::Neg` `unchecked` handling cleanly with `lean_mask.rs` (only eliding `INT_MIN` check when `unchecked == true`).
   - Add a dedicated Cargo integration test compiling a C11 property harness over **every** function in `LASER_RT_H` under `clang -O2 -fsanitize=address,undefined,signed-integer-overflow,shift,bounds` (testing `0, 1, -1, MIN, MAX, MIN+1, MAX-1` across all 5 scalar widths, shift counts `0..128`, `laser_ranges_disjoint` including near-`UINTPTR_MAX` pointers, `LaserArena` SBO/heap-spill/OOM/drop, and `LaserPool` ABA/generation-wrap/remove/drop) — **0 sanitizer findings**!

---

### 1.3 Step 5.2 — `ibex3` Graduation to PR-Ready `--lean` Parity (Honest Inline-Dispatch Gate & Packaging)

1. **Honest Target A `--lean` Certification (`Astra #4`):**
   - Fix `targets/target_a2_ibc/laser/ibc_decode.lsr:545` (`Div` residual) and maximize honest `--lean` certification across A1 (`ascii_simd`, `ibsl_v1`), A2 (`ibc_header`, `ibc_decode`, `ibc_cfg`), and A3 (`dispatch_arith_laser`).
   - **Explicit non-goal:** Do NOT force artificial 100% Lean deletion on Tier-2 `Arena`/`Pool` sites if a runtime check is justified — fail-closed runtime guards are 100% sound and explicitly reported in the coverage ledger.
2. **Resync `ibex3-laser-optin` (`feat/laser-phase2-optin`):**
   - Regenerate A1, A2, and A3 artifacts using `laser build --release --lean`, and verify **`108/108`** `ibex3` lib tests pass both WITH all Laser features enabled and WITH default features.
3. **Honest A3 Inline-Dispatch Codegen & Perf Gate (Replacing `preserve_none` — Unanimous 4/4!):**
   - Compile real `ibex-vm/src/dispatch.c` (and `targets/target_a3_dispatch`) with `IBEX_LASER_ARITH_DISPATCH=1` vs. `0` on **both** system Clang 18.1.3 and `~/.elan/.../bin/clang` 23.1.1, and verify:
     1. Zero un-inlined calls to `laser_arith_*` / `laser_cmp_fast` / `laser_inc_and_jless_n_fast` in `ibex_dispatch_enter` (`llvm-objdump` / `objdump` symbol check).
     2. `ibex_dispatch_enter` stack frame size & callee-saved register spills with Laser ON do not regress vs. the hand-written `dispatch_arith.inc.c` baseline (and audit `&_lr` / SROA on `NUM_BINOP` if any spill appears!).
     3. Live `ibex3` benchmark parity (`m-loop`/`j1`, `ibc` verify, `ibsl_v1` scan `<= 1.05×` baseline).
4. **Reproducible `laser-lean-check` Discovery & Build UX:**
   - Extend `find_lean_check_bin()` to check `LASER_LEAN_CHECK`, sibling binary next to `current_exe()`, `$HOME/.cache/laser/bin/laser-lean-check`, and repo `lean/LaserCheck/.lake/build/bin/laser-lean-check`, and add a one-command `scripts/build-lean-checker.sh` (or `laser setup-lean`) helper so CI and `ibex3` contributors can build/verify reproducibly. Keep `feat/laser-phase2-optin` local until explicit human approval to open a PR.

---

### 1.4 Step 5.3 — Detached 1-Day Spike: Freestanding Tier-1 `--target=wasm32` Proof-Point

- **Scope (strictly bounded, zero consumer coupling, zero `f32` compiler changes):**
  1. Add `#ifdef LASER_FREESTANDING` guards in `LASER_RT_H` gating `<stdlib.h>`/`<math.h>`/`<string.h>` for Tier-1 `no_alloc` modules (using `__builtin_memcpy`, `__builtin_memset`, and a 6-line inline `laser_memcmp`).
  2. Wire `laser build --target=wasm32 [--lean]` invoking system Clang 18 (`clang --target=wasm32 -nostdlib -ffreestanding -O3 -fno-strict-aliasing -ffp-contract=off -DLASER_FREESTANDING -Wl,--no-entry -Wl,--export-all`) — verified on host to provide `<stdint.h>` without needing elan Clang 23's missing wasm sysroot.
  3. Add a brief scope-movement note in [NOT-DOING.md](../rules/NOT-DOING.md) moving freestanding C11→`wasm32` (no custom backend) off the deferred list.
  4. Verify **`examples/slab_scan.lsr`** and **`std/sha256.lsr`** compile cleanly to freestanding `.wasm` under `--lean` (`0 LASER_TRAP_*`) and pass **Wasm differential parity** via Node.js 24's built-in `WebAssembly.instantiate` (`Native -O3 == ASan -O0 == Pilot == Wasm32`), publishing exact `.wasm` stripped byte sizes!

---

## 2. Explicit Scope Fence (Deferred to Phase 6)

Explicitly out of scope for Phase 5:
- **Non-`ibex3` sibling consumer ports (`exact-svg-filter`, `exact-num`, `snapback6-wire`):** Deferred to Phase 6 pending `ibex3` graduation AND a conscious Phase 6 decision on the `#![forbid(unsafe_code)]` architectural fork documented in [LLP 0019 §1.2](0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md#12-honest-audit-of-remaining-gaps-what-is-still-weak-or-unfinished) (native FFI leaf `host/svg-raster`/`snapback6-ffi` vs. standalone JS/Web Wasm module vs. safe-Rust emitter path).
- **Custom Core-C11 text parser / lift-back validator:** Cut per 4/4 panel convergence; if formal Edge-3 translation validation returns in Phase 6, design it via a typed `CoreC` AST / Lean-verified Tier-1 emitter or async Alive2 on LLVM IR rather than reverse-parsing C strings.
- **`musttail`/`preserve_none` C11 lowering (`IrStmt::Tailcall`):** Deferred until `ibex3` (or another VM consumer) adopts tail-call threaded dispatch.
- **Compiler-lowered `machine`/`yield`, full `12+4` SIMD, `f32` Pilot/FFI parity, Copy-and-Patch dev JIT, Lean Edge-5 `ibex3` GC/seam proof.**
- **Pushing `ibex3-laser-optin` to `expo/ibex3`** without explicit human sign-off.

---

## 3. Hard Exit Gates Summary

| Step | Deliverable | Hard Exit Criteria |
|---|---|---|
| **5.0** | Oracle-Indexed Big-Step Edge-2 Soundness & Intrinsic `SiteId`s | Intrinsic `SiteId`s on `TypedIR`; oracle-indexed `Semantics.lean` + all 10 `Semantics`/`Checker`/`witness` bugs fixed; `checkModuleMask_bigstep_sound` proved via `CalleeSound` + `envWellTyped` (`0 sorry`, 3 standard Lean axioms only); automated Cargo test running `leanchecker` + `nanoda_bin`/`lean4lean` + `by decide` kernel replay + oracle-driven 4th arm + re-measured 10-module coverage + 10/10 adversarial mutations green. |
| **5.1** | Surgical Edge-3 Hardening | `emit_contract_expr` UB-free on adversarial `@export_abi` inputs; `laser_ranges_disjoint` wrap-free; `UnaryOp::Neg` `unchecked` aligned; Clang ASan + UBSan + `-fsanitize=integer` property harness over every `LASER_RT_H` helper (`0` findings). |
| **5.2** | `ibex3` Graduation Prep | `ibc_decode.lsr:545` fixed; A1/A2/A3 resynced on `--lean` in `ibex3-laser-optin` (`108/108` tests green with & without Laser); honest A3 `dispatch.c` inline + frame-size/spill non-regression + live benchmark parity gate green on Clang 18 & 23; reproducible `laser-lean-check` lookup/build helper. |
| **5.3** | Detached Freestanding `wasm32` Spike | `LASER_FREESTANDING` `rt_h.rs`; `laser build --target=wasm32 --lean` on `slab_scan.lsr` & `std/sha256.lsr`; Node.js 24 Wasm differential parity green + published `.wasm` byte sizes; `NOT-DOING.md` scope note updated; `npm run check` green. |

---

## 4. Panel Review Record & Dispositions (2026-12-11)

### 4.1 Pass 1 Dispositions (`Astra: Needs revision 72`, `Fable: Needs revision 85`, `Opus: Ready with minor fixes 72`, `Neon: Needs revision 88`; `Grok` timed out in non-interactive CLI mode — absent, never fabricated)

| # | Pass 1 Finding | Seats | Resolution Applied in Revised Draft |
|---|---|---|---|
| **1** | **Phase 5 scope sprawl (4 heterogeneous tracks packed into one phase).** | **4 / 4** (Astra #4, Fable #5/Q1, Opus #3, Neon #5) | **Fixed:** Narrowed Phase 5 to two tightly coupled core pillars (5.0/5.1 Edge-2/3 soundness closure + 5.2 `ibex3` graduation) + one detached 1-day freestanding `wasm32` spike (5.3); deferred non-`ibex3` consumer ports to Phase 6. |
| **2** | **Clang 23 `musttail`/`preserve_none` gate tests an architecture A3 (`dispatch.c` computed-goto + `static inline`) does not have.** | **4 / 4** (Astra #3, Fable #5/Q5, Opus Q5, Neon #3) | **Fixed (§1.3):** Replaced `preserve_none` gate with honest `dispatch.c` inline verification, stack-frame/spill non-regression on Clang 18 & 23, and live `ibex3` benchmark parity. |
| **3** | **Cut Step 5.3's custom 1–2k LOC C11 text parser / lift-back validator (adds TCB, fragile mirror of `emit.rs`, misses real `emit_contract_expr` & `rt_h.rs` UB).** | **4 / 4** (Astra #2, Fable #5/Q4, Opus #4, Neon #4) | **Fixed (§1.2):** Cut C11 lift-back parser completely; replaced with `emit_contract_expr` UB fix, `rt_h.rs` pointer-wrap fix, and Clang ASan/UBSan/`-fsanitize=integer` property harness over `LASER_RT_H`. |
| **4** | **Step 5.0 big-step proof is vacuous on deterministic `opaque` (`false`/`minVal`), requires mutual/inductive `CalleeSound`, and hits 10 real bugs across `Semantics.lean`, `Checker.lean`, and `witness.rs`; also overclaimed "zero-gap over TypedIR" and lacked intrinsic `SiteId`s & scripted `leanchecker`/`nanoda_bin`.** | **4 / 4** (Astra #1, Fable #1/#2/#3, Opus #1/#2, Neon #1) | **Fixed (§1.1):** Upgraded to oracle-indexed `Semantics.lean`, intrinsic `SiteId`s on `TypedIR`, explicit `CalleeSound` + `envWellTyped` mutual/inductive proof structure, all 10 checker/semantics/producer fixes staged before proof discharge, honest `CheckIr`-bounded TCB statement, and automated `leanchecker`+`nanoda_bin` Cargo test. |
| **5** | **`exact-svg-filter` pairs a float/heap AST with a `#![forbid(unsafe_code)]` web kernel vs. a native-only Apple rasterizer (and elan Clang 23 lacks `wasm32` `<stdint.h>`).** | **3 / 4** (Astra #5, Fable #4, Neon #2) | **Fixed (§1.4, §2, LLP 0019 §1.2):** Dropped `exact-svg-filter` from Phase 5; documented the sibling `#![forbid(unsafe_code)]` fork explicitly in `LLP 0019`; scoped Step 5.3 as a detached 1-day freestanding `wasm32` spike on `std/sha256` & `slab_scan` via system Clang 18 + Node 24. |


---
Report ONLY remaining fundamental, directional, or structural blockers in the revised plan (at most five, most serious first). Do NOT repeat nitpicks or implementation details. If the revised direction is solid and ready to implement, say so clearly!

End with your verdict (`Ready`, `Ready with minor fixes`, `Needs revision`, or `Not ready`) and confidence as a number 0-100.
