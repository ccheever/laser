You are one reviewer on a 5-seat panel reviewing a paired post-Phase-3 research LLP (LLP 0017) and Phase 3.5 RFC (LLP 0017.000). Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

IMPORTANT: you have no tools in this session (or must not invoke tools/emit XML tool tags). Review strictly from the frozen documents below.

---
<a id="llp-0017-post-phase-3-empirical-findings-and-plan-reassessment"></a>

# LLP 0017: Post-Phase-3 Empirical Findings, Compiler Cracks, & Roadmap Reassessment

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0015, LLP 0016, LLP 0017.000, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] Phases 0–3 delivered a working zero-external-crate `laserc` compiler (`crates/laser-*`), all four Phase 2 Target A subsystems against live `ibex3` (`A0`, `A1`, `A2`, `A3`, plus opt-in `ibex3` branch `feat/laser-phase2-optin` passing `108/108` tests), and all five Phase 3 Target B (`a2-edge-router`) gates (`3.0a`, `3.0b`, `3.1`, `3.2`, `3.3`, commit `74977313`).

[observed] Building and benchmarking a complete multi-worker networked application (`a2-edge-router`) on top of `laserc` + `ibex-embed-c` exposed **two sharp classes of empirical evidence**:
1. **Assumptions that held up far better than expected** — eliminating several speculative items previously kept on the roadmap (`Copy-and-Patch` dev JIT, compiler `machine`/`yield` coroutine lowering, `Own[ByteBuf]`, and `ibex3` internal determinism patches).
2. **Five concrete cracks in the current compiler, FFI/linking boundary, code density, and verification strategy** that would compromise both Phase 4 (honest TCB closure) and real product adoption (`exact3`, `snapback6`, `Exposé`) if left unfixed.

This research document records those empirical findings with exact file/measurement provenance so the companion RFC ([LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md)) can adjust our roadmap directly from evidence.

---

## 1. Hypotheses Confirmed — What to Keep Deferred

| Hypothesis / Deferred Item | Empirical Evidence Observed Across Phases 2–3 | Roadmap Consequence |
|---|---|---|
| **Cached Clang + `lld` + Sunfish vs. Custom Dev JIT** | Target B clean `-O3` release build+link = **`910.1 ms`** (`52.8×` faster than Cargo's `48.1 s`); 1-module incremental dev rebuild (Sunfish `3/4` CAS hit + `clang -O0` + `lld` `cdylib`) = **`90.8–110.9 ms`** (`< 200 ms` bar); Sunfish cache = **`662 KiB`**; stripped binary = **`3,364 KiB`** (`<` Hybrid's `3,565 KiB`). | **Keep Copy-and-Patch and custom CPU backends off the roadmap** indefinitely until a much larger program actually misses `< 200 ms` incremental. |
| **Explicit Typed State Machines vs. Compiler `machine`/`yield`** | Target B's uniform-ownership `ConnState` record (`PHASE_READ_HEAD`, `PHASE_READ_BODY`, `PHASE_WRITE_RESP`, `PHASE_CLOSING`) gave static Law 3 (no views in records), zero-alloc cancellation, and `11/11` `assert_sometimes!` DST coverage with zero new CFG lowering code. | **Keep `machine`/`yield` deferred** until ≥ 3 independent real apps show clear pain from explicit state enums. |
| **Zero-Compiler Embed Spikes (`Gate 3.0a`)** | Running a pure C `main` spike before touching `laserc` caught a real GC relocation bug (`collect_major()` moved an unpinned cached closure `Value` → fixed via `Vm::pin_host_root`), proved `50/50` ASLR determinism and `8`-VM-per-thread isolation with **zero `ibex3` patches**, and proved `evalPolicy` takes **`175.2 ns`** (`0.5%` of `35.55 µs` request time, so interp == AOT). | **Adopt "C-driver spike first" as a standing engineering pattern** for every future cross-runtime integration. |
| **Inline `FixedArray[T, N]` vs. Growable `Own[ByteBuf]`** | Adding `FixedArray[T, N]` with exact compile-time Octagon length seeding handled SHA-256 (`[u32, 64]`, `[u8, 64]`, `[u8, 32]`), JSON decimal/response scratch (`[u8, 256]`, `[u8, 12]`), and all `smoke.mjs` / `run-track2.mjs` payloads (`<= 64 B`) with `0 LASER_TRAP_*` sites and zero heap allocation. | **Keep `Own[ByteBuf]` deferred** until a real workload genuinely needs unbounded growable buffers in Beam. |

---

## 2. Five Concrete Cracks Uncovered by Phase 3

### Crack 1 (P0 Soundness Bug) — Silent `inout` Pass-by-Value Miscompilation in `laser-emit-c`
- **Observed:** While implementing `sha256_compress(inout h: FixedArray[u32, 8], ...)` in [hmac_sha256.lsr](../targets/target_b_edge_router/laser/hmac_sha256.lsr), `laser test`'s 3-arm parity runner failed: **Pilot** (`crates/laser-pilot/src/lib.rs:451–456`) propagates mutations to `inout`/`out` arguments back into caller locals, whereas **C11 codegen** (`crates/laser-emit-c/src/ffi.rs:89–108`, `crates/laser-emit-c/src/emit.rs:365,969,1080`) only checks `is_large_in_record(ty, ParamMode::In, module)` and emits `inout`/`out` parameters of non-slice types (`Record`, `FixedArray`, scalars, `Arena`, `Pool`) **by value (`T l_0`)**!
- **Impact:** Any function mutating an `inout` `Record`, `FixedArray`, scalar, `Arena`, or `Pool` silently discards every mutation in native C11 while succeeding in Pilot. We worked around it in `hmac_sha256.lsr` by returning `FixedArray[u32, 8]` by value, which masked the underlying compiler bug rather than fixing it.
- **Root cause:** `emit.rs` distinguishes pass-by-pointer only for large `ParamMode::In` (`const T *`), with no `is_mut_ref_param` (`T *`) rule for `ParamMode::InOut` / `ParamMode::Out` on non-slice types (note: `MutSlice[T]` is a 2-word `{ ptr, len }` struct whose interior mutations go through `ptr`, so mutating elements works by value, though rebinding the slice itself would require pointer passing; `Record`, `FixedArray`, `Arena`, `Pool`, and scalars MUST pass by `T *` for `inout`/`out`!).

### Crack 2 (Architecture & Ergonomics) — Missing `Slice.sub(off, len)` and `FixedArray.as_slice()` / `.as_mut_slice()`
- **Observed:** In [conn_machine.lsr](../targets/target_b_edge_router/laser/conn_machine.lsr#L316-L331) and [platform.h](../targets/target_b_edge_router/platform/platform.h#L139-L152), Beam could not derive sub-slices `rx_buf.sub(body_off, body_len)` or `rx_buf.sub(sig_off, sig_len)` — forcing `step_conn_rx` to return `ACT_ACQUIRE_SLOT` to hand-written C solely so C could construct `{ slot->rx_buf + body_off, body_len }` and call back into Beam's `step_webhook_auth_and_json`! Similarly, in [webhook_json.lsr](../targets/target_b_edge_router/laser/webhook_json.lsr#L371-L468), formatting `jbuf: FixedArray[u8, 256]` duplicated `append_bytes` and `append_i32_dec` inline because `FixedArray` could not project a lexical `Slice[u8]` / `MutSlice[u8]` view (`as_slice()` / `as_mut_slice()`).
- **Impact:** Artificial C round-trips on the hot path, duplicated byte-formatting code, and inflated Beam LOC (`2,021` LOC across 4 Target B modules vs. `360` LOC `.ibx.ts` + `757` LOC Rust = `1,117` LOC in Hybrid).

### Crack 3 (Host Ownership & App-Entry Gap) — `extern fn`, `laser build --link`, & Reusable `std/` Modules
- **Observed:**
  1. `laser-syntax` already parses `extern name: Type`, and `laser-ir` records `self.externs`, **but `laserc` has no callable `extern fn foo(...) -> Ret` syntax, elaboration, or C emission**, and `laser build` emits only `.o` / `.a` / `.c` (no final executable linking against external C platform/staticlib archives). As a result, `main()` and `router_worker_drive_rx` still live in **`698` LOC of hand-written C11** (`platform.h` + `platform_os.c`), rather than Beam owning the request/CAS/VM dispatch loop directly over a thin syscall/embed FFI.
  2. `laser check <file.lsr>` only checks single standalone files (failing on multi-module `use` imports like `conn_machine.lsr`, which must be checked via `laser build`), and `laser test` does not yet link multi-module imports automatically.
  3. Zero reusable `std/` modules exist yet: every new program must re-author SHA-256, HMAC, hex/decimal formatting, HTTP/1.1 framing, and JSON scanning from scratch.

### Crack 4 (Maintainability & Cap Pressure) — Three Core Compiler Files Within ~90 Lines of the 1,500-Line Hard Cap
- **Observed (`wc -l` as of `74977313`):**
  - `crates/laser-ir/src/laws.rs`: **`1,411 / 1,500` LOC** (`89` lines left)
  - `crates/laser-emit-c/src/emit.rs`: **`1,410 / 1,500` LOC** (`90` lines left)
  - `crates/laser-ir/src/elaborate.rs`: **`1,382 / 1,500` LOC** (`118` lines left)
  - `crates/laser-pilot/src/lib.rs`: **`1,208 / 1,500` LOC**
  - `crates/laser-verify/src/verify_t1.rs`: **`1,194 / 1,500` LOC**
- **Impact:** Any Phase 4 witness-certificate emission or Core-C lift-back map instrumentation will immediately violate `caps`'s 1,500-line file limit unless these modules are decomposed cleanly first.

### Crack 5 (Empirical TCB Reality & Unmeasured Goal #1) — Where Real Bugs Actually Occurred, Plus Zero Blind Agent Data
- **Observed TCB bug distribution across Phases 1–3:**
  - **Edge 2 (`laser-verify` Tier-1 Octagons/Farkas):** **0 unsound check deletions** observed across 20,000+ fuzzed inputs and 4 live targets (all verification bugs found in LLP 0015 were *rejected* false positives or missing `certify:` enforcement on warm cache hits, already fixed).
  - **Edge 3 (`laser-emit-c` `emit.rs` + `rt_h.rs`):** **2 real silent miscompilation bugs** caught only by 3-arm / differential fuzzing: (a) A1 64-bit wrapping ops (`+%`/`-%`/`*%`) truncating `u64` to 32-bit `laser_u32_*_wrap`, and (b) Phase 3 `inout` non-slice parameters passing by value in C11!
  - **Implication for Phase 4:** Freezing `TypedIR` *before* fixing `inout`, `Slice.sub`, `FixedArray.as_slice`, and `extern fn` would invalidate Phase 4's witness and lift-back formats immediately. Worse, treating Edge 2 (Tier-1 Lean witness checker) as the sole Phase 4 priority while delaying Edge 3 (Core-C translation validation) would spend effort where 0 soundness bugs occurred while leaving the edge that produced **100% of our real miscompilations** unchecked!
- **Observed gap against [LLP 0000.000](0000.000-fire-goals.principles.md) Goal #1:** We still have **zero blind agent-authoring measurements** comparing frontier-agent repair turns and wall-clock time in Laser v2 vs. Rust on a real systems task. Measuring this *before* locking `TypedIR` for Phase 4 ensures any remaining diagnostic/ergonomic friction is discovered while changes are still cheap.

---

## 3. Confidence Assessment

- **[observed]** All measurements, LOC counts, and bug root causes above are verified directly from the repository at commit `74977313`.
- **[inferred]** Inserting a tightly bounded **Phase 3.5** (compiler soundness + `Slice.sub`/`FixedArray.as_slice` + `extern fn` + `std/` extraction + compiler splits + a blind agent-authoring bakeoff) before Phase 4's TCB closure will yield a much cleaner `TypedIR`, directly validate Goal #1, and give Phase 4's witness checker and Core-C lift-back validator a stable, real-world target. The exact design and exit gates are proposed in [LLP 0017.000](0017.000-phase-35-soundness-extern-std-and-bakeoff.rfc.md).


---

<a id="llp-0017000-phase-35-soundness-extern-std-and-bakeoff"></a>

# LLP 0017.000: Phase 3.5 Plan — Sound `inout` Lowering, Sub-Slices, `extern fn` + Laser `main()`, `std/` Extraction, Compiler Splits, & Blind Agent Bakeoff (Re-Sequencing Phase 4)

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop, Verification, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Parent:** LLP 0017
**Related:** LLP 0000, LLP 0000.000, LLP 0011, LLP 0011.000, LLP 0014, LLP 0016, LLP 0017, [NOT-DOING](../rules/NOT-DOING.md)

## Summary

[observed] [LLP 0017](0017-post-phase-3-empirical-findings-and-plan-reassessment.research.md) documented five concrete cracks exposed by Phase 3 Target B (`74977313`): a silent `inout` pass-by-value C11 miscompilation bug, missing `Slice.sub` / `FixedArray.as_slice`, missing callable `extern fn` + `laser build --link` (leaving `main()` and `router_worker_drive_rx` in `698` LOC of hand-written C), three core compiler files within ~90 LOC of the 1,500-line cap (`laws.rs` `1,411`, `emit.rs` `1,410`, `elaborate.rs` `1,382`), zero reusable `std/` modules, and zero empirical blind-agent authoring data against Rust.

[inferred] **Proposal:** Insert a tightly scoped, 4-gate **Phase 3.5** before starting Phase 4 (Honest TCB Closure), and **re-balance Phase 4** so Edge 3 (Core-C translation validation of `TypedIR → C11`, where 100% of our real miscompilations occurred) sits co-equal alongside Edge 2 (independent Tier-1 Farkas/Octagon witness checker), while keeping Copy-and-Patch, `machine`/`yield`, `Own[ByteBuf]`, and Z3 `forall` SMT strictly deferred.

---

## 1. Fundamental Design Decisions (For 5-Seat Panel Scrutiny)

### 1.1 Decision 1 — Sound `inout` / `out` Lowering Across `TypedIR`, C11, Pilot, & Rust FFI

[observed] `emit.rs` passes `ParamMode::In` large records/`FixedArray`s by `const T *`, but passes `ParamMode::InOut` and `ParamMode::Out` non-slice parameters by value (`T l_k`) — silently discarding all mutations in C11 while Pilot mutates caller locals!

[inferred] **Proposed Fix:**
- Introduce one uniform helper `c_param_passing(ty, mode, module) -> ParamPassing { ByVal, ConstPtr, MutPtr }` shared across `emit.rs`, `ffi.rs`, and `sunfish` `.lsri` hashing:
  - `MutPtr` (`T *`): any `ParamMode::InOut` or `ParamMode::Out` parameter whose type is `Scalar`, `Record`, `Sum`, `FixedArray`, `Arena*`, or `Pool` (i.e. everything except 2-word `MutSlice[T]`, whose interior `ptr` is already mutable by value; rebinding a `MutSlice` parameter itself stays disallowed at Tier 0).
  - `ConstPtr` (`const T *`): any `ParamMode::In` parameter whose type is `Record` (`size > 16`), `FixedArray` (`size > 16`), `Arena*`, or `Pool`.
  - `ByVal` (`T`): all other `in`/`move` parameters and `Slice`/`MutSlice`/`SlabView`/`Handle`.
- Update all dereference sites in `emit.rs` (`Local`, `FieldGet`, `FieldAssign`, `SliceLoad`/`SliceStore` on `FixedArray`, `Arena*`/`Pool*` method receivers, `Assign`, and forwarding calls where a `MutPtr` param is forwarded to another `MutPtr` or `ConstPtr` param without double-`&`!).
- **Law-1 `restrict` soundness:** Emit C11 `restrict` ONLY when Law 1 statically enforces pairwise disjointness of `MutPtr` / `MutSlice` arguments at every call site (verified in `laws.rs`), never blindly on `@export_abi` C headers where external C callers could alias pointers.
- **Regression gate:** Add 3-arm parity tests (`-O3 == ASan/UBSan == Pilot`) mutating `inout` `Scalar`, `Record`, `FixedArray[u32, 8]` (re-enabling `inout h` in `sha256_compress`!), `Arena`, and `Pool` across both single-module and multi-module `.lsri` calls, plus negative Law-1 aliasing test rejecting `f(inout x, inout x)` and `f(in x, inout x)`.

### 1.2 Decision 2 — Lexical Sub-Slicing (`Slice.sub`) & Fixed-Array Views (`FixedArray.as_slice` / `.as_mut_slice`)

[inferred] **Proposed Design (Zero Lifetime Parameters — Strictly Law-1 Lexical Views):**
1. **`s.sub(off, len) -> Slice[T]` (and `ms.sub_mut(off, len) -> MutSlice[T]`):**
   - `TypedIR` statement `IrStmt::SliceSub { dst, slice, off, len, writable, unchecked, span }`.
   - **Tier-1 Octagon check deletion:** Proves `0 <= off && 0 <= len && off + len <= slice.len` (`u64` overflow-safe check if residual!), and seeds `dst.len == len` directly into the Octagon pack so subsequent indexing into `dst` deletes 100% of bounds checks!
   - **Law-1 aliasing:** `dst` inherits a read-lock (`sub`) or exclusive-lock (`sub_mut`) on `slice`'s root path for its lexical scope (or enclosing `with` block), preventing simultaneous mutation of `slice` while `dst` is live.
2. **`arr.as_slice() -> Slice[T]` & `arr.as_mut_slice() -> MutSlice[T]` on `FixedArray[T, N]`:**
   - `TypedIR` statement `IrStmt::FixedAsSlice { dst, array, writable, span }`.
   - Zero runtime checks (`len` is statically `N`); seeds `dst.len == N` into Octagons!
   - Lowers in C11 to `(LaserSliceU8){ l_arr.data, N }` (or `l_arr->data` if `arr` is `ConstPtr`/`MutPtr`).
   - **Law-3 / Escape safety:** Because `Slice`/`MutSlice` are `SecondClassShared`/`SecondClassExclusive`, Tier-0 **already forbids** returning `dst` from a function or storing it in any `Record`, `Sum`, `Arena`, or `Pool` — guaranteeing `dst` can NEVER outlive stack-allocated `arr`!
- **Payoff on Target B:** Eliminates the C bounce-back between `step_conn_rx` and `step_webhook_auth_and_json` completely (one unified Beam `step_conn_rx` slices `rx_buf.sub(body_off, body_len)` and `rx_buf.sub(sig_off, sig_len)` directly!) and eliminates duplicated `jbuf` formatting loops in `webhook_json.lsr` by passing `jbuf.as_mut_slice()` straight to `append_bytes`/`append_i32_dec`!

### 1.3 Decision 3 — Callable `extern fn`, Multi-Module `laser check`/`test`, & `laser build --link`

[inferred] **Proposed Design (Explicit, Audited, Zero Ambient Magic):**
1. **Explicit `extern fn` syntax in Beam (strictly narrow C ABI subset):**
   ```text
   extern fn plat_shared_i64_load(in slot: u32) -> u64
     facets: no_gc
   extern fn ibex_vm_call_policy(in vm: u64, in tenant: i32, in ev: i32, in amt: i32) -> i64
     facets: may_gc
   ```
   - `extern fn` calls directly to an unprefixed C symbol (`plat_shared_i64_load(...)`, NOT `laser_*`), returning its C return value directly (no `uint32_t` trap status wrapper — C ABI matching real host shims!).
   - **Allowed parameter/return types in Phase 3.5:** Scalars (`bool`, `u8`, `i32`, `u32`, `i64`, `u64`, `usize`, `f64`), `@export_abi` POD records (`ByVal`/`ConstPtr`/`MutPtr`), and 2-word `LaserSlice*` / `LaserMutSlice*` (matching `laser_rt.h` directly).
   - **Auditability & `certify:` honesty:** Every `extern fn` is itemized in `laser audit` (counted in Edge 5 FFI surface). A function calling an `extern fn` CANNOT claim `certify: no_trap` or `no_alloc` unless the `extern fn` explicitly declares its trusted facet contract (recorded separately in `laser audit` as an **extern assumption**, never silently conflated with proved Beam code!).
   - **Pilot behavior:** `laser test` refuses to fabricate extern return values (reports explicit `PilotTrap::Unsupported("extern fn ...")` unless run on pure modules); pure logic remains 100% 3-arm tested.
2. **Multi-module `laser check` / `laser test` + `std/` search path (`-I` / repo `std/`):**
   - `laser check <entry.lsr>` and `laser test <entry.lsr>` automatically load transitive `use` dependencies (resolving local sibling `.lsr` files first, then `<repo>/std/*.lsr` or `--std-dir <path>`), fixing the current single-file limitation!
3. **`laser build <entry.lsr> --link <out_bin> [--c-src <file.c> ...] [--lib <lib.a> ...] [--lflag <flag> ...]`:**
   - If the entry module defines `pub fn main() -> i32`, `laserc` emits a tiny 3-line C entry wrapper (`int main(int argc, char **argv) { ... return laser_main(...); }`), compiles all Beam modules through Sunfish CAS (preserving early cutoff!), compiles any `--c-src` shims, and links via `clang -fuse-ld=lld` into `<out_bin>`.
   - **Target B refactor:** Move `router_worker_drive_rx` (the full HTTP → HMAC → JSON → Beam CAS rate-limit → `ibex_embed_vm_call` → fault-reset → HTTP response orchestration!) **into Beam (`router_core.lsr`)** calling narrow `extern fn` platform/VM primitives — shrinking `platform.h` from 274 LOC of orchestration down to a thin `< 60` LOC header! *(Keep OS `epoll`/thread/CLI plumbing in `platform_os.c` and DST priority-queue harness in `platform_sim.c` as thin host drivers — or pass `argc`/`argv` into Beam `main()` if clean.)*

### 1.4 Decision 4 — Compiler Modularization & Reusable `std/` Extraction

1. **Pre-Phase-4 Compiler Splits (keeping every Rust source file `< 1,000` LOC, well below `caps`'s 1,500-line hard limit):**
   - `crates/laser-ir/src/laws.rs` (`1,411` LOC) → `laws.rs` (Laws 1–6 ownership/locks/linearity) + `laws_audit.rs` (BMS `forall` linter, termination, DAG/facet checks, unit tests).
   - `crates/laser-emit-c/src/emit.rs` (`1,410` LOC) → `emit.rs` (module/fn/stmt lowering) + `emit_expr.rs` (checked expressions, wrapping/checked ops, record/sum literals, `FixedArray`).
   - `crates/laser-ir/src/elaborate.rs` (`1,382` LOC) → `elaborate.rs` (program/module/item loading & `.lsri`) + `elaborate_stmt.rs` (statement & block lowering).
2. **First Verified `std/` Library (`std/` directory, 100% pure Beam, `0` `raw`, `0 LASER_TRAP_*`, 3-arm tested):**
   - `std/sha256.lsr` (FIPS-180-4 SHA-256 + RFC 4231 HMAC-SHA256 + `ct_eq_hex`)
   - `std/fmt_bytes.lsr` (`append_bytes`, `append_i32_dec`, `append_u32_dec`, `eq_slice_exact`, `eq_slice_ci`)
   - `std/http1.lsr` (Keep-Alive HTTP/1.1 head parser + RFC 9112 chunked decoder + anti-smuggling)
   - `std/json.lsr` (RFC-8259 scanner, string/i32 extractors, value skipper)
   - Refactor Target B (`targets/target_b_edge_router/laser/`) to import directly from `std/*`, proving real code reuse and cutting Target B's app-specific Beam LOC from `2,021` down to ~`400–600` LOC!

### 1.5 Decision 5 — Blind Frontier-Agent Authoring Bakeoff (Validating [LLP 0000.000](0000.000-fire-goals.principles.md) Goal #1)

[inferred] Before freezing `TypedIR` for Phase 4, run a **controlled, blind, isolated-directory agent bakeoff** comparing **Laser v2 (Beam + `std/` + `laserc` JSON diagnostics)** vs. **Rust (`rustc` / `cargo`)** on **two realistic, self-contained systems tasks** not previously in the repo:
1. **Task 1 (Tier-1 parser/codec):** Binary framed TLV + CRC-32/HMAC-SHA256 packet validator & compact summary encoder (`no_alloc`, `bounds_eliminated`, `no_trap`).
2. **Task 2 (Tier-2 container + state machine):** Bounded generational `Pool[Session]` token-bucket rate limiter & session eviction state machine with deterministic teardown.
- **Protocol:** Give two fresh blind frontier-agent subagents (same model family, zero shared context, identical 2-page reference card for Laser vs. standard Rust knowledge) the exact same functional specification + black-box test suite, measuring:
  1. Total **repair turns** to first 100%-passing build+test.
  2. Total **wall-clock compile/check time** vs. **total session wall time**.
  3. **Diagnostic clarity & failure modes** (recording every confusing error, missing idiom, or verifier friction point directly into an empirical report).
  4. Generated **binary size, runtime latency, and residual bounds/trap checks**.
- **Explicit Stop/Action Rule:** Any compiler diagnostic, syntax rough edge, or `verify_t1` false positive that causes `>= 2` wasted repair turns in the blind bakeoff is logged and fixed *before* Phase 4 locks `TypedIR`!

### 1.6 Decision 6 — Re-Sequencing Phase 4 (Honest TCB Closure) Based on Empirical Bug Distribution

[inferred] Update [LLP 0014 §3.2](0014-laser-v2-phase-2-and-beyond.rfc.md#32-phase-4-sketch--honest-tcb-reduction--tier-2-smt) (to be promoted into `LLP 0018` after Phase 3.5 completes):
- **Phase 4a (Co-equal Priority 1) — Edge 3 Core-C Lift-Back / Translation Validator Pilot:** Because 100% of real silent miscompilations in Phases 1–3 (`u64` wrap truncation, `inout` pass-by-value) occurred in `TypedIR → C11`, build a cooperating per-block symbolic validator over `emit.rs`'s Core-C output (using an untrusted block/local map) covering real kernels (`ibc_header`, `std/sha256`, `dispatch_arith_laser`).
- **Phase 4b (Co-equal Priority 1) — Edge 2 Independent Tier-1 Witness Checker:** Emit a frozen Farkas + Octagon proof certificate from `verify_t1` bound to `TypedIR` + `--spec-lock` BLAKE3 hashes, checked by a tiny standalone checker proved sound offline in Lean 4 (explicitly keeping VCGen in the TCB until mechanized `TypedIR` semantics exist).
- **Phase 4c (Opt-in / Secondary) — Tier-2 `SAT_A`/`SAT_M` `forall` SMT & Async Alive2:** Remains strictly opt-in until a concrete product kernel requires `forall` array-ordering proofs.

---

## 2. Staged Phase 3.5 Execution Gates (`3.5a → 3.5b → 3.5c → 3.5d`)

### Gate 3.5a — Compiler Splits + Sound `inout`/`out` Lowering + `Slice.sub` / `FixedArray.as_slice`
- Split `laws.rs`, `emit.rs`, and `elaborate.rs` (every file `< 1,000` LOC).
- Implement `ParamPassing` (`MutPtr` / `ConstPtr` / `ByVal`) across `emit.rs`, `ffi.rs`, `laws.rs`, and `sunfish` `.lsri` hashing; add 3-arm parity regressions for `inout` scalars, records, `FixedArray`s, `Arena`, `Pool`, plus negative Law-1 aliasing rejections.
- Implement `Slice.sub` / `MutSlice.sub_mut` (with Tier-1 Octagon check deletion + Law-1 lock inheritance) and `FixedArray.as_slice` / `.as_mut_slice` (with Law-3 escape prevention).
- **Exit gate:** `cargo test --workspace`, all A0–A3 live Cargo suites, and `npm run check` green; `sha256_compress` refactored back to `inout h: FixedArray[u32, 8]` passing 3-arm parity with `0` traps!

### Gate 3.5b — Callable `extern fn`, Multi-Module `check`/`test`, `laser build --link`, & `std/` Extraction
- Add `extern fn` (with `laser audit` extern-assumption accounting), multi-module `laser check`/`test`, `--std-dir` resolution, and `laser build --link`.
- Extract `std/{sha256,fmt_bytes,http1,json}.lsr` (`0` `raw`, `0 LASER_TRAP_*`, 3-arm tested).
- **Exit gate:** `laser test std/*.lsr` 100% green (`0` traps), multi-module `laser check` green on Target B.

### Gate 3.5c — Target B Refactor Onto `std/` + Beam-Owned Request Loop & Re-Verification
- Refactor `targets/target_b_edge_router` to import `std/*`, use `Slice.sub` + `FixedArray.as_mut_slice`, and move `router_worker_drive_rx` into Beam (`router_core.lsr`) calling narrow `extern fn` platform/VM hooks, compiled & linked via `laser build --link`!
- **Exit gate:** Target B app-specific Beam LOC cut by `>= 60%`, `platform.h` orchestration shrunk to `< 80` LOC, verbatim `smoke.mjs` + 1,000-seed 8-worker DST + TSan + ASan/UBSan/LSan + same-host bakeoff **`>= 200k req/s`** (`0` regression vs. Gate 3.3!).

### Gate 3.5d — Blind Frontier-Agent Authoring Bakeoff (Laser v2 vs. Rust)
- Run the 2-task blind bakeoff (Task 1 TLV+HMAC, Task 2 Pool session rate-limiter) in isolated directories, record verbatim measurements (`turns`, `compile_ms`, `wall_ms`, `binary_size`, `friction_notes`) in `llp/0017.001-blind-agent-bakeoff.research.md`, and fix any high-leverage compiler/diagnostic friction discovered before starting Phase 4.

---

## 3. Open Questions for the 5-Seat Panel

1. **Decision 1 (`inout`/`out` `MutPtr` ABI & `restrict`):** Are there any subtle aliasing or FFI soundness traps in passing `inout`/`out` `Record`/`FixedArray`/`Arena`/`Pool` by `T *` while keeping `MutSlice[T]` by value (e.g., passing the same `Arena` twice, forwarding a `MutPtr` to a `ConstPtr`, or `DropLocal` interaction on `inout` `AffineRaii`)?
2. **Decision 2 (`Slice.sub` & `FixedArray.as_slice` under Law 1 & Law 3):** Is lexical `as_slice()` / `as_mut_slice()` on a stack `FixedArray` 100% sound under our existing 3-level privilege lattice (`SecondClass*` cannot be returned or stored in records/sums/pools), or can `FixedArray` mutation / `Assign` invalidate a live derived slice if Law-1 lock tracking misses a path?
3. **Decision 3 (`extern fn` & `laser build --link` vs. `certify:` honesty):** Should `extern fn` live behind an explicit facet (e.g., `facets: ffi` or `extern`), and is moving `router_worker_drive_rx` into Beam via `extern fn` the right boundary — or should `main()` stay in `platform_os.c` / `platform_sim.c` (making the platform the driver that calls into Beam, Roc-style)?
4. **Decision 4 & 5 (`std/` scope & Blind Agent Bakeoff):** Are the 4 `std/` modules (`sha256`, `fmt_bytes`, `http1`, `json`) the right minimal cut, and is the 2-task blind bakeoff protocol clean enough to produce real signal (without bias from our own syntax card)?
5. **Decision 6 (Phase 4 Re-Sequencing):** Is promoting Edge 3 (Core-C translation validation) to co-equal Priority 1 alongside Edge 2 (Tier-1 witness checker) the right call based on Phases 1–3's empirical bug distribution, or would a lighter-weight automated Edge 3 strategy (e.g., expanded differential fuzzing + ABI checker) beat a custom Core-C symbolic lift-back validator?

---

Report only fundamental issues: wrong problem, wrong approach, a load-bearing assumption that does not hold, a materially simpler design, a constraint that breaks it. At most five, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no fundamental concerns, say so — that is a useful answer.
For each directional decision in LLP 0017.000 (§1 / §3): state which option you would choose and your confidence as a number (0-100).
