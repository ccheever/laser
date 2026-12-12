# LLP 0023 — Post-Phase-7 Empirical Reassessment & Phase 8 Options (Default-On `ibex-seam`, `ibex-bc` Closure, & Third Consumer)

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Codegen, Consumers
**Author:** Antigravity (empirical post-Phase-7 codebase & consumer audit)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0022](0022-post-phase-6-empirical-reassessment-and-phase-7-options.research.md), [LLP 0022.000](0022.000-phase-7-consumers-graduation-signed-shift-and-sunfish-pch.rfc.md)

---

## Summary

Phase 7 ([LLP 0022.000](0022.000-phase-7-consumers-graduation-signed-shift-and-sunfish-pch.rfc.md)) closed every planned gate AND landed **PR #22** (`e3ecf0f`) onto `expo/ibex` `main` (7/7 CI green across Linux x86_64, macOS arm64, ASan+UBSan, Formal Proofs, LibFuzzer, Miri, RustSec):

- **4 merged PRs on `expo/ibex` `main` (`#16`, `#20`, `#21`, `#22`):** All three opt-in Laser features (`laser-seam` `80/80` Lean, `laser-bc-verify` `251/252` Lean, `laser-arith-dispatch` `8/8` Lean) are synced to `laserc@b207e98e398d`, continuously tested under `expo/ibex`'s Linux `--all-features` and `C ASan + UBSan --all-features` CI, with `ibex-seam/src/laser/laser_rt.h == ibex-bc/src/laser/laser_rt.h` enforced both in `scripts/sync-laser.sh` and in `laser_seam_differential.rs`.
- **Real `exact3` validation complete (`[observed]`):** Laser's `caltrain_map.wasm` (`74/74` Lean, `0` interior checks, `0` `unsafe`) passed `exact3`'s actual `exact_static_web::build` (`drawing_module.rs` `wasmparser` + custom section stripping + `bytes.toml` `<= 2,048 B` ceiling: **`2,413 B` raw / `1,273 B` Brotli** vs Rust's `1,976 B` raw / `1,021 B` Brotli) and **8/8 bit-exact byte-identical + trap parity** through `exact3`'s published `drawingWorker` + `packDrawing` JS.
- **External Operator Conformance Oracle & Signed-Shift Safety (`[observed]`):** `>>` on `i32`/`i64` is rejected with `LSR0117` (runtime, `const`, contracts); pure-bit desugared `shr_arith(x, sh)` works across all 4 arms with `0` runtime/Pilot/Lean churn; `op_conformance.rs` checks **1,796** scalar/cast/float edge assertions against Rust stdlib + Node 24 JS; 15-file corpus Lean coverage stands at **`684 / 687` (99.6%)** with `Checker.lean` and the 6-file `BigStepSoundness` Lean proof **100% frozen**.

---

## 1. Hard Empirical Findings Post-Phase-7 (`[observed]`, 2026-12-12)

### 1.1 Finding 1 — Why `ibex-seam` Held Default-On in Phase 7 (And How Surprisingly Small Both Remaining Gaps Are!) (`[observed]`)
In Phase 7.2, `ibex-seam --features laser-seam` already **beat Rust** on large ASCII scans (`0.92×` at 16 KiB, `0.87×` at 64 KiB) and `ASCII_ONLY` 4 KiB slabs (`0.89×`), and tied Rust on ASCII-heavy UTF-8 4 KiB slabs (`121.8 ns` vs `120.8 ns`, `1.008×`). Only **two** concrete micro-gaps held flipping `laser-seam` to default-on:

1. **Gap 1 — Dense multibyte UTF-8 slab validation (`3,751.1 ns` vs `2,204.8 ns`, `1.70×` slower than Rust `core::str::from_utf8`):**
   - Inspecting the generated C11 of `laser_validate_utf8_range` (`ibsl_v1.c`) immediately explains why: on **every single ASCII byte** (`b0 < 0x80`) in a mixed string (`"station_café_東京_payload_0001_🚆"` — where ASCII runs are 8–12 bytes long, shorter than 16 B!), the inner `while (end - i) >= 16` loop executes an unaligned 16-byte SSE2 load + `movemask` that **immediately fails and breaks** on the non-ASCII byte 8 bytes ahead — doing a full `v128_load_u` + `movemask` + branch mispredict on **every single ASCII byte** (`i = i + 1`, then reload `bytes[i..i+16]` again at `i+1`, `i+2`, ...)!
   - Even better: for pure ASCII bytes, checking a tight inner scalar loop (`while i < end && b < 0x80`) or only invoking `v128_load_u` after hitting an 8-byte SWAR / 4-byte ASCII prefix (or breaking straight to the multibyte byte found via `ctz` / simple inner scalar run after a failed 16B load) completely eliminates the repeated failed SIMD loads! Even simpler: in `ibsl_v1.lsr`, after a failed `v128_all_ascii` check on a 16-byte chunk, we KNOW there is a non-ASCII byte inside the next 16 bytes — so scanning up to that non-ASCII byte with a tight `while (i < end) && (bytes.at(i) < 0x80) { i = i + 1 }` **without re-running `v128_load_u` until the multibyte sequence finishes** (plus replacing the nested `if (b0 >= 0xC2 && b0 <= 0xDF)` ladder with a flat branch-minimized range check) should drop dense multibyte UTF-8 from `3,751 ns` down to `<= 2,200 ns` (`<= 1.0×` Rust!) while staying **100% Lean-certified**!
2. **Gap 2 — Tiny-string (`< 16 B`) `is_ascii_simd` FFI overhead (`3.9 ns` vs `2.2 ns`, `+1.7 ns`):**
   - Look at `crates/ibex-seam/src/lib.rs:201–205`: `is_ascii_simd` currently crosses an `extern "C"` boundary (`laser_is_ascii_simd`) even for 3-byte strings like `"id"` or `"mv"`!
   - Meanwhile, `ibex-seam`'s `src/lib.rs` (4,096-row Zero-Copy bench) calls `is_ascii_simd` on short string fields (`"alpha"`, `"zone1"`), explaining the tiny `0.316 ms` vs `0.302 ms` (`+14 µs`) difference.
   - **Two honest options:**
     - **(i) Pure Laser LTO / inline header (`--emit-inline-header`):** Not directly inlinable into Rust without cross-language LTO (`-Clinker-plugin-lto`), which `ibex` doesn't enable by default.
     - **(ii) Measure whether `< 16 B` really matters vs keeping a clean `<= 8 B` pure-Rust inline fast path OR keeping `laser-seam` opt-in vs default-on:** Wait — if `is_ascii_simd` delegates `bytes.len() < 16` in Rust, does that cheat the "Laser replaces Rust" thesis, OR is `TypedSlab::from_shared_bytes` (full binary slab validation) + `>= 16 B` SIMD scan the actual systems kernel while tiny `< 8 B` inline checks are inherent FFI overhead? Note also: **macOS arm64 CI in `expo/ibex` (`.github/workflows/ci.yml:242`) currently runs `cargo test --workspace` WITHOUT `--all-features`** — so turning `laser-seam` default-on is ALSO the first time `expo/ibex`'s macOS arm64 CI (and `fuzz_web_seam` + `miri`!) will exercise `laser-seam` on every PR! (And check `miri`: does `ibex`'s Miri job run `ibex-seam`? Inspecting `.github/workflows/ci.yml:195–205`: Miri runs ONLY `ibex-value`, `ibex-bc --lib`, `ibex-heap`, `ibex-vm` — NOT `ibex-seam`! So flipping `laser-seam` default-on does NOT break Miri!)

### 1.2 Finding 2 — `crates/laser-ir/src/elaborate_expr.rs` Is 47 Lines Under the 1,500-LOC Hard Cap (`[observed]`)
- `crates/laser-ir/src/elaborate_expr.rs`: **`1,453` LOC** (`47` lines of headroom before `npm run check` fails!).
- `crates/laser-verify/src/witness_stmt.rs`: **`1,354` LOC** (`146` lines headroom).
- `crates/laser-verify/src/witness.rs`: **`1,323` LOC** (`177` lines headroom).
- Any non-trivial language or IR work in `laser-ir` will trip the 1,500-LOC cap unless `elaborate_expr.rs` is cleanly split first (e.g., extracting `elaborate_calls.rs`).

### 1.3 Finding 3 — `ibex-bc` A2 Verifier Is Only ONE Feature Away From Full Parity With Rust `verify.rs` (`[observed]`)
Inspecting `crates/ibex-bc/src/verify*.rs` and Phase 7.2's expanded A2 parity test:
- Laser A2 (`ibc_header` `87/87` + `ibc_decode` `87/87` + `ibc_cfg` `77/78` = **`251/252` Lean**) already passes every structural, header, jump-target, exception-handler, register-bounds, `LoadCell`/`StoreCell`, `PutOwnBySlot`, `SetClosureUpval`, and intra-procedural cell-escape check — **at 6–23% faster than Rust** (`LLP 0015.003` / `A2_SURFACE.md`).
- The **sole documented semantic gap** keeping `ibex-bc` from routing `verify_function` through Laser A2 is **inter-procedural `UpvalDemands`** (256-bit `cell` / `value` upvalue-kind demand bitsets propagated from child closures to enclosing `NewClosure` / `NewClosure1` / `SetClosureUpval` instructions, `verify_core.rs:36–788`!).
- Even more interesting: `verify_core.rs` represents `UpvalMask` as `[u64; 4]` (4 × `u64` = 256 bits — fixed-size `Copy` record in Laser!) and propagates demands via a bounded monotone worklist over `func_id < num_functions` (pure Tier-2 `Arena` / `FixedArray` — zero GC, zero Rust `HashMap`!).

### 1.4 Finding 4 — Third Consumer Candidate (`snapback6/crates/wire`) vs Deepening Existing Two Consumers (`[observed]`)
- **`snapback6/crates/wire`** (`codec.rs` 373 LOC, `row.rs` 538 LOC): `#![no_std]` strict big-endian binary codec (`SyncRequest`/`SyncReply`, `CanonicalF64` rejecting NaN/±Inf and normalizing `-0.0 -> +0.0`, `RowImage` numbered fields).
  - **Pro:** Clean third real product repo (`snapback6`), exercises big-endian wire parsing (`read_u16_be` / `read_u32_be` / `read_u64_be`) + `CanonicalF64` framing validation + zero-alloc validator.
  - **Con:** `snapback6-wire` decodes into heap-allocated Rust `Vec`/`String`/`BTreeMap` trees, so a Laser kernel can only validate framing (not replace full decode) — whereas `ibex-seam` (default-on!), `ibex-bc` (`UpvalDemands` full parity!), and `exact3` (`caltrain_map.lsr` native + Wasm dual-target!) are **complete end-to-end replacements** where Laser already runs in real repos!
- **Parallel `laser3` branch (`9855a98c`, `LLP 0021`):** Now has 2 additional commits (`laser worker` warm build daemon + batched SHA-256 router speedups). Note: `laser3` is a separate experimental branch owned by Codex; Phase 8 should NOT collide with it or blindly merge 3,500+ LOC of daemon/ownership code without explicit need, though we note its existence honestly.

---

## 2. Strategic Options for Phase 8 (`[inferred]`)

| Option | Core Bet | Pros | Risks |
|---|---|---|---|
| **Track 1 — Graduate `ibex-seam` (`laser-seam`) to Default-On in `expo/ibex`** | Fix the dense-multibyte UTF-8 SIMD bug in `ibsl_v1.lsr` (`3,751 ns -> <= 2,200 ns`, `57/57` Lean), check E2E & micro latency (`<= 1.05×` across ALL slab classes!), enable `--all-features` on `expo/ibex`'s macOS arm64 CI, and flip `default = ["laser-seam"]` in `crates/ibex-seam/Cargo.toml` (keeping `--no-default-features` Rust fallback + differential test oracle!). | **First real default-on production graduation of Laser v2 in a shipping repo!** Proves `LLP 0011`'s thesis on every default `expo/ibex` build on Linux & macOS. | Must prove zero regression on dense UTF-8 & E2E, and zero breakage on `macos-arm64` / `fuzz_web_seam` / downstream `ibex` crates. |
| **Track 2 — Close `ibex-bc` A2's `UpvalDemands` Parity Gap (Real Full-Suite Parity)** | Port `UpvalDemands` (`[u64; 4]` cell/value demand bitsets + monotone cross-function worklist) into `targets/target_a2_ibc/laser/ibc_cfg.lsr` (maintaining `>= 99%` Lean coverage!) so Laser A2 passes **100% of `ibex-bc`'s full `verify_tests.rs` + `pass12_verify.rs` test suite** (including valid cell-capturing closures & recursive closure upval fixpoints!) — turning A2 from a partial parity harness into a complete drop-in `.ibc` verifier! | Proves Laser handles non-trivial inter-procedural static analysis (not just leaf parsers!), unblocking real `verify.rs` delegation in `ibex-bc` and validating Laser's 6–23% speedup over Rust on the **complete** spec. | Complex CFG/closure semantics (`verify_types.rs` is 968 LOC); must not drop Lean coverage or diverge on edge cases (`pass10_pc0_backedge_loop_and_recursive_closure_upval_fixpoint`). |
| **Track 3 — Third Product Consumer (`snapback6/crates/wire` Framing & `CanonicalF64` Validator)** | Build `targets/target_d_snapback_wire/laser/wire_validate.lsr` (100% Lean-certified strict big-endian `SyncRequest`/`SyncReply`/`RowImage`/`CanonicalF64` validator) tested differentially against `snapback6`'s real `crates/wire` test suite. | Proves Laser across **all 3 Exposé product stacks** (`ibex`, `exact3`, `snapback6`). | Partial validator only (cannot replace `Vec`/`BTreeMap` decode); splits focus away from graduating `ibex-seam` default-on & closing `ibex-bc` A2 completeness. |
| **Track 4 — Compiler Hygiene (`elaborate_expr.rs` split + `ibc_cfg` final 1/252 residual -> `252/252` 100% Lean!)** | Split `crates/laser-ir/src/elaborate_expr.rs` (`1,453` → `< 950` LOC) up front so `laser-ir` has headroom, and optionally close the final 1 site in `ibc_cfg.lsr` (`pc_handles.len >= 1` after `ArenaPush` -> **A2 `252/252` = 100% Lean**!). | Keeps repo healthy under 1,500-LOC cap and pushes A1 + A2 + A3 + B + C to **100.0% Lean certification**. | Small housekeeping (~1–2 hours), high leverage prerequisite before any IR edits. |

---

## 3. Open Directional Questions for the 3-Seat Blind Panel (`Astra 6.3`, `Fable`, `Neon`)

1. **Primary Phase 8 bet:** Should Phase 8 focus deeply on **`ibex` graduation & completeness** (8.0 `elaborate_expr.rs` split + 8.1 fix `ibsl_v1.lsr` dense-UTF-8 perf & graduate `ibex-seam` `laser-seam` to **default-on** in `expo/ibex` with macOS CI + 8.2 close `ibex-bc` A2's inter-procedural `UpvalDemands` gap for 100% `verify_tests.rs` parity) — OR should Phase 8 add a 3rd consumer (`snapback6-wire`) instead of `ibex-bc` `UpvalDemands`?
2. **`ibex-seam` `default = ["laser-seam"]` tiny-string (`< 16 B`) trade-off:** On `16 B` inputs, `is_ascii_simd` is `3.9 ns` (Laser FFI) vs `2.2 ns` (inlined Rust), while `16 KiB` is `0.92×` (Laser faster) and `4 KiB` `ASCII_ONLY` slabs are `0.89×` (Laser faster). Once dense multibyte UTF-8 hits `<= 1.05×` Rust, should `is_ascii_simd` (a) keep calling Laser for ALL lengths (accepting `+1.7 ns` on tiny `< 16 B` strings so 100% of execution goes through Laser, gated by E2E `<= 1.05×`), OR (b) use an inline `< 16 B` Rust fast path and call Laser for `>= 16 B` + all `TypedSlab` validation?
3. **`ibex-bc` A2 `UpvalDemands` completeness:** Is porting `UpvalDemands` (256-bit `[u64; 4]` bitsets + inter-procedural fixpoint) into `ibc_cfg.lsr` worth the complexity in Phase 8 (turning A2 into a complete drop-in `.ibc` verifier passing 100% of `ibex-bc`'s own test suite), or is `verify_types.rs` better left in Rust while Laser handles only Stage 1 + Stage 2a?
4. **`exact3` drawer next step:** We validated `caltrain_map.wasm` (`1,273 B` Brotli, `74/74` Lean) against `exact3`'s real `exact_static_web::build` + published `drawingWorker` JS locally. Should Phase 8 leave `exact3` as a completed proof point (no PR to `exact3` since Chromium isn't runnable on this host and `exact3` has its own lane workflow), or do anything further on `exact3`?
