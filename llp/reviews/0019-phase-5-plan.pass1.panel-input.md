You are one reviewer on a 5-seat blind panel reviewing Laser v2's post-Phase-4 reassessment (LLP 0019) and Phase 5 RFC (LLP 0019.000). Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

You may inspect files in `/home/ccheever/projects/laser/` (including `lean/LaserCheck/LaserCheck/*.lean`, `crates/laser-verify/src/*.rs`, `crates/laser-emit-c/src/*.rs`, `targets/`, and `rules/NOT-DOING.md`) or sibling repos (`/home/ccheever/projects/exact/`, `/home/ccheever/projects/snapback6/`, `/home/ccheever/projects/ibex3-laser-optin/`) read-only to verify every claim directly against the code!

---
# Document 1: LLP 0019 (Post-Phase-4 Empirical Findings & Phase 5 Options)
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
     - **Critical observation:** `exact-svg-filter`, `exact-num`, and `exact-textflow` ALL build for **`wasm32-unknown-unknown`** (web host) as well as Apple/Linux native! Any consumer in `exact` (or `snapback6` web) that runs on Web + Apple + Linux immediately tests whether Laser can ship **C11 (native) + Wasm32 (or Swift/Kotlin/Rust FFI)** from one verified Beam source!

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
# Document 2: LLP 0019.000 (Phase 5 Draft RFC)
<a id="llp-0019000-phase-5-big-step-soundness-real-consumer-and-edge3"></a>

# LLP 0019.000: Phase 5 Plan — End-to-End Big-Step Edge-2 Soundness, `ibex3` Graduation & Clang 23 `preserve_none`, Real `exact`/`wasm32` Consumer, and Edge-3 Lift-Back Validation

**Type:** RFC
**Status:** Draft
**Systems:** Verification, Compiler, Runtime, Interop, Sunfish, Tooling
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Parent:** LLP 0019
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0013.003, LLP 0014, LLP 0016, LLP 0017, LLP 0017.000, LLP 0018, LLP 0018.000, LLP 0019, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Following Phase 4 (`0383d131`..`22f7bd43`) and the empirical reassessment in [LLP 0019](0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md), Laser v2 achieves `100%` (`259/259`) fail-closed Lean 4.36.0 site certification on `slab_scan`, `std/{fmt_bytes,sha256}`, and all 3 Target B modules (`201.5k–207.7k req/s` live under `--lean`), `0` unsound deletions across 400+ adversarial fuzz runs, and `108/108` passing tests on `ibex3-laser-optin`.

However, [LLP 0019 §1.2](0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md#12-honest-audit-of-remaining-gaps-what-is-still-weak-or-unfinished) exposes four concrete structural gaps separating Laser from a truly production-ready, end-to-end verified systems partner:
1. **`Soundness.lean` proves component lemmas, not yet a single end-to-end big-step `evalStmts` induction theorem** connecting `checkModuleMask mod w = mask` directly to trap-freedom of every approved `SiteId` across loops, branches, and bottom-up calls.
2. **`ibex3` integration (`feat/laser-phase2-optin`) still uses uncertified Step 4.0 C11** (not `--lean`), Target A2 still has 1 `Div` residual (`ibc_decode.lsr:545`) + incomplete Lean coverage, and Target A3 has never yet been gated on real `musttail call preserve_nonecc` + zero-frame disassembly despite **Clang `23.1.1`** already sitting in `~/.elan`.
3. **Laser has zero production consumers outside `ibex3`**, and sibling consumers (`exact`, `snapback6`) require **`wasm32`** alongside native x86-64/ARM64 (while `snapback6` enforces `#![forbid(unsafe_code)]` on core crates).
4. **Edge 3 (`TypedIR` → C11 emitter + `laser_rt.h`) remains entirely unvalidated by any formal or translation-validation check** beyond differential testing.

This draft RFC proposes a **4-stage Phase 5 plan** (submitted for blind 5-seat panel review including Astra, Fable, Opus, Grok, and Neon before locking scope):

1. **Step 5.0 — Close Edge 2 End-to-End Big-Step Soundness (`Soundness.lean`) & Complete Target A `--lean` Coverage:**
   - Upgrade `Soundness.lean` from a component-lemma conjunction to a genuine **end-to-end fuel-indexed big-step induction theorem** (`checkModuleMask_eval_sound`): for every `mod`, `w`, function `fn`, initial `ρ` satisfying type/len invariants + `fn.requires`, and `fuel`, executing `evalStmts` on `fn.body` NEVER produces `.trap (some sid) _` for any `sid ∈ (checkModuleMask mod w).approvedSites(fn)`, and every normal `.ret` satisfies every `ei ∈ certifiedEns(fn)` — `0 sorry`, standard 3 Lean axioms only, verified by BOTH `leanchecker` AND `nanoda_bin`!
   - Lift `examples/http_head.lsr`, Target A1 (`ascii_simd`, `ibsl_v1`), and Target A2 (`ibc_header`, `ibc_decode`, `ibc_cfg`, fixing line 545's `Div` residual) to high/complete `--lean` coverage, and serialize `http_head`'s `WhenIs` unfolded return goals into `.lsrw` so `http_head` `ensures:` is Lean-certified too.
2. **Step 5.1 — `ibex3` Graduation Prep & Clang 23 `musttail`/`preserve_none` Gate:**
   - Resync `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`) onto `laser build --release --lean` artifacts (`A1`, `A2`, `A3`).
   - Add a **real Clang ≥ 19 (using `~/.elan/.../bin/clang` 23.1.1) LLVM-IR + zero-frame disassembly gate** for Target A3 (`dispatch_arith_laser.lsr`), verifying real `musttail call preserve_nonecc` in emitted LLVM IR and zero callee-saved stack spills in `no_gc` fast-path handlers (per [LLP 0011 §2.3](0011-laser-v2-ibex3-systems-partner.rfc.md#23-first-class-ibex3-seam--gc-sound-vm-hosting-protocol)), and measure live `ibex3` benchmark parity (`m-loop`, `ibc` verify, `ibsl_v1` scan) to make `feat/laser-phase2-optin` cleanly PR-ready (still local until human approval).
3. **Step 5.2 — Freestanding `--target=wasm32` (Zero Custom Backend!) + First Real Non-`ibex3` Consumer (`exact-svg-filter`):**
   - **Freestanding C11 → `wasm32` (`NOT-DOING.md`-compliant):** Emit freestanding Tier-1 C11 (`-nostdlib`, zero libc headers needed when `no_alloc`) compiled via Clang 23.1.1 `--target=wasm32` + `wasm-ld` (`laser build --target=wasm32 --lean`), extending differential parity to include Wasm execution (`Native -O3 == ASan -O0 == Pilot == Wasm32`)!
   - **First Real Non-`ibex3` Consumer (`exact-svg-filter`):** Port `exact`'s real zero-dependency leaf crate `/home/ccheever/projects/exact/svg-filter/src/lib.rs` (553 LOC: resolved SVG filter primitive chain + flat binary wire encoder/decoder crossing the Apple island-rasterizer ABI) into Laser v2 (`targets/target_c_exact_svg_filter/`), certifying 100% of bounds/overflow checks in Lean, achieving bit-for-bit wire compatibility against Rust `exact-svg-filter` across its full test suite + 10,000 fuzzed filter chains, and publishing a head-to-head **native + `.wasm` binary size, runtime, compile latency, and cache disk** ledger vs. Rust! *(Alternative consumer candidate for panel feedback: `snapback6-wire` binary codec + `CanonicalF64` row validator.)*
4. **Step 5.3 — Cooperating Core-C Lift-Back Validator (Edge-3 TCB Reduction):**
   - Implement a focused **cooperating Core-C lift-back validator** (~1–2k LOC, [LLP 0013.003](0013.003-pcc-translation-validation-and-alive2.research.md)): `laser-emit-c` emits a sidecar structured block/variable lift map alongside Core-C11; an independent validator parses the emitted Core-C11 subset, reconstructs straight-line symbolic expressions & guard predicates per basic block, and checks structural equivalence against `CheckIr` (including verifying that EVERY `unchecked = false` site emits a real non-truncating guard and EVERY `unchecked = true` site matches a Lean-approved `SiteId`, plus zero UB-prone shifts/truncations!).
   - Explicitly **defer** full `machine`/`yield` stackless lowering, full `12+4` `simdjson`/`simdutf`, Copy-and-Patch dev JIT, and Lean Edge-5 `ibex3` GC/seam proofs to Phase 6 (unless the panel re-orders any of them ahead of Steps 5.2/5.3).

---

## 1. Detailed Architectural Proposals & Hard Exit Gates

### 1.1 Step 5.0 — Closing the `Soundness.lean` Big-Step Induction Gap

**Problem ([LLP 0019 §1.2](0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md#12-honest-audit-of-remaining-gaps-what-is-still-weak-or-unfinished)):**
Today `checkModuleMask_sound` proves soundness of individual checker building blocks (`checkCert`, `wrapTy_in_range`, `checkRangeObl`, `checkAdd`/`checkSub`, `condHyps`, `applyAssignHyps`, `checkFnMask_fail_closed`) as a conjunction, leaving `checkStmts`'s recursive composition (sequential `postHyps` chaining, `ifElse` join cutpoint checks, `forCounted`/`whileLoop` loop-head invariant induction, `break`/`continue` exit-cutpoint edges, and bottom-up `call` `requires:`/`ensures:` transfer) unproved in Lean.

**Design:**
1. Split `Soundness.lean` cleanly (keeping every `.lean` file `<= 800` LOC) into `Soundness.lean` (expression/obligation/assignment lemmas) and `BigStepSoundness.lean` (statement & module big-step induction!).
2. Prove by strong induction on `fuel` (matching `evalStmts`'s exact structural recursion on `fuel`!) and bottom-up induction on the acyclic `callees` list:
   ```lean
   theorem checkStmts_eval_sound ... :
     ∀ (fuel : Nat) (ρ : Env) (stmts : List CStmt) (hyps : List LinIneq) ...,
       hypsHold ρ hyps →
       (res := checkStmts callees fn w breakCut contCut hyps stmts ensAlive tagBase) →
       res.cutsOk = true →
       match evalStmts fns fuel ρ stmts with
       | .trap (some sid) _ => sid ∉ res.sites   -- NO approved SiteId can EVER trap!
       | .next ρ'           => hypsHold ρ' res.postHyps
       | .brk ρ'            => ∀ bc, breakCut = some bc → hypsHold ρ' (lookupCut w bc)
       | .cont ρ'           => ∀ cc, contCut = some cc → hypsHold ρ' (lookupCut w cc)
       | .ret rv ρ'         => ∀ ei ∈ res.ensOk, ensuresHolds fn ei rv ρ'
       | .trap none _       => True              -- fuel / unannotated opaque trap
   ```
3. Derive `theorem checkModuleMask_bigstep_sound` directly as a corollary of `checkStmts_eval_sound`: for any function `fn` in `mod` whose `checkModuleMask mod w` produces `fm`, under any initial `ρ` satisfying `fn.params` type ranges, `fn.lenParams` length ranges, and `fn.requires`, `evalStmts mod.functions fuel ρ fn.body` **NEVER traps at any `sid ∈ fm.approvedSites`** and every normal `.ret` satisfies every `ei ∈ fm.certifiedEns`!
4. **Hard Verification Gate:**
   - `0 sorry`, zero `native_decide`/`@[extern]`/`@[implemented_by]`.
   - `#print axioms LaserCheck.checkModuleMask_bigstep_sound` = `[propext, Classical.choice, Quot.sound]` ONLY.
   - Independently verified by BOTH **`leanchecker LaserCheck.BigStepSoundness`** AND **`nanoda_bin`**!
   - Note one subtle soundness detail in `Semantics.lean`: `CExpr.opaque ty` currently evaluates deterministically to `ty.minVal` for 4th-arm execution; for `BigStepSoundness.lean` we must ensure `applyAssignHyps` only assumes `varRangeHyps dst ty` for opaque RHS, which holds for ANY in-range value (making the proof valid under both deterministic and non-deterministic `opaque` semantics!).

### 1.2 Step 5.1 — `ibex3` Graduation & Live Clang 23.1.1 `preserve_none` Gate

1. Fix `targets/target_a2_ibc/laser/ibc_decode.lsr:545` (`Div` residual) and close the remaining Lean cutpoint/site gaps across Target A1 (`ascii_simd`, `ibsl_v1`) and Target A2 (`ibc_header`, `ibc_decode`, `ibc_cfg`) so Target A1–A3 compile cleanly under `laser build --release --lean`!
2. Resync `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`) onto `--lean`-certified generated C11 + headers + Rust FFI, and verify `108/108` unit tests pass both with and without Laser features.
3. Add an automated **Clang ≥ 19 `musttail`/`preserve_none` LLVM-IR + zero-frame disassembly gate** (invoking `~/.elan/toolchains/leanprover--lean4---v4.36.0/bin/clang` 23.1.1 when present, cleanly skipped only on older hosts) on `targets/target_a3_dispatch/laser/dispatch_arith_laser.lsr`, verifying real `musttail call preserve_nonecc` and zero stack-frame prologue (`push`/`sub rsp`) on A3 `no_gc` fast paths.

### 1.3 Step 5.2 — Freestanding `--target=wasm32` & First Real Non-`ibex3` Consumer (`exact-svg-filter`)

1. **Freestanding C11 → `wasm32` (`laser build --target=wasm32 [--lean]`):**
   - For Tier-1 `no_alloc` modules, emit freestanding `LASER_RT_H` (`#include <stdint.h>`, `<stdbool.h>`, `<stddef.h>` — zero `<stdlib.h>`/`malloc`/`free` references when `Arena`/`Pool` are unused!) and compile via `clang --target=wasm32 -nostdlib -O3 -fno-strict-aliasing -ffp-contract=off -Wl,--no-entry -Wl,--export-all`.
   - Zero custom compiler backend — stays 100% within [NOT-DOING.md](../rules/NOT-DOING.md)'s "no general-purpose backend of our own" rule (note: requires one brief scope-movement note in `NOT-DOING.md` moving freestanding C11→wasm32 off the deferred list).
2. **Target C — Real Production Leaf Crate (`exact-svg-filter`):**
   - Port `/home/ccheever/projects/exact/svg-filter/src/lib.rs` (553 LOC: all SVG filter primitives, `Input`, `CompositeOp`, `ColorMatrix`, `BlendMode`, `TransferFunc`, `Channel`, `EdgeMode`, `Filter::encode`, `Filter::decode` flat binary wire format) into pure Beam under `targets/target_c_exact_svg_filter/`.
   - **Hard Exit Gates:**
     - `100%` of bounds & integer-overflow checks Lean-certified (`laser build --release --lean`, `0 LASER_TRAP_*` in generated C11).
     - **0 disagreements** against real Rust `exact-svg-filter` (`cargo test` integration harness) on every unit test + **10,000 fuzzed/malformed wire buffers** (encode & decode parity).
     - Builds cleanly to BOTH native x86-64 `.o`/`.a` AND freestanding `.wasm` (verified via Node.js 24 built-in `WebAssembly.instantiate` as a **Wasm differential arm** matching Native `-O3`, ASan `-O0`, and Pilot!).
     - Publish head-to-head metrics vs. Rust `exact-svg-filter`: `.wasm` stripped byte size, native throughput, Laser-clean compile time, and Sunfish cache size.

### 1.4 Step 5.3 — Cooperating Core-C Lift-Back Validator (Edge 3)

- **Scope:** Validate the emitted C11 of Tier-1 `no_alloc` modules (covering `slab_scan`, `http_head`, `std/{fmt_bytes,sha256}`, Target B, Target A1/A3, and Target C!) directly from the emitted `.c` text + a sidecar block/var hint map produced by `laser-emit-c`.
- **What the validator independently checks (closing Edge-3 codegen bugs mechanically):**
  1. Parses the emitted Core-C11 function bodies (strict stratified ANF grammar: declarations, checked/wrapping helpers, `if`, `for`, `while`, `switch`, `return`, `goto _laser_trap`).
  2. Verifies **1-to-1 structural equivalence** of control flow, assignments, widths, signedness, and shift-masking (`& (W - 1)`) against `TypedIR` / `CheckIr`.
  3. Verifies **guard soundness**: every site NOT in Lean's `approvedSites` has an explicit non-truncating C11 bounds/overflow guard (`uint64_t` widened bounds, signed `< 0` rejection, `INT_MIN` neg/div guard) branching to `LASER_TRAP_*` before the memory/arith op; and zero unapproved `unchecked` deletions exist in the emitted C11!
  4. Runs as `laser verify --lean --validate-c` (and in CI on all Tier-1 targets + 5 negative mutation tests injecting mutated C11 shifts, truncated `(uint32_t)` bounds casts, or deleted unapproved guards!).

---

## 2. Explicit Scope Fence (Deferred to Phase 6)

To prevent Phase 5 sprawl, the following remain **explicitly out of scope** for Phase 5:
- Compiler-lowered `machine`/`yield` stackless coroutine transform (Target B's explicit state struct works cleanly at `207k req/s`).
- Full `12+4` `simdjson`/`simdutf` `v128` surface (A1's 4-primitive `v128` subset suffices until a real UTF-8/JSON bottleneck demands it).
- Copy-and-Patch dev JIT (Sunfish incremental builds are `< 150 ms`; Pilot runs `< 10 ms` per module).
- Lean 4 Edge-5 `ibex3` moving-GC/seam proof (defer until `ibex3` merges `feat/laser-phase2-optin` and commits to a shared `formal/` boundary).
- Pushing `ibex3-laser-optin` or modifying `exact`/`snapback6` production repos (all integration stays isolated/opt-in until explicit human approval).

---

## 3. Open Questions for the Blind Panel

1. **Ordering & Scope:** Is `[5.0 Big-Step Soundness → 5.1 ibex3/Clang23 → 5.2 Wasm32 + exact-svg-filter → 5.3 Core-C Lift-Back]` the right Phase 5 sequence, or is it too broad / mis-ordered? What should be cut, split, or re-ordered?
2. **Big-Step Soundness (`5.0`) Pitfalls:** Are there subtle traps in `Semantics.lean` (e.g., deterministic `opaque` vs. nondeterministic/relational `opaque`, `ForCounted` loop step, `Call` havoc/return, `SliceTail`/`SliceTake` aliasing, `break`/`continue` cutpoints) that would make `checkModuleMask_bigstep_sound` misleading or unprovable as currently modeled?
3. **Real Consumer Choice (`5.2`):** Between `exact-svg-filter` (`553` LOC, zero deps, floats + flat wire codec, needs `wasm32`), `exact-num` (`2,190` LOC, `#![forbid(unsafe_code)]`), `snapback6-wire` (`codec.rs` + `row.rs`, `911` LOC, big-endian binary codec + `CanonicalF64`, `#![forbid(unsafe_code)]`), and staying 100% focused on `ibex3` until merge — which is the highest-signal real-world prove-it target?
4. **Edge-3 Lift-Back (`5.3`) vs. Alternatives:** Is a custom Rust Core-C parser/lift-back validator (~1–2k LOC) genuinely stronger than (or redundant with) existing 3-arm differential fuzzing + `edge3_matrix` + `LASER_TRAP_UNSOUND_DELETION`? Or would formalizing `emit.rs` / targeting a smaller verified Core-C AST / checking LLVM IR be a materially simpler design?
5. **Clang 23 `preserve_none` (`5.1`):** Does `ibex-vm`'s single-TU `dispatch.c` computed-goto architecture actually benefit from `musttail call preserve_nonecc` on `dispatch_arith_laser.h` (which currently inlines via `static inline` into `dispatch.c`), or is `musttail`/`preserve_none` the wrong test for A3 unless `dispatch.c` itself converts to tail-call threaded dispatch?


---
Report ONLY fundamental, directional, and structural issues: wrong problem, wrong approach, a load-bearing assumption that does not hold, a materially simpler design, or a constraint that breaks it. At most five issues, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Explicitly weigh in on the 5 open questions in LLP 0019.000 §3 (ordering/scope, Big-Step Soundness pitfalls in Semantics.lean/Checker.lean, real consumer choice, Edge-3 Lift-Back vs alternatives, and Clang 23 preserve_none on A3).

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no fundamental concerns, say so — that is a useful answer.
End with your overall verdict (`Ready`, `Ready with minor fixes`, `Needs revision`, or `Not ready`) and confidence as a number 0-100.
