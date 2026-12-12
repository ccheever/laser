# LLP 0025 — Post-Phase-9 Empirical Reassessment & Phase 10 Options (Multi-Consumer Packaging & `std/utf8.lsr`, `ibex-bc` Assurance Architecture + Stage 1 vs `9.2b` `UpvalDemands`, & `laser3` Build-Speed Harvest)

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Packaging, Consumers
**Author:** Antigravity (empirical post-Phase-9 codebase, packaging, `ibex-bc`, & `laser3` audit)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0024](0024-post-phase-8-empirical-reassessment-and-phase-9-options.research.md), [LLP 0024.000](0024.000-phase-9-ibex-vm-a3-and-ibex-bc-full-parity.rfc.md)

---

## Summary

Phase 9 ([LLP 0024.000](0024.000-phase-9-ibex-vm-a3-and-ibex-bc-full-parity.rfc.md)) landed cleanly on both `ccheever/laser` (`8965813a`) and `expo/ibex` (`8f733aa` — PR #25 and PR #26 both **7/7 CI green**, bringing `expo/ibex` to **8 merged Laser PRs**), with `lean/` **100% frozen** (`0` lines touched since Phase 7):

- **Every production Laser target is 100.0% Lean-certified with `0` runtime checks emitted:**
  - `A1` (`ibex-seam`): **`85/85` Lean**, `0` checks emitted — **DEFAULT-ON** in `expo/ibex`, `1.27×–2.00×` faster than Rust across all 4 slab text classes.
  - `A2` (`ibex-bc`): **`531/531` Lean**, `0` checks emitted — opt-in 4-module leader-indexed verifier (`ibc_manifest` + `ibc_header` + `ibc_decode` + `ibc_cfg`), **`0.550×` Rust** (`1.82×` faster) on real compiled JS modules, `10,000`-case fuzz with `0` disagreements & `0` traps; only 2 Phase 10 (`9.2b`) kinds remain deferred (`inst.closure_uninit`, inter-procedural `UpvalDemands`).
  - `A3` (`ibex-vm`): **`11/11` Lean**, `0` checks emitted — opt-in pure-bit zero-`libm` `ToInt32` + Apple Silicon `fjcvtzs` executing natively on `macos-arm64` CI, `-1,587 B` smaller `ibex_dispatch_enter`, `0.960×` 20-workload geomean.
  - `B` (`edge_router`): **`254/254` Lean**, `0` checks emitted; `C` (`exact3` Caltrain Wasm drawer): **`74/74` Lean**, `1,273 B` Brotli.

---

## 1. Hard Empirical Findings Post-Phase-9 (`[observed]`, 2026-12-12)

### 1.1 Finding 1 — Two Structural Multi-Consumer Packaging Walls Discovered in Phase 9 (`[observed]`)
When Phase 9 tried to extract Phase 8's `100%`-Lean SWAR+SIMD `validate_utf8_range` into `std/utf8.lsr` for shared reuse between `ibex-seam` (`ibsl_v1.lsr`) and `ibex-bc` (`ibc_manifest.lsr`), we hit **two concrete compiler architecture walls**:

1. **Global C symbol ODR collisions across sibling consumer crates (`emit.rs:279,335`, `ffi.rs:148,292,396`):**
   - `laser-emit-c` unconditionally emits every exported C function as `laser_<fn_name>` with **no symbol prefix or module/target namespace**.
   - Meanwhile, ROM constants ALREADY use `laser_rom_<mod>_<name>` (`emit.rs:257,268`), and `ImportedFnMeta` ALREADY stores `module: String` (`ir.rs:554`)!
   - When `ibex-seam` (linked via `libibex_seam_laser.a`) and `ibex-bc` (linked via `libibex_bc_laser.a`) BOTH compile a shared `std/utf8.lsr` into their respective `src/laser/`, linking any binary containing both crates (`ibex3`, `ibex3-agent`, `cargo test --workspace --all-features`) fails with a **duplicate symbol linker error** (`laser_validate_utf8_range`)!
   - **Clean fix (`--symbol-prefix <pfx>` in `EmitOptions` + `laser build`):** Adding an optional `symbol_prefix: Option<String>` (default `"laser_"` for 100% backwards compatibility; e.g. `--symbol-prefix ibex_seam_` / `--symbol-prefix ibex_bc_`) to `EmitOptions`, `emit.rs`, `ffi.rs`, `emit_stmt.rs` (for `__modcall_` + local calls + ROMs!), and `laser build --emit-abi` completely eliminates cross-crate ODR collisions while preserving clean unprefixed Rust wrapper names (`pub fn validate_ibsl_v1(...)`)!
   - *Alternative to consider:* Bundling `std/` helpers as `static` inside each importing TU OR emitting `<prefix><fn>` across all TUs of a target. Note that `--symbol-prefix` solves BOTH `std/` sharing AND prevents accidental collisions if two crates define helpers with the same name (`decode_uleb`, `check_bounds`, etc.), AND works cleanly with multi-TU `build.rs` staticlibs!

2. **Cross-module `requires:` contract elision under `--lean` (`lean_mask.rs:420–425`):**
   - Inspecting `crates/laser-verify/src/verify_t1.rs:730–761`: Tier-1 Octagons ALREADY verify imported callee `requires:` on `__modcall_*` and set `requires_unchecked = all_ok`!
   - Inspecting `crates/laser-verify/src/lean_mask.rs:420–425` and `crates/laser-ir/src/site_ids.rs:175–183`: under `--lean`, `BuiltinCall` (`__modcall_*`) is NOT assigned a `SiteId` and `lean_mask.rs` forces `*requires_unchecked = false` because `Checker.lean` checks a single module's `FnIr` list without cross-module callee entries!
   - **Key insight (zero `lean/` churn needed!):** For pure/total `std/utf8.lsr` functions like `validate_utf8_range(bytes, start, end) -> bool`, returning `false` on `(start > end) || (end > bytes.len)` (instead of `requires: start <= end; requires: end <= bytes.len`) needs **ZERO `requires:` clauses**, so `contracts.rs:715` sees `im.requires.is_empty()`, preserves `certify: no_trap` on every caller, emits `0` `LASER_TRAP_CONTRACT` checks, and requires **0 lines touched in `lean/`**!
   - *Deeper question for the panel:* Should Phase 10 (a) solve multi-consumer linking via `--symbol-prefix` + total `std/utf8.lsr` (zero `lean/` churn, keeping `Checker.lean` frozen) while measuring whether out-of-line `std.utf8.c` regresses `ibsl_v1` `from_shared_bytes_*` latency (or bundling `static inline` / LTO if needed), OR (b) also support cross-module `requires:` elision in `witness_stmt.rs` (by importing callee `FnIr` contract signatures)? Wait — if `Checker.lean` is frozen, `Checker.lean` ONLY adds a `FnIr` to `callees` after checking that `FnIr`'s own body (`checkModuleMask` lines 640–660), so cross-module `requires:` elision in `Checker.lean` would require either checking the imported module's body inside the same `.lsrw` or modifying `Checker.lean`! Therefore total `std/utf8.lsr` (no `requires:`) + `--symbol-prefix` is 100% compatible with frozen `lean/`.

### 1.2 Finding 2 — `ibex-bc` A2 Assurance Architecture: Stage 1 Default-On vs `9.2b` `UpvalDemands` (`[observed]`)
We audited `crates/ibex-bc` in `expo/ibex` (`8f733aa`) for both paths:

1. **Path A — Graduate `ibex-bc` Stage 1 (`verify_module_header`) to Default-On (`laser-bc-stage1` / `laser-bc-verify`):**
   - **What Verus covers in Stage 1 (`verify.rs:50–155`):** ONLY ONE helper call — `check_table_range` (`verify.rs:163`, called twice for `consts` and `code`)! The other ~700 LOC of Stage 1 (`pack.rs::verify_strings`, `pack_meta.rs::verify_exc`, `pack_meta.rs::verify_funcs`, `pack_meta.rs::verify_debug`, `manifest.rs::verify_cap_manifest`, `pack.rs::validate_obj_tmpl`/`validate_arr_tmpl`) are **unverified Rust**, whereas Laser's `ibc_manifest.lsr` + `ibc_header.lsr` is **100% Lean-certified (`0` runtime checks emitted)**!
   - **CRITICAL BLOCKER CAUGHT BY AUDIT — Miri CI (`ci.yml:197`):**
     - `expo/ibex`'s `miri` CI job runs **`cargo +nightly miri test -p ibex-bc --lib`**!
     - Unlike `ibex-seam` (which Miri does NOT run) and `ibex-vm` (where Miri runs only a mocked Rust reentry test without calling C), **`ibex-bc --lib` directly calls `verify_module_header` in EVERY unit test** (`lib.rs` + `verify_tests.rs`, 16 tests)!
     - **Miri CANNOT execute `extern "C"` FFI calls!** If `verify_module_header` calls C FFI by default without `#[cfg(all(feature = "...", not(miri)))]`, `cargo +nightly miri test -p ibex-bc --lib` **immediately crashes under Miri**!
     - Guarding `#[cfg(all(feature = "laser-bc-stage1", not(miri)))]` keeps Miri testing the pure-Rust fallback (just like `ibex-bc` today) while production builds run Laser Stage 1 — **HOWEVER**, notice two more subtle checks:
       - `ibc_header.lsr:481` currently maps `has_func_file && !has_debug` to `IbcErr.DebugBounds`, whereas `ibex-bc/src/lib.rs:259` asserts `verify_module_header(&bad_flags).err().unwrap().kind == "debug.flags"`! Every single `VerifyError.kind` string asserted by `ibex-bc` tests (`debug.flags`, `debug.bounds`, `manifest.bounds`, `manifest.utf8`, `manifest.profile`, `header.*`, `obj_tmpls.*`, `arr_tmpls.*`) must map 1-to-1 from `IbcErr` discriminants!
       - `ibex-bc` has **9 reverse dependencies** including `ibex-vm`, `ibex-compile`, `ibex-aot`, `ibex-cli`, `ibex-agent`, `ibex-standalone`, `ibex-verify` (and `ibex-bc` is ALSO a `[build-dependencies]` of `ibex-vm/build.rs`!). Compiling C inside `ibex-bc` by default means `ibex-vm/build.rs` links `libibex_bc_laser.a` at host build-script compile time too (worth verifying zero host/target cross-compile issues!).

2. **Path B — Complete `9.2b` (`UpvalDemands` + `inst.closure_uninit`) in Laser A2 (Keeping Opt-In):**
   - Only **2** deferred items remain between Laser A2 (`531/531` Lean) and 100% parity with `ibex-bc::verify`:
     1. Per-closure `cell_init` bitset (`inst.closure_uninit`): tracking which upvalue slots of a closure have been initialized with a `Cell` before it escapes, PLUS `UninitClosure` absorbing join tag.
     2. Inter-procedural `UpvalDemands` SCC fixpoint (`ibc_upvals.lsr`): `Upval(idx)` / `MaybeUpvals` tracking + bounded monotone worklist over reachable closure targets (`enforce_complete = false` during fixpoint, `enforce_complete = true` on root `func_id`, matching `verify_types.rs:83–210` & `verify_core.rs:872–960`).
   - **Memory-safe design (avoiding Phase 9's `BlockState` trap!):** Keep `RegSlot` at **`8 bytes`** (`tag: u8, nuv: u8, side_idx: u16-packed-as-2x-u8, aux: u32`, or `tag: u8, nuv: u8, pad0: u8, pad1: u8, aux: u32`) and store `Mask256` payloads ONLY for `Closure` (`cell_init`) and `MaybeUpvals` slots in a tiny **interned/side `Arena[Mask256]`** indexed by a side-table ID (most registers are `Any`/`Cell`/`Object`/`ConstStr`/`Upval(u)` and allocate **0** side `Mask256` entries!).
   - **Pro:** Drives A2 from 2 deferred gaps to **`0` deferred gaps** across 100% of `ibex-bc`'s full test suite (`verify_tests.rs` + `pass12_verify.rs` + `laser_a2_real_corpus` — including all 3 currently-deferred cell-capturing closures in `laser_a2_real_corpus.rs`!) without touching `ibex-vm/build.rs` or Miri or Verus `verify_core.rs`!
   - **Con:** Keeps `ibex-bc` opt-in (does not add a 2nd default-on crate in `expo/ibex` unless combined with Path A).

### 1.3 Finding 3 — Empirical Audit of Sibling `laser3` Branch (`1d9c7ccc`, 8 Commits) (`[observed]`)
We inspected the 8 commits on `/home/ccheever/projects/laser3` (`LLP 0021`):
- **What `laser3` built:**
  1. `aa1aafce` / `a1144d10` / `27674c41` / `1d9c7ccc`: Frame-writer ownership tracking, Ibex TS interop bindings, and a resident `laser worker` daemon (large architectural fork touching ~2,500+ LOC).
  2. `9855a98c`: Batched SHA-256 native C intrinsic (`sha256.h`) + router optimizations.
  3. **`8d9a9a86` + `a7391762` — Clean, surgical, zero-risk compiler build-speed wins (23–36% CPU reduction!):**
     - `crates/laser-sunfish/src/lib.rs`: Single `clang -v -print-resource-dir` probe instead of spawning `clang` twice per process!
     - `crates/laser-verify/src/cert_extract.rs`: Skip negative-cycle pass in Bellman-Ford when last relaxation pass made no changes, and fast direct scan for single-goal `extract_proof_cert` without allocating a `Prover` hash/lookup table!
     - `crates/laser-sunfish/src/program.rs`: Parallel multi-module `--lean` builds (thread pool over independent DAG levels!).
     - `lean/LaserCheck/LaserCheck/Parser.lean`: Streaming S-expression parser (`95` lines) — NOTE: touching `Parser.lean` would touch `lean/` (though NOT `Checker.lean`/`BigStepSoundness.lean`), so we should keep `lean/` untouched unless the panel explicitly authorizes `Parser.lean`!
- **Takeaway:** Harvesting the **Rust-only** build-speed wins from `8d9a9a86` (`clang_identity()` single probe + `cert_extract.rs` Bellman-Ford early-out & single-goal fast path + optional parallel DAG build in `laser-cli`) is tiny (~100–200 LOC), touches **0 lines of `lean/`**, avoids colliding with `laser3`'s daemon/ownership fork, and directly speeds up every `laser build --lean` and `sync-laser.sh` run!

---

## 2. Strategic Options for Phase 10 (`[inferred]`)

| Option | Core Bet | Pros | Risks |
|---|---|---|---|
| **Track 1 — Multi-Consumer Packaging (`--symbol-prefix`) + Shared `std/utf8.lsr` (Zero `lean/` Churn)** | Add `--symbol-prefix <pfx>` across `EmitOptions`/`emit.rs`/`ffi.rs`/`laser build` (default `"laser_"`), extract total (no-`requires:`) SWAR+SIMD `std/utf8.lsr` (`100%` Lean), consume it from BOTH `ibsl_v1.lsr` (`ibex-seam`) and `ibc_manifest.lsr` (`ibex-bc`), prove zero ODR collisions by linking both crates into one binary (`ibex3` + `--all-features`), and verify zero `ibsl_v1` perf regression! | Solves the **only real multi-crate packaging blocker** in Laser v2; unlocks reusable `std/` libraries across sibling Rust crates in one workspace without touching `lean/`. | Cross-TU call overhead in `ibsl_v1.c -> std.utf8.c` (1 call per slab, should be ~2 ns, must benchmark all 4 slab classes!); requires updating `sync-laser.sh` + `ibex-seam/build.rs` + `ibex-bc/build.rs`. |
| **Track 2A — `ibex-bc` Stage 1 (`verify_module_header`) Default-On Graduation + Assurance-Architecture RFC** | Write explicit Verus-vs-Lean assurance-architecture section (Stage 1 = Lean-certified Laser by default on non-Miri builds; Stage 2b = Verus-verified Rust authoritative!), map all Stage 1 `IbcErr` codes 1-to-1 to exact `VerifyError.kind` strings (`debug.flags`, etc.), benchmark Stage 1 Laser vs Rust, audit `ibex-vm/build.rs` build-dep impact + `CARGO_CFG_FUZZING` in `ibex-bc/build.rs`, and graduate `ibex-bc` Stage 1 default-on (guarded `not(miri)` + `--no-default-features` CI)! | **Second default-on production crate in `expo/ibex`** with **ZERO loss of Verus functional proofs** (`verify_core.rs` stays 100% active for Stage 2b!); replaces ~700 LOC of unverified Stage 1 Rust parsing with `100%`-Lean C11 that is faster than Rust! | `ibex-bc` is a `[build-dependencies]` of `ibex-vm` (host build script compiles C via `cc` — must verify cross-compile/CI build time & `fuzz_ibc_vm` / `miri` cleanliness); exact `VerifyError.kind` parity across every Stage 1 error path must be 100%. |
| **Track 2B — Complete `9.2b` (`UpvalDemands` + `inst.closure_uninit`) in Laser A2 (Opt-In, `0` Deferred Gaps)** | Add side-table `Arena[Mask256]` + `UninitClosure`/`MaybeUpvals` + inter-procedural `UpvalDemands` SCC fixpoint (`ibc_upvals.lsr`) at `>= 99%` Lean, reaching **`0` deferred exceptions** across 100% of `verify_tests.rs`, `pass12_verify.rs`, and `laser_a2_real_corpus.rs` (including all cell-capturing closures!), while keeping `laser-bc-verify` opt-in. | Ultimate proof that Laser handles full inter-procedural static analysis with SCC fixpoints at `>= 99%` Lean and `0` deferred gaps. | Non-trivial complexity (`ibc_upvals.lsr` + SCC cycle requeueing + `VerifyCache`-like convergence); stays opt-in (doesn't ship default-on in `expo/ibex`). |
| **Track 3 — Selective Rust-Only Build-Speed Harvest from `laser3` (`8d9a9a86`)** | Port `clang_identity()` single probe (`sunfish`) and `cert_extract.rs` Bellman-Ford early-out + single-goal fast path (0 lines of `lean/` touched, ~80 LOC total) and measure cold/warm `laser build --lean` improvement. | Tiny, surgical, zero-risk speedup to every `laser build --lean` and `sync-laser.sh` run; zero merge conflict with `laser3`. | Incremental developer ergonomics (not a consumer milestone on its own — best as Step 10.0 alongside Track 1/2). |

---

## 3. Open Directional Questions for the 3-Seat Blind Panel (`Astra 6.3`, `Fable`, `Neon`)

1. **Primary Phase 10 bet (`Track 2A` vs `Track 2B`):** Alongside Track 1 (`--symbol-prefix` + shared `std/utf8.lsr` linked into both `ibex-seam` and `ibex-bc`) and Track 3 (tiny Rust-only `clang_identity`/`cert_extract` harvest from `laser3`):
   - Should Step 10.2 pursue **Track 2A (Graduate `ibex-bc` Stage 1 `verify_module_header` to default-on in `expo/ibex`, guarded `not(miri)` + exact `VerifyError.kind` 1-to-1 parity, keeping Verus `verify_core.rs` authoritative for Stage 2b)**?
   - OR should Step 10.2 pursue **Track 2B (Close `9.2b` `UpvalDemands` + `inst.closure_uninit` in opt-in Laser A2 to reach `0` deferred gaps across 100% of `ibex-bc`'s suite)**?
   - OR **both** (or defer one)?
2. **Build-dependency & Miri trade-off on Track 2A (`ibex-bc` Stage 1 default-on):**
   - `ibex-bc` is listed in `[build-dependencies]` of `crates/ibex-vm/build.rs` (for `generate_isa_header()` from `spec.rs`). If `ibex-bc` enables `default = ["laser-bc-stage1"]`, `ibex-vm`'s build script would compile `ibc_manifest.c` + `ibc_header.c` for the host UNLESS `ibex-vm/Cargo.toml` sets `ibex-bc = { path = "../ibex-bc", default-features = false }` in `[build-dependencies]`! Is that clean and sufficient, or is putting a C compiler dependency into `ibex-bc`'s default features too invasive for a core bytecode crate?
3. **Multi-consumer packaging design (Track 1 `--symbol-prefix` + `std/utf8.lsr`):**
   - Is `--symbol-prefix <pfx>` (applied to all emitted C function symbols, `extern` imports, and ROM globals — keeping Rust wrapper names clean) the right long-term multi-consumer ABI model for Laser, OR should shared `std/` functions be emitted as `static inline` in a generated header / bundled `static` per TU instead?
   - Note: `ibsl_v1.lsr` is already default-on and performance-critical (`61–3,075 ns` across 4 slab classes). Does moving `validate_utf8_range` from `static` inside `ibsl_v1.c` to an out-of-line call in `std.utf8.c` risk regressing `ibex-seam`'s `from_shared_bytes_*` benchmarks (and if so, should `std/utf8.lsr` be bundled `static`/inlined or measured against a hard `<= 1.03×` non-regression bar)?
4. **`laser3` harvest boundaries:** Should Phase 10 harvest only the tiny Rust-only `clang_identity()` + `cert_extract.rs` speedups (`0` lines of `lean/`), leaving `Parser.lean`, `laser worker`, and ownership tracking on `laser3`?
