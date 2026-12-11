# LLP 0022 — Post-Phase-6 Empirical Reassessment, `expo/ibex` Landing Findings, & Phase 7 Options

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Codegen, Build/Cache, Consumers
**Author:** Antigravity (empirical post-Phase-6 & sibling-branch audit)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0011.000](0011.000-laser-v2-core-spec.spec.md), [LLP 0020](0020-post-phase-5-empirical-reassessment-and-phase-6-options.research.md), [LLP 0020.000](0020.000-phase-6-consumers-lean-repair-and-4arm-fuzz.rfc.md)

*(Number note: `0021` is already allocated on sibling worktree branch `laser3` (`llp/0021-laser3-in-ibex3.rfc.md`); per LLP numbering invariants, this document allocates `0022` so numbers never collide across branches.)*

---

## Summary

Phase 6 ([LLP 0020.000](0020.000-phase-6-consumers-lean-repair-and-4arm-fuzz.rfc.md)) closed every planned gate **and** landed all three opt-in consumer PRs onto upstream `expo/ibex` `main` (`d67465b`), plus proved the second consumer (`exact3` Wasm32 drawer) **775 B below** its 2,048 B Brotli ceiling:

- **Live `expo/ibex` landing (`[observed]`, 2026-12-11):**
  - **PR #16** (`d1f0cea`, `ibex-seam --features laser-seam`): `ascii_simd` (`23/23` Lean) + `ibsl_v1` (`44/44` Lean) + parameterized `scripts/sync-laser.sh`. **7/7 CI green** (Linux x86_64, macOS arm64, C ASan+UBSan, Formal Proofs, LibFuzzer, Miri, RustSec).
  - **PR #21** (`1f57c47`, `ibex-bc --features laser-bc-verify`): `ibc_header` + `ibc_decode` + `ibc_cfg` (`249/252` Lean) + active parity tests on valid & corrupt `.ibc` fixtures. **7/7 CI green**.
  - **PR #20** (`d67465b`, `ibex-vm --features laser-arith-dispatch`): `dispatch_arith_laser.h` (`8/8` Lean inline fast paths). **Crucial live-CI win:** `expo/ibex`'s `cargo test --workspace --all-features` automatically exercised `ibex-vm --features laser-arith-dispatch` under `ibex-ts`'s `four_arm_differential_fuzzer` and **caught a real semantic bug** (`ARITH_SHR` used Laser's logical right shift `>>` on `i32` instead of JS signed arithmetic right shift on negative values!). Fixed in Laser (`cf387e58`, `8/8` Lean) and resynced (`18f9a98`), after which **7/7 CI passed** (including `C ASan + UBSan --all-features` across all 3 Laser features simultaneously!).
- **Dual-target Native + Wasm32 second consumer (`[observed]`, commit `df177e15`):**
  - `targets/target_c_exact_drawer/laser/caltrain_map.lsr` (RFC-3629 UTF-8 validation, packed binary `Args` decoding, IEEE-754 geometry, `MutSlice[u64]` output) + 20-LOC `wasm_shim.c`: **`74/74` (100%) Lean-certified**, **`0` interior runtime checks emitted**, passes exact port of `exact3/web/src/drawing_module.rs`, **`2,413 B` raw / `1,273 B` Brotli (q11/w22)** (limit: `2,048 B`), and **14/14 bit-exact 4-way parity** against `exact3`'s `map-body.rs` (Native `-O3` == ASan/UBSan == Pilot == Wasm32 Node 24).
- **Corpus Lean certification (`[observed]`, 2026-12-12 at `cf387e58`):**
  - Across **all 15 `.lsr` files** in the repository: **`669 / 674` (99.3%)** sites Lean-certified, with `Checker.lean` and the 6-file `BigStepSoundness` Lean proof still **100% frozen** (`0 sorry`, 3 axioms).
  - **11 of 15 files are at 100.0%** (`slab_scan` 5/5, `fmt_bytes` 24/24, `sha256` 121/121, `a0_kernel` 7/7, `ascii_simd` 23/23, `ibsl_v1` 44/44, `dispatch_arith_laser` 8/8, `http1_parse` 31/31, `webhook_json` 45/45, `conn_machine` 33/33, `caltrain_map` 74/74).
  - Only **5 uncertified sites remain in the entire repo** (and Step 6.0b's `--lean` repair packets pinpoint every single one): `examples/http_head.lsr` (2 sites), `ibc_header.lsr` (1 site: `stride64 >= 1` lost across `as_u64` cast), `ibc_decode.lsr` (1 site: forward intra-module call), `ibc_cfg.lsr` (1 site: `pc_handles.len >= 1` after `ArenaPush`).
- **Edge-2 TCB fuzzer (`[observed]`, commit `c44ec5d0`):** `fuzz_4arm_lean` runs 252 deep/stateful functions × 4 inputs (`1,008` Oracle A executions with `0` unsound deletions + `840` Oracle B `--eval-trace-batch` replays with `0` desyncs + `3/3` negative controls) in **`20.75 s`**.

Simultaneously, a parallel exploratory worktree (`laser3` branch, `a1144d10`, `LLP 0021` by Codex) ran concrete benchmarks probing **Laser vs `.ibx.ts` vs Rust inside `ibex3`**, producing sobering empirical data that directly bears on Laser's next phase!

---

## 1. Hard Empirical Findings Post-Phase-6 (`[observed]`, 2026-12-12)

### 1.1 Finding 1 — The Parallel `laser3` Experiment (`LLP 0021`) Surfaced Three Uncomfortable Truths (`[observed]`)
Inspecting `/home/ccheever/projects/laser3` (`a1144d10`, `llp/0021-laser3-in-ibex3.rfc.md`) and `/home/ccheever/projects/ibex3-laser3` (`97262db`) reveals concrete measurements we must face honestly rather than ignore:

1. **Cold/fresh single-module build cost (`[observed]`):**
   - On a single small module (`ascii_simd`) with a prebuilt host: `laser build --dev --lean` took **`121 ms` object (`222 ms` total)** vs `.ibx.ts` **`89 ms` (`190 ms`)** vs direct `rustc` **`32 ms` (`130 ms`)**!
   - Why? Two self-inflicted bottlenecks in `laserc`:
     1. `laser-sunfish` spawns external clang + probes toolchain per process and re-runs `laser-lean-check` even on a CAS hit (`52 ms` fresh-process hit);
     2. Clang reparses the 738-line `laser_rt.h` from scratch on every compile (`65 ms` standalone clang). With a resident worker + precompiled `laser_rt.h.pch` + shared host, `laser3` measured **`36 ms` object / `79 ms` total** (down from `218 ms`, matching incremental Cargo's `85 ms` and close to direct `rustc`'s `66 ms`!).
2. **Real-world ownership gap in Laser v2 (`[observed]`):**
   - Before `laser3` Milestone 1 (`aa1aafce`), returning a `Record` or `Sum` containing a moved linear/affine resource (`FrameAction.Publish(move writer, used)`) failed with `LSR1005` because v2's `laws.rs` / `drops.rs` only tracked bare locals, not linear/affine fields inside records and sums!
   - Even after `laser3` fixed aggregate ownership (`aggregates.rs` + `moves.rs` + `constructors.rs`) and built a checked `ibex-seam` frame binding (`FrameProtocol.lean`), `laser3` concluded honestly: *"Use Ibex TS for this frame app. The host already has enough information to enforce the handoff... Keep the next Laser trial behind the host boundary and measure a path that actually transfers ownership."*
3. **Laser vs `.ibx.ts` strategic differentiation (`[observed]` + `[inferred]`):**
   - For simple pure numeric/byte loops called from JS inside `ibex3`, `.ibx.ts` already exists, compiles faster today (`89 ms` vs `121 ms`), and ties Laser on runtime (`1.006 µs` vs `0.996 µs` on 256-word frame fill; `177.9 ns` vs `172.4 ns` on 64B ASCII).
   - Where **Laser actually beats `.ibx.ts` AND differentiates from Rust**:
     - **A. Behind-the-host native systems kernels in `ibex3`, `exact3`, `snapback6`, and Exposé OS** where `.ibx.ts` is NOT used (C11/Rust-host crates: `ibex-seam`, `ibex-bc`, `ibex-vm`, `exact3` freestanding `<2 KiB` Wasm drawers, `snapback6-wire` codecs) — delivering **machine-checked Lean 4 safety proofs** (`0` interior checks, `0` unsafe blocks in authored `.lsr`) + **multi-target portability** (one `.lsr` -> native C11 + freestanding `< 1.3 KiB` zero-import Wasm32)!
     - **B. Real linear-resource / protocol ownership** (transferring move-only handles/tokens/writers cleanly through sums & records without Rust lifetime graphs), IF we bring `laser3`'s clean aggregate-ownership upgrade onto `main`!

### 1.2 Finding 2 — Live `expo/ibex` Adoption Is Still Opt-In Only (`[observed]`)
All three `expo/ibex` PRs (#16, #20, #21) landed behind opt-in Cargo features (`laser-seam`, `laser-arith-dispatch`, `laser-bc-verify`):
- **Good news:** `expo/ibex`'s CI runs `cargo test --workspace --all-features` AND `C ASan + UBSan --all-features`, so **every future PR on `expo/ibex` ALREADY continuously tests all three Laser integrations** under tests, Clippy `-D warnings`, and ASan+UBSan!
- **Real gap:**
  1. **Default builds of `expo/ibex` still run the old Rust/C implementations** (`default = []` in `ibex-seam`, `ibex-bc`, `ibex-vm`), so Laser isn't yet carrying real default production load — and `ibex-bc` still keeps both the Rust verifier and the Laser verifier side by side (`ibex-bc` isn't even calling `laser_verify::verify_module_full` from `verify.rs`, only from its parity test!).
  2. **The `ARITH_SHR` bug caught by `expo/ibex` CI exposes a real Laser language footgun (`[observed]`):**
     - In `crates/laser-emit-c/src/emit_expr.rs:360` and `crates/laser-pilot/src/eval_pure.rs:85` and `Semantics.lean:115`, `i32 >> sh` casts `lhs` to `uint32_t` (a **logical** right shift, zero-filling the sign bit!), NOT an arithmetic right shift!
     - Any human or agent coming from Rust, C, JS, or Go expects `i32 >> sh` to be arithmetic (sign-extending) right shift (or at minimum expects an explicit `shr_arith` / `>>>` distinction so they don't silently get logical shift on signed integers!). Because `dispatch_arith_laser.lsr` didn't test negative `i32 >> 1` before PR #20, the bug escaped all Laser tests and only got caught by `expo/ibex`'s `four_arm_differential_fuzzer`!
  3. **No `ibex` CI check for `sync-laser.sh` or `laser_rt.h` drift** across `ibex-seam` and `ibex-bc` (each crate carries its own copy of `laser_rt.h`, currently identical at `726` LOC).

### 1.3 Finding 3 — `exact3` Caltrain Drawer Passed With Huge Margin, Not Yet Wired Into `exact3` (`[observed]`)
- `targets/target_c_exact_drawer/laser/caltrain_map.lsr` compiled to **`1,273 B` Brotli (q11/w22)** (`775 B` below `exact3`'s `2,048 B` ceiling!), **`74/74` (100%) Lean-certified**, with **0 `unsafe`** in the `.lsr` (replacing Rust `drawer.rs`'s `#![no_std]` + `#[panic_handler]` + 3 `unsafe` blocks) and **14/14 bit-exact parity** vs `map-body.rs`.
- **Gap:** It has only been validated against our ported `check_exact3_drawing_module` in `laser-sunfish/tests/exact3_drawer_parity.rs` — **not yet run through `exact3`'s actual `web/src/drawing_module.rs` (`wasmparser`), `exact3`'s `drawing.test.mjs` / Playwright browser worker tests, or `exact3`'s native host parity suite (`home_parity.rs`)!**

### 1.4 Finding 4 — Laser Codebase File Caps & Remaining Sharp Edges (`[observed]`)
Direct `wc -l` check on `main` (`cf387e58`):
- `crates/laser-pilot/src/lib.rs`: **`1,453` LOC** (`47` lines below the `1,500`-LOC cap — next file to split before adding features!)
- `crates/laser-verify/src/witness_stmt.rs`: **`1,354` LOC** (`146` lines headroom)
- `crates/laser-verify/src/witness.rs`: **`1,323` LOC** (`177` lines headroom)
- `crates/laser-ir/src/elaborate_expr.rs`: **`1,283` LOC**
- `crates/laser-verify/src/verify_t1.rs`: **`1,251` LOC**
- `lean/LaserCheck/LaserCheck/ExprSoundness.lean`: **`793` LOC** (frozen, `<= 800` cap)
- **Other concrete technical findings:**
  1. **Sunfish cache hit latency (`[observed]`):** `laser build --lean` currently re-invokes `laser-lean-check` even on a CAS hit (`52 ms` vs `< 5 ms` expected!) instead of keying the cached object + mask hash on `(ir_hash, dep_lsri_hashes, lean_checker_sha256, opt_flag)`.
  2. **Clang PCH / warm incremental latency (`[observed]` from `laser3`):** Precompiling `laser_rt.h` into a cached `.pch` in Sunfish (keyed by `blake3(LASER_RT_H) + cc_fingerprint + flags`) cut Clang object compile time in half (`74 ms -> 36 ms`) with **byte-identical `.o` output** — zero language churn, pure Sunfish win!
  3. **Diverged `laser3` branch (`a1144d10`):** Sitting in `/home/ccheever/projects/laser3` with ~2,000 LOC of clean aggregate-ownership tracking (`aggregates.rs`, `constructors.rs`, `moves.rs`, `ownership_tests.rs`, `FrameProtocol.lean`) that is NOT merged into `main`. Letting `main` and `laser3` drift further risks a painful fork.
  4. **5 remaining uncertified sites in the 15-file corpus (`669/674`):** `ibc_decode.lsr` (1 forward call — trivial reorder), `ibc_header.lsr` (1 `u32 -> u64` cast losing `stride >= 1`), `ibc_cfg.lsr` (1 `pc_handles.len >= 1` after `ArenaPush`), `http_head.lsr` (2 sites).
  5. **Third consumer (`snapback6/crates/wire`):** `codec.rs` (373 LOC) + `row.rs` (538 LOC, `CanonicalF64` + big-endian wire framing) is a clean `#![no_std]` Tier-1 framing/validation kernel, though full decode builds `alloc` `Vec`/`BTreeMap` trees.
  6. **Functional correctness vs safety proofs (`[observed]` in `LLP 0021`):** Lean currently proves *absence of modeled traps* (`no_trap`, `bounds_eliminated`) and linear `ensures:` — it does NOT yet prove functional correctness (e.g., `ascii_simd` returns `true` iff all bytes `< 128`, or `ARITH_SHR` matches ECMAScript `>>`)! As PR #20 just proved, a `100%` Lean-certified function (`6/6`!) can still have a semantic bug (`>>` logical vs arithmetic) if the language semantics or functional spec doesn't catch it.

---

## 2. Strategic Fork: What Should Phase 7 Actually Optimize For? (`[inferred]`)

With Phase 6 complete and all 3 opt-in PRs merged into `expo/ibex`, Laser v2 has crossed from "compiler prototype" to "merged opt-in dependency in a real product repo + proven `< 1.3 KiB` Wasm32 drawer." There are four distinct directions Phase 7 could prioritize:

| Direction | Core Bet | Pros | Risks / Costs |
|---|---|---|---|
| **Option A — Production Default Graduation & Real Consumer Wire-Up (`ibex` default-on + real `exact3` integration)** | Turn Laser from "merged opt-in" into **actually running by default** in `expo/ibex` (starting with `ibex-seam` `laser-seam` default-on + A2 parity coverage in `ibex-bc` + A3 perf benchmark decision) AND wire `caltrain_map.lsr` into a real `exact3` test/branch passing `exact3`'s actual `drawing_module.rs` + browser worker tests. | Proves real product ownership & daily use; surfaces real bugs (just like PR #20 caught `ARITH_SHR`!); directly answers `LLP 0011`'s thesis. | Requires touching consumer repos (`expo/ibex`, `exact3`) carefully; must benchmark `ibex-seam` & `ibex-vm` honestly so zero regressions land. |
| **Option B — Consolidate `laser3` Ownership + Sub-100ms Sunfish + Signed-Shift Ergonomics** | Cherry-pick/merge `laser3`'s clean aggregate-ownership (`records`/`sums` containing linear/affine resources) onto `main`, fix the `i32 >>` signed-shift footgun (`shr_arith` or clear type/lint rule), split `laser-pilot/src/lib.rs`, and add Sunfish PCH + cached `--lean` hit bypass (`52 ms -> < 5 ms` hit, `120 ms -> ~50 ms` warm edit). | Closes the two biggest compiler/UX flaws (`i32 >>` footgun, `121 ms` build vs `rustc`'s `32 ms`), reconciles the `laser3` fork before it rots, unlocks real ownership protocols. | Mostly internal compiler work if not paired with a real consumer workload that needs aggregate ownership. |
| **Option C — Functional Correctness Proofs / Verified TCB Expansion** | Extend Lean beyond safety/bounds (`CheckIr`) toward functional correctness proofs (e.g., proving `ascii_simd` / `caltrain_map` / `ibsl_v1` match a Lean spec) or mechanizing `witness.rs`. | Raises formal assurance ceiling beyond memory/overflow safety. | High proof-engineering cost (multi-week); `Checker.lean` + 6-file `BigStepSoundness` is currently frozen and clean; doesn't directly drive consumer adoption or build speed. |
| **Option D — Third Consumer (`snapback6-wire` framing validator) + Broaden Stdlib** | Port `snapback6/crates/wire` (`codec.rs` + `row.rs` `CanonicalF64`/frame validator) as Target D. | Third product consumer. | `snapback6-wire` decodes into heap `Vec`/`BTreeMap` trees (partial validator only), while `ibex` default-on and real `exact3` drawer wire-up are higher-leverage, closer to shipping, and already 90% proved. |

---

## 3. Open Directional Questions for the 3-Seat Blind Panel (`Astra 6.3`, `Fable`, `Neon`)

1. **Primary Phase 7 direction:** Should Phase 7 combine **Option A (real consumer graduation: `ibex-seam` default-on + real `exact3` drawer validation against actual `exact3` repo) + targeted Option B (fix `i32 >>` footgun, Sunfish PCH + cached `--lean` hit, split `laser-pilot`, and decide fate of `laser3` aggregate ownership)** — or should we focus purely on one? What should be explicitly CUT?
2. **Signed right shift (`i32 >>` / `i64 >>`) footgun caught by `expo/ibex` PR #20:** Today `i32 >> sh` in Laser is a *logical* right shift across `emit_expr.rs`, `Pilot`, and frozen `Semantics.lean` (so changing `>>` semantics would invalidate or require updating `Semantics.lean`!). Should we (a) forbid `>>` on signed ints (`i32`/`i64`) at Tier-0 and add explicit `asr(x, sh)` / `lsr(x, sh)` intrinsics (zero Lean proof churn if lowered cleanly or keeping `>>` unsigned-only!), OR (b) change `>>` on signed ints to arithmetic right shift and update `Semantics.lean` + re-verify `leanchecker`/`nanoda_bin`, OR (c) add `shr_arith` while keeping `>>` logical?
3. **Fate of the parallel `laser3` branch (`LLP 0021`):** `laser3` added clean record/sum linear-ownership checking (`aa1aafce`, ~1,500 LOC) + `FrameProtocol.lean`, then honestly concluded `.ibx.ts` is fine for the simple frame-length policy and Laser's ownership needs a real multi-step resource protocol behind the host boundary. Should Phase 7 **merge `laser3`'s aggregate-ownership core into `main`** now so the codebase stays unified, OR leave `laser3` archived as an experiment until a concrete consumer protocol demands move-only resources inside records/sums?
4. **Promoting `expo/ibex` from opt-in to default-on:** Which of the 3 merged `expo/ibex` integrations (`A1 ibex-seam`, `A2 ibex-bc`, `A3 ibex-vm`) should actually be promoted toward default-on vs kept opt-in / benchmark-gated, and what hard proof/perf bar should gate turning `laser-seam` on by default?
