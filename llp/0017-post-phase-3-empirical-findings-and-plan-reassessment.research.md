<a id="llp-0017-post-phase-3-empirical-findings-and-plan-reassessment"></a>

# LLP 0017: Post-Phase-3 Empirical Findings, Compiler Cracks, & Roadmap Reassessment

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after 5-seat blind panel Pass 1 (`Astra`, `Fable`, `Opus`, `Grok`, `Neon`): corrected Crack 5's detector-bias interpretation (Edge 3's `n=2` bugs were caught cheaply by 3-arm parity while Edge 2's unsound deletions hide by construction), corrected Crack 2's LOC framing (Hybrid relies on Rust crates while Laser authored SHA-256/HTTP/JSON inline), noted that a parity divergence must always be fixed in the compiler rather than routed around in user code, and explicitly noted that Goal #1 stays unmeasured until a symmetric multi-trial benchmark runs.
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0015, LLP 0016, LLP 0017.000, [NOT-DOING](../rules/NOT-DOING.md). Reviews: Pass 1 ([input](reviews/0017-phase-35-reassessment-and-rfc.pass1.panel-input.md), [Astra](reviews/0017-phase-35-reassessment-and-rfc.pass1.astra.md), [Fable](reviews/0017-phase-35-reassessment-and-rfc.pass1.fable.md), [Opus](reviews/0017-phase-35-reassessment-and-rfc.pass1.opus.md), [Grok](reviews/0017-phase-35-reassessment-and-rfc.pass1.grok.md), [Neon](reviews/0017-phase-35-reassessment-and-rfc.pass1.neon.md)).

## Summary

[observed] Phases 0–3 delivered a working zero-external-crate `laserc` compiler (`crates/laser-*`), all four Phase 2 Target A subsystems against live `ibex3` (`A0`, `A1`, `A2`, `A3`, plus opt-in `ibex3` branch `feat/laser-phase2-optin` passing `108/108` tests), and all five Phase 3 Target B (`a2-edge-router`) gates (`3.0a`–`3.3`, commit `74977313`).

[observed] Building and benchmarking a complete multi-worker networked application (`a2-edge-router`) on top of `laserc` + `ibex-embed-c` exposed **two sharp classes of empirical evidence**:
1. **Assumptions that held up better than expected** — justifying keeping `Copy-and-Patch` dev JIT, compiler `machine`/`yield` lowering, `Own[ByteBuf]`, and `ibex3` internal determinism patches off the roadmap.
2. **Five concrete cracks in the current compiler, view ergonomics, multi-module tooling, file budgets, and verification coverage** that govern our immediate hotfix + Phase 3.5 + Phase 4 plan ([LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md)).

---

## 1. Hypotheses Confirmed — What to Keep Deferred

| Hypothesis / Deferred Item | Empirical Evidence Observed Across Phases 2–3 | Roadmap Consequence |
|---|---|---|
| **Cached Clang + `lld` + Sunfish vs. Custom Dev JIT** | Target B clean `-O3` release build+link = **`910.1 ms`** (`52.8×` faster than Cargo's `48.1 s`); 1-module incremental dev rebuild (Sunfish `3/4` CAS hit + `clang -O0` + `lld` `cdylib`) = **`90.8–110.9 ms`** (`< 200 ms` bar); Sunfish cache = **`662 KiB`**; stripped binary = **`3,364 KiB`** (`<` Hybrid's `3,565 KiB`). | **Keep Copy-and-Patch and custom CPU backends off the roadmap** until a much larger program actually misses `< 200 ms` incremental. |
| **Explicit Typed State Machines vs. Compiler `machine`/`yield`** | Target B's uniform-ownership `ConnState` record (`PHASE_READ_HEAD`, `PHASE_READ_BODY`, `PHASE_WRITE_RESP`, `PHASE_CLOSING`) gave static Law 3, zero-alloc cancellation, and `11/11` `assert_sometimes!` DST coverage with zero new CFG lowering code. | **Keep `machine`/`yield` deferred** until ≥ 3 independent real apps show clear pain from explicit state enums. |
| **Roc-Style Platform Driver + Zero-Compiler Embed Spikes (`Gate 3.0a`)** | Running a pure C `main` spike before touching `laserc` caught a real GC relocation bug (`collect_major()` moved an unpinned closure `Value` → fixed via `Vm::pin_host_root`), proved `50/50` ASLR determinism and `8`-VM-per-thread isolation with **zero `ibex3` patches**, proved `evalPolicy` takes **`175.2 ns`** (`0.5%` of request time), and kept 100% of Beam code pure and 3-arm Pilot-tested. | **Keep the Roc-style platform driver pattern** (platform drives OS/sim I/O and calls pure Pilot-tested Beam) and adopt "C-driver spike first" as a standing pattern. |
| **Inline `FixedArray[T, N]` vs. Growable `Own[ByteBuf]`** | `FixedArray[T, N]` with exact compile-time Octagon length seeding handled SHA-256 (`[u32, 64]`, `[u8, 64]`, `[u8, 32]`), JSON decimal/response scratch (`[u8, 256]`, `[u8, 12]`), and all `smoke.mjs` / `run-track2.mjs` payloads (`<= 64 B`) with `0 LASER_TRAP_*` sites and zero heap allocation. | **Keep `Own[ByteBuf]` deferred** until a real workload genuinely needs unbounded growable buffers in Beam. |

---

## 2. Five Concrete Cracks Uncovered by Phase 3

### Crack 1 (P0 Live Miscompilation) — Silent `inout` / `out` Pass-by-Value Miscompilation in `laser-emit-c`
- **Observed:** While implementing `sha256_compress(inout h: FixedArray[u32, 8], ...)` in [hmac_sha256.lsr](../targets/target_b_edge_router/laser/hmac_sha256.lsr), `laser test`'s 3-arm parity runner caught a real miscompilation: **Pilot** (`crates/laser-pilot/src/lib.rs:451–456`) propagates mutations to `inout`/`out` arguments back into caller locals, whereas **C11 codegen** (`crates/laser-emit-c/src/ffi.rs:89–108`, `crates/laser-emit-c/src/emit.rs:365,969,1080`) only checks `is_large_in_record(ty, ParamMode::In, module)` and passes non-slice `inout`/`out` parameters (`Scalar`, `Record`, `Sum`, `FixedArray`, `Arena`, `Pool`) **by value (`T l_0`)**, silently discarding every mutation!
- **Observed blast-radius audit across all shipped Beam files (`examples/`, `targets/target_a0_link`, `target_a1_seam`, `target_a2_ibc`, `target_a3_dispatch`, `target_b_edge_router` — Fable Pass 2 #1):** `grep` across every shipped `.lsr` file confirms **zero** other shipped functions currently pass a non-slice `inout` or `out` parameter (all existing `out`/`inout` sites are `Slice`/`MutSlice`: `out_ids`, `out_changed`, `dst`, `body_scratch`, `tx_buf`). **Zero shipped targets silently miscompiled**; `sha256_compress` was the first non-slice `inout` function authored.
- **Observed `laws.rs` & `verify_t1.rs` checks verified (Fable Pass 2 #2, Neon Pass 2 #3):**
  - `laws.rs:1006–1025` already builds `call_locks` per call and checks pairwise `check_lock_conflict` across `expr_root_path(expr)` (`root`, `field`) — so `f(in rec.field, inout rec)` and `f(inout rec, inout rec)` are **already rejected** at Tier 0!
  - `verify_t1.rs:554–571` already havocs `local_var` and `len_var` on `Out`/`InOut`/`Move` calls — **with one subtle bug spotted on inspection:** if a `FixedArray[T, N]` local is passed `inout`, line 568 reseeds `len_var` to `0..=i32::MAX` instead of its constant compile-time length `N`! (Fixed in Step 0b!)
- **Process lesson caught by panel (Opus #1, Fable #1):** Working around `sha256_compress` in user Beam code routed around the very 3-arm guardrail that caught the bug. A Pilot-vs-C parity divergence is **always** a P0 compiler defect — fix immediately as a standalone hotfix before any feature work!

### Crack 2 (View Ergonomics & Hot-Path Round-Trip) — Missing `Slice.sub` and `FixedArray.as_slice` / `.as_mut_slice`
- **Observed:** Because Beam lacks `slice.sub(off, len)` and `fixed_arr.as_slice()`/`.as_mut_slice()`:
  1. [conn_machine.lsr](../targets/target_b_edge_router/laser/conn_machine.lsr#L316-L331) had to bounce out to C ([platform.h](../targets/target_b_edge_router/platform/platform.h#L139-L152)) solely so C could slice `body` and `sig_hex` out of `rx_buf` and call back into Beam's `step_webhook_auth_and_json`.
  2. [webhook_json.lsr](../targets/target_b_edge_router/laser/webhook_json.lsr#L371-L468) duplicated `append_bytes` and `append_i32_dec` inline over `jbuf: FixedArray[u8, 256]` because `jbuf` could not project a lexical `MutSlice[u8]` view.
- **Honest LOC framing (Fable Pass 1):** Target B's `2,021` Beam LOC vs. Hybrid's `1,117` LOC (`360` `.ibx.ts` + `757` Rust) is largely because Hybrid pulls SHA-256, JSON, and formatting from `.ibx.ts` stdlib/crates while Laser had zero `std/` modules yet. The real Crack 2 metrics are **zero C bounce-back round-trips** and **zero duplicated formatting loops**.

### Crack 3 (CLI & Shared Library Ergonomics) — Single-File `laser check`/`test` and Zero `std/` Modules
- **Observed:** `laser check <file.lsr>` and `laser test <file.lsr>` currently only inspect single standalone files (failing on multi-module `use` imports like `conn_machine.lsr`), and no `std/` search path exists for universal verified primitives like SHA-256/HMAC and byte formatting.
- **Note on `extern fn` / `main()` (5/5 panel convergence):** Pulling `router_worker_drive_rx` into Beam behind Pilot-unsupported `extern fn`s would *remove* Target B's orchestration from 3-arm Pilot parity and violate the Roc-style platform driver pattern validated in Phase 3. Fixing Crack 2 (`Slice.sub`) eliminates the C bounce-back *without* breaking 3-arm parity; `extern fn` should wait until it has a transitive `ffi` facet and Pilot-bindable Beam stubs!

### Crack 4 (Maintainability & Cap Pressure) — Three Core Compiler Files Within ~90 Lines of the 1,500-Line Hard Cap
- **Observed (`wc -l` as of `74977313`):**
  - `crates/laser-ir/src/laws.rs`: **`1,411 / 1,500` LOC** (`89` lines left)
  - `crates/laser-emit-c/src/emit.rs`: **`1,410 / 1,500` LOC** (`90` lines left)
  - `crates/laser-ir/src/elaborate.rs`: **`1,382 / 1,500` LOC** (`118` lines left)
- **Impact:** Splitting these cleanly below `1,000` LOC each is the true mechanical prerequisite for Phase 4.

### Crack 5 (Detector-Honest TCB Coverage & Unmeasured Goal #1)
- **Observed bug distribution (corrected for detector bias per 5/5 panel):**
  - Both real miscompilations in Phases 1–3 (`u64` wrap truncation in A1, `inout` pass-by-value in Phase 3) were **missing rows in type-directed lowering tables** in `laser-emit-c`, and both were caught **immediately** by differential execution against Pilot once a real workload exercised them.
  - Meanwhile, "0 observed unsound check deletions in `laser-verify`" is **weak evidence** because an unsound Edge-2 check deletion hides by construction on inputs tests rarely reach (and LLP 0015 already caught a verification-pipeline soundness hole on warm cache hits!).
  - **Therefore:** Edge 3's right immediate response is a **systematic `TypedIR` op × type-width × `ParamMode` 3-arm conformance matrix + structured random well-typed program differential generator + header/ABI checker** (cheap, covers 100% of the compiler, catches the exact observed bug class!), while **Edge 2's independent Lean-checked Farkas/Octagon witness checker remains Priority 1 for formal Phase 4 TCB closure**!
- **Observed gap against [LLP 0000.000](0000.000-fire-goals.principles.md) Goal #1:** We still have zero blind agent-authoring data. A small exploratory multi-run **Laser friction study** is the right Phase 3.5 instrument to find recurring diagnostic/ergonomic rough edges; formal Laser-vs-Rust Goal #1 claims remain **explicitly unmeasured** until a symmetric, multi-family, multi-trial benchmark runs with frozen toolchains.

---

## 3. Confidence Assessment

- **[observed]** All measurements, LOC counts, and bug root causes above are verified directly from the repository at commit `74977313`.
- **[inferred]** Following 5/5 panel convergence, our immediate execution sequence is tightened and unbundled in [LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md): **(1) standalone P0 `inout`/`out` hotfix + lowering-matrix tests** → **(2) compiler file splits** (unblocking Phase 4 immediately!) → **(3) `Slice.sub`/`FixedArray.as_slice` + multi-module `check`/`test` + tiny `std/{sha256,fmt_bytes}` + Target B C-bounce removal** → **(4) multi-trial blind Laser friction pilot**, with **Phase 4 Edge 2 witness checker** unblocked right after step (2).
