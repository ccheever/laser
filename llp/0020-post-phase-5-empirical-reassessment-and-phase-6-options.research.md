# LLP 0020 — Post-Phase-5 Empirical Reassessment & Phase 6 Consumer / Soundness Options

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Build/Cache, Consumers
**Author:** Antigravity (empirical codebase & sibling-repo audit)
**Date:** 2026-12-11
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0019](0019-post-phase-4-empirical-reassessment-and-phase-5-options.research.md), [LLP 0019.000](0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md)

---

## Summary

Phase 5 ([LLP 0019.000](0019.000-phase-5-big-step-soundness-real-consumer-and-edge3.rfc.md)) closed every major soundness and graduation milestone planned after Phase 4:
- **Edge-2 big-step soundness (`[observed]`, commit `140b0641`):** `LaserCheck.checkModuleMask_bigstep_sound` proved (`0 sorry`, `[propext, Classical.choice, Quot.sound]` only) over oracle-indexed `Semantics.lean`, independently verified in CI by `leanchecker`, `leanchecker-paranoid`, `leanexport` + `nanoda_bin 0.4.17` (`3,294` declarations, `0` typechecker errors), and `--emit-kernel` `by decide` replay. Primary 6-module Lean coverage is **`259/259 (100.0%)`**; expanded 10-module coverage is **`340/342 (99.4%)`**; `10/10` adversarial mutations fail closed.
- **Edge-3 hardening (`[observed]`, commit `574e5bbe`):** Short-circuit UB-free ISO C11 `emit_contract_expr_checked`, wrap-free `laser_ranges_disjoint`, `UnaryOp::Neg` `unchecked` alignment, honest Sunfish `--lean` `certify:` (`evaluate_post_mask_certify`), and `LASER_RT_H` ASan/UBSan/`-fsanitize=signed-integer-overflow,shift,bounds` property suite (`0` findings).
- **`ibex3` graduation prep (`[observed]`, commit `eadf75b6` + local `ibex3-laser-optin@b1d24b3`):** A1 `67/67 (100.0%)`, A2 `249/252 (98.8%` Lean; `156/156` Tier-1), A3 `6/6 (100.0%)`; `160/160` `ibex3` tests pass with and without Laser features; `0` non-inlined `laser_dispatch_*` calls on Clang 18, Clang 23, and GCC 13 with **smaller** `ibex_dispatch_enter` stack frames (`-16B`) and **fewer** stack spills (`-159` Clang 18, `-28` Clang 23); live `m-loop`/`j1` within `+0.8%`/`+2.7%` of hand-written C.
- **Freestanding Tier-1 `wasm32` (`[observed]`, commit `6615fc03`):** `examples/slab_scan.lsr` compiles to **`1,256 B`** stripped (`1,662 B` with scalar-pair shim) and `std/sha256.lsr` (SHA-256 + HMAC-SHA256, `LEAN 121/121`) compiles to **`6,451 B`** stripped (`6,931 B` with shim), instantiating in Node.js 24 with **zero imports** and matching `Native -O3 == ASan -O0 == Pilot == Wasm32`.

This research note audits **concrete empirical facts** across Laser's own codebase and our three real sibling product repos (`ibex3`, `exact3`, `snapback6`) to guide Phase 6 (`LLP 0020.000`).

---

## 1. Empirical Findings Across Laser & Sibling Consumers (`[observed]`, 2026-12-11)

### 1.1 Finding 1 — Three Core Laser Rust Files Are 4–28 Lines Under the 1,500-LOC Hard Cap (`[observed]`)
Direct `wc -l crates/*/src/*.rs` measurement:
- `crates/laser-cli/src/main.rs`: **`1,496` LOC** (`4` lines of headroom!)
- `crates/laser-sunfish/src/lib.rs`: **`1,495` LOC** (`5` lines of headroom!)
- `crates/laser-emit-c/src/emit.rs`: **`1,472` LOC** (`28` lines of headroom!)
- `crates/laser-pilot/src/lib.rs`: **`1,394` LOC** (`106` lines of headroom)

**Implication:** Any nontrivial Phase 6 feature in `laser-cli`, `laser-sunfish`, or `laser-emit-c` will immediately trip `npm run check`'s 1,500-LOC cap unless we perform a clean, mechanical module split up-front (e.g., splitting `laser-cli` subcommands, `laser-sunfish` Lean/program driver, and `laser-emit-c` statement lowering).

### 1.2 Finding 2 — Concrete Compiler & Consumer-UX Friction Observed During Phase 5 (`[observed]`)
1. **Noisy warnings in emitted C11 (`ibex-bc`):** Compiling `ibex3-laser-optin`'s generated `ibc_header.c` and `ibc_decode.c` under Clang 18 `-Wall -Wextra -Wno-unused-function` emits **10 warnings** (`6` `-Wunused-but-set-variable` in `ibc_header.c`, `3` `-Wunused-but-set-variable` + `1` `-Wunused-variable` on `_trap_code` in `ibc_decode.c`). Root causes:
   - `emit.rs:517` emits `uint32_t _trap_code = LASER_OK;` whenever `owned_affine` is non-empty, even if every check in the function was Lean-eliminated so `_laser_trap:` is never emitted (`self.fn_used_trap_label == false`).
   - User `_`-prefixed discard bindings (`let _ok: bool = ...`) and unused ANF temps emit `l_N = ...;` without `(void)l_N;`.
   - Under GCC (`ibex-seam`/`ibex-bc`), `#pragma STDC FP_CONTRACT OFF` also triggers `-Wunknown-pragmas` unless guarded by `#if defined(__clang__)` (GCC uses `-ffp-contract=off` CLI flag).
2. **Opaque `--lean` rejection UX (no Lean-specific repair packet):**
   - `laser verify --lean` currently prints only a single aggregate count (`LEAN VERIFIED (8.13 ms, 8/10 sites Lean-certified)`). When Tier-1 proves `10/10` (`PROVED`, `0` residuals) but Lean approves `8/10` (as on `examples/http_head.lsr`, or before our manual `-%` -> `-` rewrite on `ibsl_v1.lsr` / `ibc_decode.lsr`), neither a human nor an LLM agent is told **which function, line, `SiteId`, or cutpoint failed** or **why** (e.g., cutpoint failed vs. `linearizeExact` rejected `-%` vs. missing `exprValueFitsTy` vs. `SwitchInt` arm vs. recursive SCC).
   - During Step 5.2, diagnosing why `ibc_decode.lsr` had `58/87` instead of `86/87` required dumping `/tmp/ibc.lsrw` and writing ad-hoc Python regex scripts to inspect S-expressions. That directly breaks Laser's agent-native fast-repair thesis (`LLP 0011.000`).
3. **4th-Arm Trace-Replay Coverage Is Small & Hand-Written (`[observed]`):**
   - `crates/laser-emit-c/tests/fuzz_3arm.rs` runs **1,000 random functions × 4 inputs = 4,000 live executions** across 3 arms (`Native -O3 == ASan -O0 == Pilot`), catching `emit.rs` / `verify_t1.rs` drift automatically.
   - By contrast, the new Edge-2 4th arm (`Pilot --eval-trace == Lean Semantics.lean`) in `lean_edge2.rs` currently tests only **5 hand-written functions**. A mismatch between `witness.rs` lowering and `Pilot` / `emit.rs` on unusual statement combinations (nested `if`/`for`/`while`/`break`/`continue`/`SwitchInt`/`SliceTail`/`Call` + `inout` + signed arithmetic) is only checked on those 5 cases — even though `witness.rs` + `lean_mask.rs` (~2,550 LOC total) is the **#1 unverified component in the Edge-2 TCB**.

### 1.3 Finding 3 — Real Sibling Consumer Survey (`ibex3`, `exact3`, `snapback6`, `expose`) (`[observed]`)

#### Candidate 1: `ibex3` (`expo/ibex3`) — **Primary Partner, Ready for Production Opt-In Landing**
- **Current state:** Local clone `/home/ccheever/projects/ibex3-laser-optin` (`feat/laser-phase2-optin`, 3 commits on top of `origin/main` `59ad00a`, `30 files`, `+11,435/-12`, `160/160` tests passing both with and without Laser features).
- **Remaining gap before real PR / merge:**
  - `ibex-bc` generated C emits 10 compiler warnings (fixable cleanly in `laser-emit-c` in <30 LOC).
  - No reproducible sync script inside `ibex3-laser-optin` (`scripts/sync-laser.sh` or documented `laser build --release --lean` provenance header noting `laserc` git SHA + Lean coverage in each generated file) so reviewers can audit/reproduce checked-in C11 artifacts from `.lsr` sources.
  - Note: upstream `/home/ccheever/projects/ibex3` (`e83ecb6`) is an older checkout (pre-PR #12), while `ibex3-laser-optin`'s `origin/main` (`59ad00a`) is at PR #12. Rebasing/syncing against current `origin/main` and getting human authorization before any push to `expo/ibex3` remains mandatory.

#### Candidate 2: `exact3` — **Zero-Import Freestanding Wasm Rectangle Drawers (`web/src/drawing_module.rs`, `web/tests/caltrain-home/drawer.rs`) — EXTRAORDINARY FIT (`[observed]`)**
Auditing `/home/ccheever/projects/exact3-wt-exact2-audit-web` revealed an **exact architectural match** with Laser's Step 5.3 freestanding `--target=wasm32` capability:
- `exact3` already ships **standalone, zero-import WebAssembly drawer modules** executed in a browser Web Worker (`web/src/drawing-worker.js`: `WebAssembly.instantiate(data, {})`), validated strictly at publish time by `web/src/drawing_module.rs` (`wasmparser`)!
- **Exact ABI contract (`web/tests/caltrain-home/drawing-abi.md` & `drawing_module.rs`):**
  1. **Zero imports**, **no start section**, **one fixed linear memory** (`initial == maximum == N` 64 KiB pages, exported as `memory`, e.g., `18` pages = `1,179,648 B`).
  2. Immutable `i32` global `__heap_base` exported, aligned to 8 bytes, `>= active_data_end`.
  3. Exactly two function exports: `draw_layout() -> i32` (constant layout ID) and `draw_run(input_ptr: i32, input_len: i32, output_ptr: i32) -> i32` (returning `0..=3` `Rectangle` records of `40 B` each: `[f64; 4], rgba: u32, fill: u32`).
  4. A Wasm custom section named `exact.drawer.layout` carrying the JSON layout signature (stripped at publication by `exact-static-web`).
  5. **Hard Brotli byte ceiling:** `web/tests/caltrain-home/bytes.toml` enforces **`drawer.brotli <= 2,048 B`**!
  6. **Current pain in Rust (`web/tests/caltrain-home/drawer.rs`, 128 LOC):** Requires `#![no_std]`, custom `#[panic_handler]`, **3 `unsafe` blocks** (`slice::from_raw_parts`, pointer `.cast::<Args>()`, `output.add(...).write(...)`), manual `wasm32-unknown-unknown` Cargo profile + `llvm-strip --keep-section=exact.drawer.layout`, and separate native/Wasm adapters (`map-body.rs`, 32 LOC) to avoid duplicating drawing logic!
- **Live empirical probe (`[observed]`):** We tested system Clang 18 (`--target=wasm32 -nostdlib -ffreestanding -Oz -Wl,--no-entry -Wl,-z,stack-size=65536 -Wl,--initial-memory=1179648 -Wl,--max-memory=1179648 -Wl,--export=__heap_base`) + custom section append on a minimal stub and verified in Node.js 24:
  - **`154 B` raw** (`imports: []`, `exports: [memory, draw_layout, draw_run, __heap_base]`, `__heap_base: 66560`, `memory: 1,179,648 B`, custom section `exact.drawer.layout` preserved and readable!).
- **Why this is huge (and strictly cleaner than `exact-svg-filter`):**
  - Unlike `exact-svg-filter` (which hit `#![forbid(unsafe_code)]` and float/heap ASTs), `exact3` Wasm drawers are **explicitly designed around a zero-import, fixed-memory, non-allocating Wasm ABI** with a strict **2 KiB Brotli budget** — AND they run the exact same drawing logic natively in `exact-runner` tests!
  - A Laser Tier-1 implementation of the Caltrain map drawer (`draw_caltrain_map`) compiled with `--lean` gives:
    1. **Mechanized Lean bounds/overflow proof** over the packed binary input parsing (`Args`, `List<Station>`, `List<Departure>`, `Text` byte comparison) and output rectangle writes (eliminating Rust's `unsafe` slice/pointer casts + bounds-panic glue);
    2. **One single `.lsr` source** compiling to BOTH **native C11** (for `exact-runner` / Apple / Android host parity) AND a **~1–2 KiB zero-import freestanding `.wasm`** passing `exact3`'s actual `drawing_module::check` validator + `<= 2,048 B` Brotli ceiling + 12-input parity against `map-body.rs`!
  - **One honest nuance to check (`[observed]`):** `map-body.rs` uses `f64` arithmetic (`+`, `-`, `*`, `/`, `<`, `>=`, `i as f64`). Laser already supports `f64` arithmetic + `u32_to_f64` + `Slice[f64]` / `read_u64_le` + `f64_from_bits` (freestanding!). We should verify `f64` slice/record reads and `exact3`'s exact 8-byte-aligned packed input layout in a clean Laser kernel without needing any language-level `unsafe` or dynamic allocation.

#### Candidate 3: `snapback6` (`crates/wire/src/codec.rs` & `row.rs`) — **Strong Tier-1 Binary Codec Fit, Higher Integration Surface**
- `snapback6/crates/wire` is `#![no_std]` (`alloc`-based) with `codec.rs` (373 LOC, big-endian `Reader`/`Writer`), `row.rs` (538 LOC, `CanonicalF64` + numbered-field rows), `tier3_wire.rs` (1,640 LOC), and `rules.rs` (5,763 LOC).
- **Assessment:** `codec.rs` / `CanonicalF64` framing validator is clean Tier-1, **but** `snapback6-wire` decodes directly into heap-allocated Rust `Vec`/`String`/`BTreeMap` trees (`SyncRequest`/`SyncReply`). A Laser kernel could validate framing (like `ibc_header`), whereas `exact3`'s Wasm drawer + `ibex3`'s A1/A2/A3 are end-to-end zero-alloc kernels with existing C/Wasm ABI seams and hard performance/size ratchets already in place. **Verdict:** Defer `snapback6` until after `ibex3` lands and `exact3` Wasm drawer proves the native+`wasm32` dual-target story.

#### Candidate 4: `exact3` `canvas-painter/src/records.rs` (`framed()`) — **Good Micro-Kernel, Narrower Impact**
- `records.rs` `framed()` (25 LOC) is a clean binary framing validator, but far narrower than a complete `exact3` Wasm drawer (which tests binary parsing, `f64` math, zero-import fixed-memory Wasm ABI, Brotli `< 2 KiB` ceiling, AND native+Wasm parity simultaneously).

---

## 2. Key Architectural Trade-offs for Phase 6 (`[inferred]`)

| Question | Option 1 (Conservative) | Option 2 (Recommended Balanced Phase 6) | Option 3 (Deep Formal) |
|---|---|---|---|
| **Structural hygiene (1,500-LOC cap)** | Patch around 4-line headroom in `main.rs`/`sunfish`/`emit.rs` | **Split the 3 near-cap files cleanly first** (`< 1,100` LOC each) + fix generated-C warnings (`0` Clang/GCC warnings on `ibex3` artifacts) | Full compiler rewrite |
| **Verifier / TCB depth** | Leave `--lean` diagnostics & 4th arm as-is | **Add `--lean` per-site/per-cutpoint repair packets** (human + JSON) AND **fuzz the 4th arm** (250–500 random programs: `Native -O3 == ASan -O0 == Pilot --eval-trace == Lean Semantics.lean`) | Mechanize `TypedIR -> CheckIr` in Lean (`witness.rs` formalization — multi-month) |
| **`ibex3` consumer** | Leave `ibex3-laser-optin` as-is | **Make `ibex3-laser-optin` genuinely PR-ready**: 0 warnings, provenance headers + reproducible `sync-laser` script, clean diff summary ready for human sign-off to push/PR | Rewrite more of `ibex-vm` in Laser before merging A1–A3 |
| **Second consumer (`exact3`)** | Skip second consumer | **Build `exact3` Caltrain Wasm Drawer (`target_c_exact_drawer`)** passing `exact3`'s exact zero-import fixed-memory ABI (`draw_layout`, `draw_run`, `__heap_base`, `exact.drawer.layout` custom section, `< 2,048 B` Brotli ceiling, 12-input parity vs `map-body.rs` on BOTH native C11 and Node/Wasm32, `100%` Lean-certified!) | Port `exact-svg-filter` or `snapback6/crates/wire` |

---

## 3. Confidence & Open Questions for the Panel

- **High confidence (`[observed]`):**
  - `laser-cli/src/main.rs` (`1,496` LOC), `laser-sunfish/src/lib.rs` (`1,495` LOC), and `laser-emit-c/src/emit.rs` (`1,472` LOC) must be split before adding features.
  - Emitted C11 warning cleanup (`_trap_code` unused when `fn_used_trap_label == false`, unused `_`-discard locals, `#pragma STDC FP_CONTRACT OFF` under GCC) is tiny (<50 LOC) and eliminates all `ibex3` build warnings.
  - `--lean` per-site/per-cutpoint failure diagnostics and 4th-arm random fuzzing directly target the two biggest remaining risks in Laser's agent loop and Edge-2 TCB (`witness.rs` / `lean_mask.rs`).
  - `exact3`'s zero-import fixed-memory Wasm drawer ABI (`web/src/drawing_module.rs`) is a remarkably natural second consumer that stresses native + `wasm32` + Lean verification + `< 2 KiB` Brotli size simultaneously — and our Clang 18 probe already proved the ABI (`154 B` skeleton) works out of the box.
- **Open directional questions for the panel (`LLP 0020.000`):**
  1. Should Phase 6 include **all four** focused tracks (6.0 Hygiene + Zero-Warning C11 + `--lean` Repair Packets, 6.1 Fuzzed 4th-Arm Edge-2 TCB Oracle, 6.2 `ibex3` PR-Readiness Packaging, 6.3 `exact3` Dual-Target Native+Wasm32 Drawer Proof-Point), or should any track be cut/re-ordered?
  2. For Step 6.1 (4th-arm fuzzing of `witness.rs` + `Semantics.lean`), what program generator features will actually catch real `TypedIR -> CheckIr` semantic drift (not just trivial arithmetic)?
  3. For Step 6.3 (`exact3` Wasm drawer), should Laser emit Wasm export/custom-section metadata directly via a small declarative flag/attribute (`--wasm-abi=exact-drawer` or generic `--wasm-memory-pages`/`--wasm-custom-section` flags) versus a thin C shim, so we don't hardcode `exact3`-specific knowledge into `laserc`?
  4. Should `ibex3-laser-optin` be split into 3 smaller independent PRs (A1 `ibex-seam`, A2 `ibex-bc`, A3 `ibex-vm`) rather than one 11k-LOC combined PR?
