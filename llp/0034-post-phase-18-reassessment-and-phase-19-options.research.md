# LLP 0034 — Post-Phase-18 / Target-D Empirical Reassessment & Phase 19 Options

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, CLI, Interop, Ibex3
**Author:** Charlie Cheever (with Antigravity)
**Date:** 2026-12-12
**Related:** [LLP 0032.000](0032.000-phase-17-plan.rfc.md), [LLP 0032.001](0032.001-phase-18-conformance-build-verdict-and-docs.research.md), [LLP 0033](0033-target-d-levenshtein-benchmark-and-simd-movemask.research.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md)

---

## 1. Empirical State at `ccheever/laser@dd2d3040` & `expo/ibex@fd7712a` (`[observed]`)

- **Laser v2 (`ccheever/laser@dd2d3040`):**
  - `7` zero-external-crate workspace crates (`37k` LOC, largest source file `1,289` LOC `< 1,500` cap), `lean/LaserCheck` frozen (`0` lines modified since Phase 6 `f184c85e`).
  - **`23/23` `.lsr` files (`1,779/1,779` proof sites, `0` residual runtime checks)** 100.0% Lean 4 certified across `examples/`, `std/`, and Targets `A0–A4`, `B`, `C`, and `D`.
  - Target D ([LLP 0033](0033-target-d-levenshtein-benchmark-and-simd-movemask.research.md)) added portable `v128_movemask_msb` / `v256_movemask_msb` (`0` lines in `lean/`) and proved Laser beats C/C++/Rust/Blood/Oil on `bddicken/languages` Levenshtein (`35.48 ms` strict classic 4-row tiled WF vs Rust `54.43 ms` / C `79.72 ms`; `1.785 ms` Two-TU AVX2 bit-parallel Myers WF = `44.7×` faster than C / `30.5×` faster than Rust).
  - All workspace tests, Targets A0–A3 + D, Target B DST (`1,000` seeds, `11/11` cov), Target C Wasm32 (`1,273 B` Brotli), and `npm run check` (`1.94 s`, `0` errors) pass.
- **`expo/ibex` (`fd7712a`, 15 merged Laser PRs, all 7/7 CI green):**
  - **Already graduated default-on:** `ibex-seam` (`default = ["laser-seam"]`), `ibex-bc` Stage 1 (`default = ["laser-bc-stage1"]`), `ibex-vm` SIMD (`default = ["laser-vm-simd"]`, `0` handwritten SIMD intrinsics remaining across `ibex-seam` + `ibex-bc` + `ibex-vm`).
  - **Two remaining opt-in features in `expo/ibex`:**
    1. `ibex-vm`'s `laser-arith-dispatch` (Target A3 inline header, `11/11` Lean): tested today on `expo/ibex@fd7712a` — `laser_arith_dispatch_parity` passes `2/2`, paired release timing on 6M arithmetic/bitwise loop iterations is **`55.57 ms` vs `54.65 ms` default C (`1.017×` parity)**, already exercised on `macos-arm64` CI and Clang ASan/UBSan `--all-features` CI.
    2. `ibex-bc`'s `laser-bc-verify` (Target A2 Stage 2a/2b `.ibc` verifier, `743/743` Lean): tested today on `expo/ibex@fd7712a` — `laser_bc_step92b_parity` passes `3/3` (incl. `10,000`-graph closure fuzz), real compiled `.ibc` corpus runs at **`0.958×` Rust (`9.66 ms` vs `10.08 ms`, `17/17` fns, `0` deferred)**. **Crucial TCB boundary (`TCB.md` #6 & #12):** `ibex-bc::verify_function` is currently backed by Verus-verified `crates/ibex-bc/src/verify_core.rs` (`285` Verus obligations), and `ibex-compile` / `ibex-aot` use `verify_function_cached` / `verify_function_demands_cached` returning `UpvalDemands` (which Laser A2's `verify_module_full` / `verify_function_full` does not currently export). Therefore, replacing Verus `verify_function` with Laser A2 would trade Verus functional-correctness proofs for Laser's no-trap IR proofs unless paired/conjoined or left as an explicit opt-in/dual-oracle!
  - **Tiny header drift to sync cleanly:** Target D added `laser_v128_movemask_msb` + `laser_v256_movemask_msb` (`+34` lines) to `crates/laser-emit-c/src/rt_h.rs`, so `expo/ibex`'s `scripts/sync-laser.sh` will bring all three `ibex` crates back to 100% byte-identical `laser_rt.h` alongside any `expo/ibex` graduation PR.

---

## 2. Two Remaining High-Leverage Gaps for Phase 19

1. **Gap 19.1 — Default-Lean Certification Policy in `laser build` / `laser verify` / `laser audit` (Fable Review #1 from `LLP 0032.000`):**
   - `[observed]` Today `laser build foo.lsr` (without `--lean`) deletes bounds/overflow checks and emits C/Wasm/`.o` trusting only the unverified Rust Tier-1 Octagon verifier — even when `foo.lsr` declares `certify: bounds_eliminated, no_trap`! Every `expo/ibex` and repo target had to remember to pass `--lean` manually.
   - **Proposed fix:** For any module containing at least one function with a non-empty `certify:` clause:
     - **`laser build` (native, multi-file, `--emit-inline-header`, and `--target=wasm32`)** automatically enables Lean 4 verification (`fail-closed` if `laser-lean-check` is absent OR if Lean rejects any `certify:` obligation or cutpoint!).
     - Add an explicit opt-out flag **`--tier1-only`** that skips Lean and stamps `provenance: tier1-octagon (UNVERIFIED --tier1-only)` into the generated `.c`/`.h`/`.rs` provenance banner and CLI output (rejecting `--lean` + `--tier1-only` together with exit code `2`).
     - Keep `--lean` accepted as an explicit/idempotent flag (so every existing script/CI command continues working identically, AND forces Lean even on modules with no `certify:` clauses).
     - Decide whether `laser verify` / `laser audit` should also auto-enable Lean on `certify:` modules (with `--tier1-only` opt-out) OR keep `verify`/`audit` consistent with `build`!
2. **Gap 19.2 — `expo/ibex` Graduation of `ibex-vm` `laser-arith-dispatch` (A3) + `sync-laser.sh` + Decision on `ibex-bc` Stage 2 (`laser-bc-verify`):**
   - **A3 (`ibex-vm::laser-arith-dispatch`):** Graduate `laser-arith-dispatch` to `default = ["laser-vm-simd", "laser-arith-dispatch"]` in `crates/ibex-vm/Cargo.toml` (keeping `--no-default-features` / Miri fallback to hand-written C intact, syncing `laser_rt.h` via `scripts/sync-laser.sh`, verifying full `conformance.mjs` + `IBEX_GC_STRESS=1` + `test262-core.mjs` + CI 7/7 green, and updating `TCB.md` #4/#12). Wait: check whether `dispatch.c` `#else` dead branches should be kept for `--no-default-features` or if `laser-arith-dispatch` default-on adds any binary-size / compile-time / perf regression across real JS benchmarks (`conformance.mjs`, `real-libs.mjs`).
   - **A2 Stage 2 (`ibex-bc::laser-bc-verify`):** Decide honestly between:
     - **Option A (Recommended):** Keep `laser-bc-verify` **opt-in** in `ibex-bc` (`default = ["laser-bc-stage1"]`) because `verify_function` is already backed by Verus-verified `verify_core.rs` (`285` functional-correctness proofs, `TCB.md` #6/#12) and `verify_function_demands_cached` returns `UpvalDemands`; graduating Stage 2 default-on would weaken `ibex-bc`'s Verus functional-correctness claim unless Laser ran *in addition* to Rust (2x verify time!). Instead, keep `laser-bc-verify` compiled & tested in CI (`--all-features`) as a Lean-certified dual-oracle/opt-in alternative, and document this TCB boundary explicitly.
     - **Option B:** Wire `laser-bc-verify` default-on for `verify_function` (keeping `verify_core` conjunction or replacing `verify_function_structure` only), accepting the TCB tradeoff or `UpvalDemands` export plumbing.
3. **Gap 19.3 — Optional Consumer Expansion (`snapback6` / `exact3`):**
   - Worth checking with the panel whether Phase 19 should stay focused and clean on **(19.1 Default-Lean `certify:` policy + 19.2 `expo/ibex` A3 graduation & `sync-laser.sh`)** OR also pull in a new `snapback6` / `exact3` consumer kernel in the same phase.

---

## 3. Focused Panel Questions

1. **Q1 (Default-Lean `certify:` Policy):** Should `laser build` (and `laser verify` / `laser audit`?) automatically require Lean 4 verification whenever a module has any `certify:` clause, failing closed if `laser-lean-check` is missing, with an explicit `--tier1-only` opt-out stamped into provenance banners? Is there any build-ergonomics, CI, or soundness trap with making Lean default on `certify:` across `build`, `verify`, and `audit`?
2. **Q2 (`expo/ibex` Graduation — A3 Default-On vs A2 Stage 2):** Should Phase 19 graduate `ibex-vm`'s `laser-arith-dispatch` (A3) to default-on while keeping `ibex-bc`'s Stage 2 `laser-bc-verify` opt-in to preserve Verus `verify_core.rs`'s `285`-obligation functional-correctness TCB (Option A) — or is graduating A3 itself questionable given `1.017×` (`+0.9 ms` on 6M ops) and C-dispatch TCB, or should A2 Stage 2 graduate instead?
3. **Q3 (Phase 19 Scope):** Should Phase 19 be strictly **(19.1 Default-Lean CLI/build policy + 19.2 `expo/ibex` sync/graduation)**, or is there a more fundamental remaining gap in Laser v2 itself (e.g. compiler/language/target) that should take priority?
