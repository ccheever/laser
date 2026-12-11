<a id="llp-0015-phase2-a0-a2-friction-and-cracks"></a>

# LLP 0015: Phase 2 (A0 + A2) Empirical Post-Mortem — Friction, Cracks, and Panel-Finalized Pre-A1 Execution Plan

**Type:** Research
**Status:** Draft
**Systems:** Language, Syntax, IR, Verification, Codegen, Sunfish, Runtime, Interop
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, finalized after Pass 2 blind 3-family panel review (`Fable: Ready w/ minor fixes (80)`, `Grok: Ready w/ minor fixes (78)`, `Astra: 3 soundness fixes (86)`; §3.2): closed every Pass 2 soundness detail — `build.rs` watches directories + ALL files under every compiler crate `src/` (including `laser-cli`) via `include!("src/blake3.rs")` and emits via `OUT_DIR` + sysroot/resource-header identity; `certify_ok` uses obligation-specific verdicts (separating `bounds_eliminated` from `no_trap` + callee trap effects) and trace keys cover every input; `LaserArena`/`LaserPool` enforce `len <= INT32_MAX` at runtime matching Tier-1 seeding with negative regressions + conservative loop-mutability checks; `on_err_drops` rejects live `LinearProtocol` locals at propagating calls at Tier 0; scalar `const` folds directly to `TypedIR` immediates; `pub const` ROM slices link cleanly via non-static symbols + `extern` declarations; integer `match` rejects duplicate cases in elaboration; fixed schedule ordering (`verify_t1.rs` split in Step 1 before `0015.001`, `parser.rs` split in Step 2 before `0015.000`), section refs, and exclusive median-of-5 Clang phase timing.
**Related:** LLP 0011, LLP 0011.000, LLP 0014, [A2_SURFACE.md](../targets/target_a2_ibc/A2_SURFACE.md). Sub-RFCs: [LLP 0015.000](0015.000-beam-systems-ergonomics-const-match-rom.rfc.md), [LLP 0015.001](0015.001-tier2-container-verification-and-checked-handles.rfc.md), [LLP 0015.002](0015.002-sunfish-certify-trace-and-incremental-latency.rfc.md), [LLP 0015.003](0015.003-compiler-modularity-and-benchmark-realism.rfc.md). Reviews: Pass 1 ([input](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.panel-input.md), [Astra](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.astra.md), [Fable](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.fable.md), [Grok](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.grok.md)); Pass 2 ([input](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass2.panel-input.md), [Astra](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass2.astra.md), [Fable](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass2.fable.md), [Grok](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass2.grok.md)).

## Summary

[observed] Implementing Milestones **A0** (`8a0cf434`, live Cargo link against `ibex-seam`) and **A2** (`37a4213d`, 3-module 147-opcode `.ibc` v2 bytecode verifier `1,590` Beam LOC linked live against `ibex-bc::verify` and `ibex-compile` at `9fa85c9`) validated Laser v2's core architectural bets:
- **0/10,000** differential disagreements and **0 observed traps** against `ibex-bc::verify`.
- **50/50 checks deleted** (`0 LASER_TRAP_*` call sites) in Stage 1 (`ibc_header.c`); **119 checks deleted** across all 3 modules.
- **0 memory leaks / 0 UB** under Clang ASan+UBSan exercising Tier-2 `Arena[T]`, `Pool[T]`, `Handle[T]`, and elaborated `IrStmt::DropLocal` on both `ok` and late `fail` paths.
- **`0.933×` Rust latency on leaf functions only** (`12.56 ms` vs `13.46 ms` across `2,000 × 10` real compiled `.ibc` leaf modules where `needs_types == 0`; Stage 1: `0.845×`; Stage 2b `Pool` CFG path not yet timed in this leaf-only corpus — see Crack 4), **`255 ms`** cold parallel `-O3` build (`99 ms` `--dev`), **`5.97 ms`** warm 100% CAS hit (pre-certify-trace), and **100% early cutoff** (`2/3 CAS hits`) on private edits to `ibc_cfg.lsr`.

[observed] At the same time, writing Laser's first real 1,590-line multi-module systems component exposed **four concrete friction and soundness cracks** documented below.

---

## 1. Observed Friction & Cracks (Evidence Inventory)

### Crack 1 — Beam Systems-Code Ergonomics & Duplicate ROM Tables (`Language` / `Syntax` / `Codegen`)
[observed] Direct static inspection of `targets/target_a2_ibc/laser/*.lsr` (`1,590` lines total):
- **38 raw decimal magic constants** (`4294967295`, `2147483648`, `18446744073709551615`, `8388607`, `65520`, `4194303`, `16383`) due to missing top-level `const`.
- **Two duplicated 4,099-byte escaped byte-string literals (`b"\x32\x00..."`)** inside `ibc_decode.lsr` due to missing module-level `const` ROM `Slice[u8]`.
- **16 `else if` dispatch chains** (`11` in `ibc_cfg.lsr`, `5` in `ibc_decode.lsr`) due to missing integer `match` → C `switch`.
- **2 XOR-all-ones workarounds (`b ^ 18446744073709551615`)** due to missing unary bitwise NOT (`~`).
- **Parser error cascade** when `if` appeared in expression position (573 cascading errors instead of clean recovery).

### Crack 2 — Residual `LASER_TRAP_BOUNDS` Sites on Tier-2 Containers & Ad-Hoc C Cleanup (`Verification` / `IR` / `Runtime`)
[observed] While Stage 1 (`ibc_header.c`) reached **0 `LASER_TRAP_*` call sites**, Stage 2a (`ibc_decode.c`, 4 sites) and Stage 2b (`ibc_cfg.c`, 8 sites) still emitted 12 `LASER_TRAP_BOUNDS` sites:
- **6 `Arena.get` sites** were all immediately preceded by explicit user guards (`while ji < jumps.len`, `if tgt >= pc_valid.len { fail ... }`, `if (try_start >= pc_valid.len) || (handler_pc >= pc_valid.len) { fail ... }`, `if jmp_tgt >= pc_handles.len { fail ... }`) that `verify_t1` failed to discharge.
- **6 `Pool.get` / `Pool.update` sites** in `ibc_cfg.c` came from using a generational `Pool[BlockState]` on a dataflow worklist that **never removes elements**.
- **Ad-hoc C-emitter cleanup fallback:** `CEmitter::emit_live_container_cleanup` still synthesizes cleanup on non-`LASER_OK` `Call` propagation instead of carrying explicit `on_err_drops` in `TypedIR`.

### Crack 3 — Sunfish Cache Fingerprint & `certify:` Trace Soundness (`Sunfish` / `CLI`)
[observed] In `crates/laser-sunfish/src/lib.rs`:
1. `SunfishCache.compiler_ver` was hardcoded to `"laserc-v2-p1"`, serving stale `.o` files across `LASER_RT_H` and emitter ABI edits.
2. Moving the CAS trace lookup ahead of `verify_module` (`5.97 ms` warm builds) skipped persisting and enforcing `certify:` verdicts on warm runs.
3. Incremental `--dev` edits to `ibc_cfg.lsr` measured `108.06 ms` end-to-end without yet measuring exclusive Clang startup vs header-parse vs body-codegen phases.

### Crack 4 — File-Cap Headroom & Benchmark Realism (`Architecture` / `Testing`)
[observed]
1. `crates/laser-syntax/src/parser.rs` (`1,488 / 1,500` lines) and `crates/laser-verify/src/verify_t1.rs` (`1,424 / 1,500` lines) are immediately against the 1,500-line `caps` limit.
2. The timed 10-snippet A2 corpus exercised leaf functions (`needs_types == 0`), leaving Stage 2b's CFG worklist unmeasured in timing and leaving `~13 ms` trials inside scheduler noise (`0.828×–1.141×`).

---

## 2. Executable Two-Step Schedule (Panel-Finalized)

[inferred] Per Pass 1 + Pass 2 panel review, execution proceeds in two crisp steps before Milestones **A1** and **A3**:

1. **Step 1 — Soundness Fixes & Low-Jitter Measurement (`0015.002 §1–2`, `0015.003 §1a & §2`, `0015.001 §1–2`):**
   - **Sunfish (`0015.002 §1–2`):** Add `crates/laser-sunfish/build.rs` hashing ALL files under `crates/laser-{syntax,ir,verify,emit-c,sunfish,cli}/src` (watching directories too, using `include!("src/blake3.rs")`, writing only to `OUT_DIR`), plus runtime Clang version + sysroot/resource-dir identity + full flag vector; enforce obligation-specific `certify_ok` (distinguishing `bounds_eliminated` vs `no_trap` + callee traps) identically on cold & warm builds.
   - **Split `verify_t1.rs` FIRST (`0015.003 §1a`), then land `0015.001 §1–2`:**
     - Split `verify_t1.rs` → `verify_t1.rs` + `domain_ops.rs` so `verify_t1` edits stay well below the 1,500-line cap!
     - Enforce `len <= INT32_MAX` in `LaserArena`/`LaserPool` runtime (`rt_h.rs`), land the 3 positive + 2 negative `Arena.len` proof regressions (including conservative loop read-only mutability check), and land pure `TypedIR` `on_err_drops` (rejecting live `LinearProtocol` at propagating calls in Tier 0 and deleting `emit_live_container_cleanup`).
   - **Measure FIRST (`0015.003 §2`, `0015.002 §3`):** Run low-jitter (`>= 100 ms`, median-of-5) **Bucket 1 (leaf)** + **Bucket 2 (Stage 2b CFG worklist)** timings AND exclusive median-of-5 Clang phase timings (`T_spawn`, `T_header = T(rt_h) - T_spawn`, `T_body = T(full) - T(rt_h)`), publishing all numbers in `A2_SURFACE.md`!
2. **Step 2 — High-Leverage Beam Ergonomics (`0015.003 §1b`, `0015.000`):**
   - **Split `parser.rs` FIRST (`0015.003 §1b`),** then land top-level `const` scalars (folded directly to `TypedIR` immediates!) + `const` ROM `Slice[u8]` (non-static symbol + `extern` linkage for `pub const` ROM) + unary bitwise `~` + clean `if`-in-expr parser recovery + integer `match` → C `switch` (with elaborator duplicate-case rejection).
   - Clean up A2 (`ibc_header`, `ibc_decode`, `ibc_cfg`) to use `const`, shared `OPCODE_ROM`, `~`, and integer `match`, verify 0 residual regressions + 10,000-case differential oracle green, then assess and proceed directly into **Milestone A1** (`ibex-seam`) and **Milestone A3** (`dispatch_arith_laser.h`)!
3. **Explicitly Deferred:**
   - Non-trapping `Pool` API (`0015.001 §3`): deferred to Phase 3 (designed with mandatory `fail` edge + in-place access when a target actually removes handles).
   - Sunfish `.pch` (`0015.002 §3`): deferred unless exclusive median `T_header` is both dominant and `> 40 ms`.
   - `if` value expressions, `i8`/`u16`/`i16` scalar types, and sweeping `< 1,000`-LOC refactors of untouched files.

---

## 3. Panel Review History & Dispositions (2026-12-11)

### 3.1 Pass 1 Dispositions (3/3 unanimous convergence on 6 directional revisions)

| # | Pass 1 Finding / Fork | Seats | Resolution Applied |
|---|---|---|---|
| **1** | **Compiler fingerprint incomplete:** Must hash ALL compiler sources via std-only `build.rs` (zero manual bumps). | 3/3 | Adopted (`0015.002 §1`). |
| **2** | **Defer PCH & measure Clang phases first (Fork 3).** | 3/3 | Adopted (`0015.002 §3`). |
| **3** | **Bucket 2 is a measurement trigger, not a pre-A1 perf blocker; split only cap-bound files (Fork 4).** | 3/3 | Adopted (`0015.003`). |
| **4** | **Keep `if` statement-only + 5-int core; stage `const`/`ROM`/`~` + int `match` (Fork 1).** | 3/3 | Adopted (`0015.000`). |
| **5** | **Keep `on_err_drops`, reject `is_live` flow refinement, defer non-trapping `Pool` API to Phase 3 (Fork 2).** | 3/3 (`on_err_drops`/no `is_live`), Fable+Grok (Pool) | Adopted (`0015.001`). |
| **6** | **Per-site `Arena.len` proof regressions instead of blind `[0, i32::MAX]` assumption.** | Grok #3 | Adopted (`0015.001 §1`). |

### 3.2 Pass 2 Dispositions (`Fable: Ready w/ minor fixes 80`, `Grok: Ready w/ minor fixes 78`, `Astra: 3 soundness fixes 86`)

| # | Pass 2 Finding | Seats | Resolution Applied (Finalized Drafts) |
|---|---|---|---|
| **1** | **Fingerprint watch-list, non-`.rs` files, `laser-cli`, `OUT_DIR`, vendored BLAKE3, & sysroot/header identity:** Watch directories + all files under every compiler crate `src/` (incl. `laser-cli`), reuse `blake3.rs` via `include!`, write only to `OUT_DIR`, and include Clang resource/sysroot header identity. | **Astra #3, Fable #2, Grok #1** | **Fixed (`0015.002 §1`):** All specified and covered by unit tests. |
| **2** | **Obligation-specific `certify_ok` + trace key covers `certify:` annotations:** Separate `bounds_eliminated` (zero bounds residuals) from `no_trap` (zero local residuals + callee trap-freedom), and ensure `compute_normalized_ir_hash` includes `certify` + `facets`. | **Astra #1, Fable #1** | **Fixed (`0015.002 §2`):** Obligation-specific verdict + cold/warm + differing-`certify` trace tests. |
| **3** | **Runtime `len <= INT32_MAX` invariant + negative proof regressions + conservative loop-mutability + linear-at-propagating-call:** Enforce `len <= INT32_MAX` in `rt_h.rs`, add negative unguarded/havoc regressions, define read-only container conservatively, and check live `LinearProtocol` at propagating calls at Tier 0. | **Astra #2, Fable #3** | **Fixed (`0015.001 §1–2`):** Runtime cap + negative regressions + conservative mutability + Tier-0 linear-at-`try` check. |
| **4** | **Scalar `const` folded to `TypedIR` immediate + `pub const` ROM linkage + duplicate `switch` cases:** Fold scalar `const` directly to `PureExpr::Int/Bool/Byte` before `verify_t1`, use non-static symbol + `extern` decl for `pub const` ROM (`.lsri` carries len + content hash), and reject duplicate integer `match` cases in elaboration. | **Fable #4, Grok #2** | **Fixed (`0015.000 §1–2`):** Explicit folding, ROM linkage, and duplicate-case rejection + zero-regression A2 check. |
| **5** | **Schedule ordering, section cross-refs, exclusive median-of-5 Clang phases, & rationale hygiene:** Move `verify_t1.rs` split into Step 1 before `0015.001`, fix `0015.001 §1–2` refs, compute exclusive `T_spawn`/`T_header`/`T_body` medians over 5 trials, qualify leaf-only latency in Summary, and gate splits on `npm run check`. | **Fable #5, Grok #3, Grok #4** | **Fixed (`0015`, `0015.001`, `0015.002`, `0015.003`).** |
