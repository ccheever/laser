# LLP 0026 — Post-Phase-10 Empirical Reassessment & Phase 11 Options (`witness.rs` / Parallel `--lean` Harvest, `ibex-web-data` HTTP/Multipart/URL Validators vs `ibex-vm` `snapshot_checksum`/SIMD vs `ibex-bc` `9.2b` `UpvalDemands`, & `snapback7` Policy Audit)

**Type:** Research
**Status:** Draft
**Systems:** Compiler, Verification, Codegen, Packaging, Consumers
**Author:** Antigravity (empirical post-Phase-10 codebase & consumer audit)
**Date:** 2026-12-12
**Related:** [LLP 0011](0011-laser-v2-ibex3-systems-partner.rfc.md), [LLP 0025](0025-post-phase-9-empirical-reassessment-and-phase-10-options.research.md), [LLP 0025.000](0025.000-phase-10-multi-consumer-packaging-and-ibex-bc-stage1.rfc.md)

---

## Summary

Phase 10 ([LLP 0025.000](0025.000-phase-10-multi-consumer-packaging-and-ibex-bc-stage1.rfc.md)) landed cleanly on `ccheever/laser` (`520061e2`) and `expo/ibex` (**PR #27** merged as `ccfd146`, **7/7 CI green** — **9 merged Laser PRs** on `expo/ibex`), keeping `lean/` **100% frozen** (`0` lines touched since Phase 6):

- **Two default-on production crates in `expo/ibex`** share one total SWAR+SIMD [`std/utf8.lsr`](../std/utf8.lsr) (`45/45` Lean, `0` checks emitted) inside the same staticlib (`libibex_standalone_aot_rt.a`) with zero ODR collisions via `--symbol-prefix`:
  - **`ibex-seam` (`ibex_seam_*`, default-on):** `101/101` Lean, `0` checks emitted, `0.63×–0.95×` Rust across all 4 slab classes.
  - **`ibex-bc` Stage 1 (`ibex_bc_*`, default-on):** `562/562` Lean across 5 modules (`std.utf8` + `ibc_manifest` + `ibc_header` + opt-in `ibc_decode` + `ibc_cfg`), `0` checks emitted, exact Stage 1 first-error `VerifyError.kind` parity across 10,000+ structure-aware mutations, Verus `verify_core::check_table_range` retained post-`Ok(hdr)`, `CARGO_CFG_MIRI` clean, `CARGO_CFG_FUZZING` per-object `__sanitizer_cov_*` + `__asan_*` verified, E2E `1.030×` Rust (template/CapManifest `0.79×–0.87×` Rust).
- **Opt-in targets all at 100.0% Lean (`0` checks emitted):** `A3` (`ibex-vm` `dispatch_arith_laser.h`, `11/11` Lean, `0.960×` geomean, running on `macos-arm64` CI), `B` (`edge_router`, `254/254`), `C` (`exact3` Wasm drawer, `74/74`).

---

## 1. Hard Empirical Findings Post-Phase-10 (`[observed]`, 2026-12-12)

### 1.1 Finding 1 — Why `snapback7/crates/wire` Is NOT a Clean Phase 11 Target (`[observed]`)
Direct inspection of `/home/ccheever/projects/snapback7` (`expo/snapback6`) revealed two hard architectural constraints that disqualify `snapback7/crates/wire` (`snapback6-wire`) for C-FFI Laser embedding right now:
1. **`#![forbid(unsafe_code)]` (`crates/wire/src/lib.rs:10`, `crates/wire/src/rules.rs:5`)**: `snapback6-wire` and every sibling protocol crate (`exact-plugin`, `standalone`, `ibex-runtime`, `verify`) strictly forbid `unsafe_code`, whereas Laser's Rust FFI requires `unsafe extern "C"`.
2. **`#![no_std]` + `wasm32-unknown-unknown` CI gate (`.github/workflows/ci.yml:59–61`)**: CI enforces `cargo check -p snapback6-wire --no-default-features` (`#![no_std]`) AND `cargo check --target wasm32-unknown-unknown -p snapback6-exact-plugin` (which depends on `snapback6-wire`!). Linking a `cc`-compiled C11 staticlib into a `#![no_std]` + `wasm32-unknown-unknown` crate would either require pure-Rust fallback on `wasm32` + lifting `#![forbid(unsafe_code)]` or a separate native-only wrapper crate.
- **Conclusion:** Do **not** force Laser C FFI into `snapback6-wire` until/unless Snapback explicitly wants a native C-ABI kernel outside its `#![forbid(unsafe_code)]` core (or Laser emits pure-Rust/Wasm).

### 1.2 Finding 2 — What Actually Lives in `expo/ibex` Candidate Crates (`[observed]`)
We inspected every remaining zero-Verus-overlap crate and kernel in `/home/ccheever/projects/ibex3-laser-optin`:

1. **`crates/ibex-web-data` (`3,204` LOC, `0` Rust deps, `0` `unsafe`, `29` unit tests, NO Miri CI, NO Verus overlap):**
   - **What it actually is:** Pure WHATWG Fetch / File / FormData / WebSocket **data validators and byte codecs** (NOT raw RFC 6455 binary WS framing or raw TCP HTTP/1.1 wire parsing — `ws.rs` validates URLs/close codes/reasons/subprotocols, not masked frames):
     - `headers.rs` (`591` LOC): RFC 9110 `is_tchar` / `is_http_token`, `is_byte_string`, `normalize_header_value` (UTF-8 `<= 0xFF` ByteString check + trim HTAB/LF/CR/SP + reject NUL/CR/LF), `is_forbidden_request_header` (20-name ASCII case-insensitive table + `proxy-`/`sec-` + `x-http-method*` CSV check), `is_no_cors_safelisted_request_header` (`<= 128` ByteString + unsafe-byte mask + MIME essence match).
     - `form_data.rs` (`802` LOC): **RFC 7578 `decode_multipart` byte-scanning engine** (`find_next_boundary`, `find_header_body_split`, `is_valid_boundary_suffix`, `unescape_multipart_param`), plus **`decode_urlencoded`** (`+` / `%XX` percent-decoding).
     - `blob.rs` (`386` LOC): `normalize_mime_type` (`0x20..=0x7E` check + ASCII lowercase), `normalize_line_endings` (`\r\n`/`\r` -> `\n`), UTF-8 BOM strip.
     - `ws.rs` (`415` LOC) & `http.rs` (`532` LOC): `parse_ws_url`, `validate_ws_close_code`, `validate_ws_protocols`, `HttpMethod::parse`, `validate_status_text`.
   - **Critical reality check on `ibex-web-data`:**
     - `ibex-web-data` is currently **zero-dependency** (`[dependencies]` is empty, no `build.rs`, no `cc`). Adding `default = ["laser-web-data"]` adds `cc = "1"` as a build-dep to `ibex-web-data` (and `ibex-web-core` / `ibex-standalone` already pull `cc` via `ibex-vm`/`ibex-bc`/`ibex-seam` anyway!).
     - However, many `ibex-web-data` APIs allocate `String` / `Vec` (`Headers`, `FormData`, `parse_ws_url` returning `String`). The **real zero-alloc untrusted-byte kernels** inside `ibex-web-data` are:
       1. Header/token/MIME/ByteString validation & trimming spans (`validate_header_name`, `validate_header_value_span` returning `(trim_start, trim_end)`, `is_forbidden_request_header`, `is_no_cors_safelisted_request_header`, `validate_status_text`, `is_valid_mime_ascii`),
       2. **RFC 7578 `multipart/form-data` zero-alloc structural boundary & header/body scanner** (`find_next_boundary`, `find_header_body_split`, `scan_multipart_part`),
       3. **`application/x-www-form-urlencoded` / `normalize_line_endings` / `unescape_multipart_param` byte codecs** (writing into caller-provided `MutSlice[u8]`, zero C heap allocation!).
     - **Counter-argument / risk:** `ibex-web-data` is already pure safe Rust with `0` `unsafe` and small inputs (headers are 10–100 bytes where an FFI call boundary adds ~20–30 ns, just like `small_1fn` in Phase 10!). Unless Laser wins on bulk scanning (`decode_multipart` on multi-KiB bodies, `decode_urlencoded`, `normalize_line_endings`) or proves genuine multi-consumer reuse (`std/utf8.lsr` + new `std/http_tokens.lsr`), turning short 12-byte header checks into C FFI could be slower than inlined Rust!

2. **`crates/ibex-bc` Stage 2b — Complete `Step 9.2b` (`UpvalDemands` SCC Fixpoint + `inst.closure_uninit`, `0` Deferred Gaps):**
   - Inspecting `crates/ibex-bc/tests/laser_bc_step82_parity.rs` and `crates/ibex-compile/tests/laser_a2_real_corpus.rs`:
     - Out of `58` hand-crafted Stage 2b adversarial cases + `17` real compiled JS functions, **literally only 2 deferred gaps remain** (`DeferredGap::ClosureUninit92b` = 1 fixture; `DeferredGap::InterprocUpvalDemands` = 2 fixtures + 3 real compiled JS closures!).
     - `ibc_cfg.lsr` is `962` LOC (`ibc_decode.lsr` `727`, `ibc_header.lsr` `653`, `ibc_manifest.lsr` `595`), so adding a dedicated `ibc_upvals.lsr` (strict acyclic DAG: `std.utf8 -> ibc_manifest -> ibc_header -> ibc_decode -> ibc_cfg -> ibc_upvals`, or integrating side-table `Arena[Mask256]` into `ibc_cfg.lsr` + `ibc_upvals.lsr`) stays cleanly under the 1,500-LOC cap!
     - **Memory-safe architecture:** Keep `RegSlot` at **`8 bytes`** (`tag: u8, nuv: u8, pad0: u8, pad1: u8, aux: u32`) and store `Mask256` (`[u64; 4]` = 32B) ONLY for `Closure` (`cell_init`) and `MaybeUpvals` slots inside a side `Arena[Mask256]` (most registers never allocate a mask!). Add `UninitClosure` absorbing tag on join + bounded monotone worklist over reachable closure targets (`enforce_complete = false` during SCC convergence, `true` on root `func_id`, matching `verify_types.rs:83–210` + `verify_core.rs:join_reg_type_core`).
     - **Strategic payoff:** Brings `ibex-bc` A2 (`laser-bc-verify`) to **`0` deferred gaps** across 100% of `ibex-bc`'s full test suite (`verify_tests.rs`, `pass12_verify.rs`, `laser_bc_step82_parity.rs`, `laser_bc_step92a_parity.rs`, and `17/17` real compiled JS functions in `laser_a2_real_corpus.rs` — currently `0.550×` Rust!) while keeping Verus `verify_core.rs` 100% authoritative for Stage 2b.

3. **`crates/ibex-vm/src/snapshot.rs` (`snapshot_checksum`) + `crates/ibex-vm/src/simd.rs` (`78` `unsafe` blocks, `1,460` LOC!) — Replacing Real Handwritten `unsafe` Rust SIMD in `ibex-vm`:**
   - **MAJOR EMPIRICAL DISCOVERY (`[observed]`):** Unlike `ibex-web-data` (`0` `unsafe`!) and `ibex-bc` (`0` `unsafe`!), **`crates/ibex-vm/src/simd.rs` is `1,460` LOC (40 lines from `caps.mjs`'s 1,500-LOC cap!) containing `78` `unsafe` blocks** of hand-written SSE2/AVX2/NEON intrinsics (`is_ascii_simd`, `find_json_special`, `find_byte_simd`, `find_byte2_simd`, `find_u16_simd`, `equal_u8_u16_le_simd`), AND `ibex-vm` ALREADY compiles C via `build.rs` (zero new `cc` dep!) AND `ibex-vm/src/snapshot.rs:44` has `snapshot_checksum` (pure 4-way word-parallel 64-bit hash called on every `IBS0` snapshot save/restore/template digest!).
   - **HOWEVER — critical constraint check:**
     - `ibex-vm/src/simd.rs` has **AVX2 runtime dispatch** (`is_x86_feature_detected!("avx2")`) on x86_64 and **8 distinct SIMD operations** (`_mm_min_epu8`, `_mm_cmpeq_epi8`, `_mm_cmpeq_epi16`, `_mm_movemask_epi8`, `vceqq_u8`, etc.), plus `#[inline]` SWAR fast paths for short `< 32B` strings and u16-lane searches. While pure lane-wise `v128` ops (`v128_splat_u8`, `v128_cmpeq_u8`, `v128_le_u8`) would NOT actually require touching `Checker.lean` (only `V128LoadU` emits a Lean bounds site; value-only SIMD ops are opaque to bounds checking in `witness_stmt.rs:1271`), a 128-bit `v128` subset would still only cover ~half of `simd.rs` while risking up to ~2× throughput regression vs x86_64 AVX2 on long JSON/RegExp scans and FFI overhead on short strings!
     - Even `snapshot_checksum` (75 LOC pure safe Rust using `as_chunks::<32>`) is tiny and has zero `unsafe`.
   - **Conclusion on `ibex-vm/src/simd.rs`:** High long-term value (78 `unsafe` blocks!), best approached in Phase 12 via a bounded Rust-only AVX2-vs-`v128` benchmark spike before migrating `simd.rs`.

4. **Duplicated Pure-Rust SHA-256 + `IBXC` / `IBEXBIN1` / `IBW1` Binary Envelopes Across `expo/ibex`:**
   - `expo/ibex` currently has **3 separate handwritten SHA-256 implementations** (`crates/ibex-aot/src/leaf_cache.rs`, `crates/ibex-ts/src/trap.rs`, plus `sha2` crate in `ibex-agent`/`ibex-web-core`/`ibex-standalone`), while Laser ALREADY has a `100%`-Lean [`std/sha256.lsr`](../std/sha256.lsr) (and `laser3@9855a98c` + `3ae0fd89` added a batched `sha256_compress` fast path).
   - `crates/ibex-aot/src/leaf_cache.rs` validates untrusted `IBXC0001` binary envelopes + computes `sha256_bytes` (`exe_fingerprint` hashes the entire `ibex3` binary on startup!), and `crates/ibex-standalone/src/trailer.rs` parses `IBEXBIN1` 32-byte footers — both are small (`~150` LOC), though `leaf_cache.rs` is build/AOT-time, not core runtime.

### 1.3 Finding 3 — Clean Rust-Only Compiler & Witness Harvest from `laser3` (`3ae0fd89` + `a7391762`, `0` Lines of `lean/`) (`[observed]`)
Two surgical, strictly Rust-only compiler improvements landed on `laser3` (`0` lines touched in `lean/`, zero conflict with `laser3`'s `worker` daemon or ownership fork):
1. **Redundant octagon-candidate pruning (`laser3@3ae0fd89`, `crates/laser-verify/src/witness.rs:930–966`):**
   - `FnWitnessBuilder::extract_cut_invs` currently emits EVERY pairwise `diff_upper(i, j)` and `sum_upper(i, j)` (`<= 1024`) from the closed octagon, even when `x - y <= d` is already implied by individual bounds `x <= hi_x` and `y >= lo_y` (`hi_x - lo_y <= d`), or `x + y <= s` is implied by `hi_x + hi_y <= s`!
   - Filtering out redundant pairwise candidates (`~30` LOC + unit test `cut_candidates_keep_relations_that_tighten_individual_bounds`) strictly shrinks `.lsrw` witness size and speeds up BOTH Rust proof search (`cert_extract.rs`) AND `laser-lean-check` replay with **zero changes to `lean/`**!
   - *Important verification invariant:* Because cutpoint candidate lists change, `.lsrw` bytes shrink (no longer byte-identical to Phase 10), so the exit gate MUST verify **identical `CheckMask` (`approved_sites == total_sites`, `0` regressions) AND identical emitted `.c`/`.h`/`.rs` (byte-identical C11 codegen!)** across all 5 targets (`A1`, `A2`, `A3`, `B`, `C`, `std`), plus before/after `.lsrw` byte-size and `laser build --lean` timing measurements on Target A2!
2. **Parallel multi-module `--lean` builds (`laser3@a7391762`, `crates/laser-sunfish/src/program.rs` + `build_cmd.rs`):**
   - Today `crates/laser-cli/src/build_cmd.rs:476` runs `build_module_object_lean_with_prefix` **serially in a `for m in &mut prog.modules` loop** — even though `.lsri` hashes are pure functions of elaborated `IrModule`s and all 5 modules of Target A2 (`std.utf8`, `ibc_manifest`, `ibc_header`, `ibc_decode`, `ibc_cfg`) can run Lean check + Clang compile **in parallel** once `.lsri` interfaces are hashed upfront!
   - Adding `SunfishCache::build_program_lean_with_prefix` (using `std::thread::scope` with bounded worker pool `min(available_parallelism, 8)`, deterministic program-order outputs/errors, single post-join `enforce_lru_budget` sweep, and full `symbol_prefix` plumbing) cuts multi-module `laser build --lean` cold & warm latency directly (~2–3× wall-clock speedup on Target A2's 5-module build!) with **0 lines touched in `lean/`**!

---

## 2. Strategic Options for Phase 11 (`[inferred]`)

All options include **Step 11.0** (the surgical Rust-only `witness.rs` candidate pruning + parallel `build_program_lean_with_prefix` harvest, `0` lines in `lean/`, ~250 LOC total). The real directional fork is **what Step 11.1 (the primary Phase 11 bet)** should be:

| Option | Core Bet | Pros | Cons / Risks |
|---|---|---|---|
| **Option 1 — Complete `ibex-bc` A2 `Step 9.2b` (`UpvalDemands` SCC Fixpoint + `inst.closure_uninit` -> `0` Deferred Gaps)** | Close the **final 2 deferred Stage 2b rules** in `targets/target_a2_ibc` using a side-table `Arena[Mask256]` (keeping `RegSlot` at 8B) + bounded monotone SCC fixpoint (`ibc_upvals.lsr`), achieving `100%` Lean (`0` checks emitted) and **`0` deferred exceptions** across 100% of `ibex-bc`'s test suite (`verify_tests.rs`, `pass12_verify.rs`, `laser_bc_step82_parity.rs`, `laser_bc_step92a_parity.rs`, and all `17/17` real compiled JS modules in `laser_a2_real_corpus.rs`!). Keep Verus `verify_core.rs` authoritative for Stage 2b (opt-in `laser-bc-verify` + optional differential shadow check in tests). | Finishes the hardest, highest-signal systems benchmark Laser has ever attempted (full inter-procedural bytecode type/escape/capture verifier at `100%` Lean and `~0.55×` Rust with `0` asterisks!); eliminates the lingering `9.2b` debt carried from Phase 8 → 9 → 10; zero `lean/` churn; directly validates whether Laser's Tier-2 `Arena` + `certify: no_trap` scales to SCC fixpoints. | Does **not** graduate a 3rd default-on crate in `expo/ibex` (Stage 2b remains opt-in because Verus `verify_core.rs` is formally verified for functional soundness on Stage 2b). |
| **Option 2 — 3rd Default-On `expo/ibex` Consumer: `crates/ibex-web-data` (HTTP/Multipart/URL-Encoded Byte Scanners & Validators)** | Build a new Target A4 (`ibex_web_data_` prefix, sharing `std/utf8.lsr` as a **3rd** consumer!) covering `ibex-web-data`'s untrusted-byte scanners/codecs (`decode_multipart` boundary/header scanner, `decode_urlencoded`, `normalize_line_endings`, RFC 9110 header/token/MIME validators) at `100%` Lean (`0` checks emitted), and conditionally graduate `default = ["laser-web-data"]` in `expo/ibex`. | Adds a **3rd default-on Laser crate** in `expo/ibex` with zero Verus overlap and proves 3-way `std/utf8.lsr` sharing (`ibex_seam_` + `ibex_bc_` + `ibex_web_data_`). | `ibex-web-data` is currently `0`-dep, `0`-`unsafe` pure Rust; short header validators (~12–50B) suffer ~25–30 ns FFI tax vs inlined Rust, so only bulk multipart/urlencoded/line-ending codecs genuinely benefit — risks feeling like "forcing Laser where safe Rust is already fast and simple." |
| **Option 3 — Portable `v128` Byte-Search Primitives to Replace Handwritten `unsafe` SIMD in `ibex-vm/src/simd.rs` (`78` `unsafe` Blocks, `1,460` LOC)** | Add 3–4 minimal portable `v128` byte-search primitives (`v128_splat_u8`, `v128_cmpeq_u8`, `v128_le_u8`, `v128_movemask_u8`) to `LaserIR`/`laser-emit-c` (pure value ops require `0` lines in `Checker.lean`!), build portable `std/bytes_simd.lsr`, and replace `ibex-vm/src/simd.rs`'s `78` `unsafe` SSE2/NEON blocks (`find_json_special`, `find_byte_simd`, `find_byte2_simd`, `is_ascii_simd`). | Attacks the **highest real `unsafe`-elimination ROI** in `expo/ibex` (`78` `unsafe` blocks in a `1,460`-LOC file right at the `1,500`-LOC cap!), directly speeds up `JSON.parse`, `RegExp`, and `ibex-web-data` multipart scanning! | 256-bit AVX2 on x86_64 is still wider than portable 128-bit `v128`, `simd.rs` also needs u16-lane ops + `#[inline]` short-string SWAR, and FFI tax hurts `< 32B` strings — needs a dedicated benchmark spike first (Phase 12). |
| **Option 4 — Shared `std/sha256.lsr` Consolidation (`ibex-aot` `leaf_cache.rs` + `ibex-ts` `trap.rs`) + `IBXC` / `IBEXBIN1` Envelopes** | Replace duplicated handwritten SHA-256 (`leaf_cache.rs` + `trap.rs`, ~250 LOC) with Laser's `100%`-Lean `std/sha256.lsr` (optionally with `laser3`'s batched compression) + validate `IBXC0001`/`IBEXBIN1` envelopes. | Eliminates duplicated crypto code in `expo/ibex`, exercises `std/sha256.lsr` in production. | Low strategic leverage compared to Option 1 or Option 3 (build-time cache/CLI path, not runtime hot path; pure-scalar C SHA-256 vs Rust `sha2` crate with SHA-NI/ARMv8 crypto extensions is slower on large binaries unless hardware intrinsics are added). |

---

## 3. Open Directional Questions for the 3-Seat Blind Panel (`Astra 6.3`, `Fable`, `Neon`)

1. **Primary Phase 11 Bet (Option 1 vs Option 2 vs Option 3 vs Option 4):**
   - Given that Phase 10 just proved multi-consumer `--symbol-prefix` packaging + shared `std/utf8.lsr` + 2 default-on crates (`ibex-seam` + `ibex-bc` Stage 1), what is the **highest-leverage, most honest Phase 11 milestone**?
   - Specifically:
     - Should Phase 11 take **Option 1 (Close `ibex-bc` `9.2b` `UpvalDemands` + `inst.closure_uninit` -> `0` deferred gaps across 100% of `ibex-bc`, keeping `lean/` frozen)**?
     - OR **Option 2 (`ibex-web-data` multipart/urlencoded/header codecs as a 3rd default-on crate, keeping `lean/` frozen)**?
     - OR **Option 3 (Bounded `v128` SIMD extension to attack `ibex-vm/src/simd.rs`'s `78` `unsafe` blocks)** — and is breaking the `lean/` freeze justified now or premature?
     - OR a different target/direction we missed?
2. **Step 11.0 Build & Witness Speed Harvest (`witness.rs` candidate pruning + parallel `build_program_lean_with_prefix`):**
   - Are there any soundness, determinism, or Sunfish CAS hazards in porting `laser3`'s `extract_cut_invs` redundant-relation pruning (`3ae0fd89`) and `build_program_lean` parallel module executor (`a7391762`) onto `main`?
3. **Long-Term Consumer Compass (`ibex3` vs `snapback7` vs `exact3`):**
   - Given `snapback6-wire`'s `#![forbid(unsafe_code)]` + `#![no_std]` + `wasm32` constraints, and `ibex-web-data`'s `0`-`unsafe` pure-Rust profile, where does Laser actually earn its keep vs safe Rust (eliminating real `unsafe` C/SIMD, replacing complex parsers/verifiers, or generating portable C11/Wasm)?
