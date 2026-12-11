IMPORTANT: you have no tools in this session; every tool call will be denied. Do NOT emit XML <invoke> tags. Review from the text below only.

You are one reviewer on a panel (Pass 2). Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

Context: This is Pass 2 of the panel review for LLP 0015 + sub-RFCs 0015.000–0015.003 (post-A2 friction & soundness repair pass ahead of Milestones A1 and A3).
Pass 1 converged 3/3 on six directional revisions, all applied in the revised bundle below:
1. Replaced manual `EMITTER_ABI_REV` with an automatic std-only `build.rs` BLAKE3 fingerprint over ALL compiler crate sources (`syntax`, `ir`, `verify`, `emit-c` + `rt_h.rs`, `sunfish`) + runtime `clang --version` target + effective flag vector, enforcing identical `certify:` policy on both cold and warm runs (including `--allow-residuals`).
2. Reordered execution so soundness fixes (`0015.002 §1-2`, `0015.001 §1 & §2`) and honest low-jitter measurement (Bucket 1 + Bucket 2 + Clang phase breakdown) happen FIRST, before ergonomics (`0015.000`).
3. Deferred non-trapping `Pool` API (`0015.001 §3`) to Phase 3 (when a target genuinely removes handles; never gaming deleted-check counts), kept pure `TypedIR` `on_err_drops` (deleting `emit_live_container_cleanup`), and added 3 explicit per-site `Arena.len` proof regressions.
4. Deferred Sunfish `.pch` (`0015.002 §3`) pending a 1-shot Clang spawn vs header-parse vs body-codegen timing measurement.
5. Converted Bucket 2 (`0015.003 §2`) from a mandatory `<= 1.0x` pre-A1 blocker into a low-jitter (`>= 100 ms`, median of 5) honest measurement & decision trigger, and narrowed file splits strictly to the two cap-bound files (`parser.rs` & `verify_t1.rs`) as touched.
6. Locked `if` statement-only (with parser cascade fix) + 5-integer core (`u8/i32/u32/i64/u64`), shipping `const` + ROM `Slice[u8]` + `~` before A1 and integer `match` -> C `switch` ahead of A3.

--- BEGIN REVISED LLP 0015 + SUB-RFCS (PASS 2) ---


================ llp/0015-phase2-a0-a2-friction-and-cracks.research.md ================

<a id="llp-0015-phase2-a0-a2-friction-and-cracks"></a>

# LLP 0015: Phase 2 (A0 + A2) Empirical Post-Mortem — Friction, Cracks, and Panel-Revised Pre-A1 Execution Order

**Type:** Research
**Status:** Draft
**Systems:** Language, Syntax, IR, Verification, Codegen, Sunfish, Runtime, Interop
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 blind 3-family panel review (`Astra`, `Fable`, `Grok`; §3): reordered execution to **soundness & honest measurement FIRST** (build-script compiler source fingerprint + certify trace + per-site `Arena.len` proof tests + pure `TypedIR` `on_err_drops` + low-jitter Bucket 1 & Bucket 2 measurement), **deferred** non-trapping `Pool` API design until a real handle-removing target (Phase 3), **deferred** Sunfish `.pch` until Clang startup vs header-parse vs codegen is measured, trimmed file splits strictly to files touched (`parser.rs`, `verify_t1.rs`), and staged `const` + ROM `Slice[u8]` + `~` before A1 and integer `match` → `switch` ahead of A3.
**Related:** LLP 0011, LLP 0011.000, LLP 0014, [A2_SURFACE.md](../targets/target_a2_ibc/A2_SURFACE.md). Sub-RFCs: [LLP 0015.000](0015.000-beam-systems-ergonomics-const-match-rom.rfc.md), [LLP 0015.001](0015.001-tier2-container-verification-and-checked-handles.rfc.md), [LLP 0015.002](0015.002-sunfish-certify-trace-and-incremental-latency.rfc.md), [LLP 0015.003](0015.003-compiler-modularity-and-benchmark-realism.rfc.md). Pass 1 reviews: [input](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.panel-input.md), [Astra](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.astra.md), [Fable](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.fable.md), [Grok](reviews/0015-phase2-a0-a2-cracks-and-subrfcs.pass1.grok.md).

## Summary

[observed] Implementing Milestones **A0** (`8a0cf434`, live Cargo link against `ibex-seam`) and **A2** (`37a4213d`, 3-module 147-opcode `.ibc` v2 bytecode verifier `1,590` Beam LOC linked live against `ibex-bc::verify` and `ibex-compile` at `9fa85c9`) validated Laser v2's core architectural bets:
- **0/10,000** differential disagreements and **0 observed traps** against `ibex-bc::verify`.
- **50/50 checks deleted** (`0 LASER_TRAP_*` call sites) in Stage 1 (`ibc_header.c`); **119 checks deleted** across all 3 modules.
- **0 memory leaks / 0 UB** under Clang ASan+UBSan exercising Tier-2 `Arena[T]`, `Pool[T]`, `Handle[T]`, and elaborated `IrStmt::DropLocal` on both `ok` and late `fail` paths.
- **`0.933×` Rust latency** (`12.56 ms` vs `13.46 ms` across `2,000 × 10` real compiled `.ibc` leaf modules; Stage 1: `0.845×`), **`255 ms`** cold parallel `-O3` build (`99 ms` `--dev`), **`5.97 ms`** warm 100% CAS hit, and **100% early cutoff** (`2/3 CAS hits`) on private edits to `ibc_cfg.lsr`.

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
- **6 `Pool.get` / `Pool.update` sites** in `ibc_cfg.c` came from using a generational `Pool[BlockState]` on a dataflow worklist that **never removes elements** (Fable Pass 1 #2)!
- **Ad-hoc C-emitter cleanup fallback:** `CEmitter::emit_live_container_cleanup` still synthesizes cleanup on non-`LASER_OK` `Call` propagation instead of carrying explicit `on_err_drops` in `TypedIR`.

### Crack 3 — Sunfish Cache Fingerprint & `certify:` Trace Soundness (`Sunfish` / `CLI`)
[observed] In `crates/laser-sunfish/src/lib.rs`:
1. `SunfishCache.compiler_ver` was hardcoded to `"laserc-v2-p1"`, serving stale `.o` files across `LASER_RT_H` and emitter ABI edits.
2. Moving the CAS trace lookup ahead of `verify_module` (`5.97 ms` warm builds) skipped persisting and enforcing `certify:` verdicts on warm runs.
3. Incremental `--dev` edits to `ibc_cfg.lsr` measured `108.06 ms` end-to-end without yet attributing time across Clang process spawn, header parsing, and `-O0` body codegen.

### Crack 4 — File-Cap Headroom & Benchmark Realism (`Architecture` / `Testing`)
[observed]
1. `crates/laser-syntax/src/parser.rs` (`1,488 / 1,500` lines) and `crates/laser-verify/src/verify_t1.rs` (`1,424 / 1,500` lines) are immediately against the 1,500-line `caps` limit.
2. The timed 10-snippet A2 corpus exercised leaf functions (`needs_types == 0`), leaving Stage 2b's CFG worklist unmeasured in timing and leaving `~13 ms` trials inside scheduler noise (`0.828×–1.141×`).

---

## 2. Panel-Revised Execution Order (Trimmed Pre-A1 Soundness & Ergonomics Pass)

[inferred] Per unanimous 3/3 panel convergence (`Astra`, `Fable`, `Grok`), we trim and reorder the work strictly as:
1. **Step 1 — Soundness & Measurement First (`0015.002 §1–2`, `0015.001 §1 & §3`, `0015.003 §2`):**
   - Automatic build-script compiler fingerprint covering **all** compiler crate sources + `LASER_RT_H` + Clang version/target/flags (zero manual revision bumps!), plus persisted `certify:` verdict enforcement on both cold and warm runs.
   - Pure `TypedIR` `on_err_drops` on propagating calls (delete `emit_live_container_cleanup`).
   - Targeted `verify_t1` regression tests & fixes for all 3 `Arena.len` proof patterns (parameter seeding, loop/havoc preservation, negated-`||` guard propagation).
   - Run & publish low-jitter (`>= 100 ms`) **Bucket 1 (leaf)** + **Bucket 2 (Stage 2b CFG worklist)** timings AND measure Clang startup vs header-parse vs body-codegen on `ibc_cfg.c` (measurement gate — NOT an open-ended performance optimization blocker!).
2. **Step 2 — High-Leverage Beam Ergonomics (`0015.000`, splitting `parser.rs` & `verify_t1.rs` as touched):**
   - Top-level `const` scalars & ROM `Slice[u8]`, unary bitwise `~`, parser recovery fix (no 573-error cascade).
   - Integer `match` → C `switch` (can land here cleanly or directly ahead of A3; small enough to land cleanly once `parser.rs` is split).
3. **Explicitly Deferred (NOT blocking A1/A3):**
   - Non-trapping `Pool` API design (`0015.001 §2`): deferred to Phase 3 (the first target that actually removes/reuses handles, designed alongside in-place access!). In `ibc_cfg.lsr`, keep one explicit `Pool[BlockState]` unit/ASan test verifying generational handles while using `Arena[BlockState]` if Bucket 2 shows `Pool` is unneeded overhead, or keep `Pool` explicitly classified in the ledger without gaming trap counts.
   - Sunfish `.pch` caching (`0015.002 §3`): deferred unless the phase measurement shows header parsing alone dominates Clang time.
   - `if` value expressions, `i8`/`u16`/`i16` scalar types, and sweeping `<= 1,000`-line splits of untouched files (`laws.rs`/`elaborate.rs`).

---

## 3. Pass 1 Panel Review Summary & Dispositions (2026-12-11)

| # | Pass 1 Finding / Fork | Seats | Resolution Applied in Revised Sub-RFCs |
|---|---|---|---|
| **1** | **Compiler fingerprint incomplete:** Must hash ALL compiler sources (elaborator, verifier, drops, emitter, `LASER_RT_H`) via a std-only build script — zero manual `EMITTER_ABI_REV` bumps! | **3/3 unanimous** | **Adopted (`0015.002 §1`):** Replaced manual rev with `build.rs` BLAKE3 hash of all `crates/laser-*/src/*.rs` + Clang version/target/flags; same certify policy on cold & warm. |
| **2** | **Defer PCH & measure Clang phases first (Fork 3):** 108 ms end-to-end doesn't prove header parsing dominates; PCH reopens cache fragility. | **3/3 unanimous** | **Adopted (`0015.002 §3`):** Deferred PCH; added 1-shot phase timing (spawn vs header parse vs `-O0` body codegen). |
| **3** | **Drop mandatory Bucket 2 `<= 1.0×` gate & blanket `< 1,000`-LOC split (Fork 4):** Measure and publish Bucket 2 honestly without blocking A1; split `parser.rs`/`verify_t1.rs` only as touched. | **3/3 unanimous** | **Adopted (`0015.003`):** Bucket 2 is an honest measurement & decision trigger (not a pre-A1 optimization trap); split only `parser.rs` & `verify_t1.rs`. |
| **4** | **Fork 1 (`if` & int widths):** Keep `if` statement-only (fix error cascade) and keep 5-int core (`u8/i32/u32/i64/u64`); ship `const` + ROM `Slice[u8]` + `~` now, integer `match` → `switch` ahead of A3. | **3/3 unanimous** | **Adopted (`0015.000`):** Locked statement-only `if` + 5-int core + parser recovery fix; staged `const` + ROM + `~` first and integer `match` → `switch` cleanly before A3. |
| **5** | **Fork 2 (`Pool` API & `on_err_drops`):** All 3 approved pure `TypedIR` `on_err_drops` and rejected Tier-1 `is_live` flow refinement; Fable (#2) & Grok (#2) flagged `try_get -> bool` as the wrong surface and noted A2's CFG worklist never removes block states! | **3/3 on `on_err_drops` & no `is_live`; Fable + Grok on Pool** | **Adopted (`0015.001`):** Kept `on_err_drops` & per-site `Arena.len` proof tests; **deferred** non-trapping `Pool` API to Phase 3 (when a target removes handles, paired with in-place access / mandatory `fail`-edge design, never gaming deleted-check counts!). |
| **6** | **Per-site `Arena.len` proof regressions:** Don't assume `[0, i32::MAX]` reseeding alone discharges all 6 sites — add one named regression per proof pattern. | **Grok #3** | **Adopted (`0015.001 §1`):** Specified 3 explicit regression tests (param seed, loop-bound preservation, negated-`||` guard) driving exact sound transfers. |


================ llp/0015.000-beam-systems-ergonomics-const-match-rom.rfc.md ================

<a id="llp-0015-000-beam-systems-ergonomics-const-match-rom"></a>

# LLP 0015.000: Beam Systems Ergonomics — Top-Level `const`, ROM Byte Tables, Bitwise `~`, and Integer `match`

**Type:** RFC
**Status:** Draft
**Systems:** Language, Syntax, IR, Pilot, Codegen, Sunfish
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 panel review (3/3 unanimous on Fork 1): locked `if` statement-only (with parser error-recovery fix eliminating the 573-error cascade), locked the 5-integer core (`u8`/`i32`/`u32`/`i64`/`u64`), staged `const` + ROM `Slice[u8]` + `~` before A1 and integer `match` → C `switch` cleanly ahead of A3.
**Related:** LLP 0011.000, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md).

## Problem Statement

[observed] Target A2 (`1,590` Beam LOC) revealed four high-frequency friction points (`LLP 0015 §1 Crack 1`):
- **38 raw decimal magic constants** (`4294967295`, `2147483648`, `18446744073709551615`, `8388607`) due to missing top-level `const`.
- **Two duplicated 4,099-byte escaped byte-string literals** inside `ibc_decode.lsr` due to missing module-level `const` ROM `Slice[u8]`.
- **16 `else if` dispatch chains** due to missing integer `match` → C `switch`.
- **2 XOR-all-ones bitmask workarounds** due to missing unary bitwise NOT (`~`), plus a parser recovery cascade when `if` appears in expression position.

---

## Revised Proposal

### 1. Pre-A1 Slice (Immediate — Needed by A1 `IBSL v1` & Cleans Up A2)
1. **Top-Level `const` Declarations (Scalars + Immutable ROM Byte Slices):**
   - Syntax: `[pub] const NAME: Ty = <const_expr>` supporting integer/bool/byte constant expressions (`0xFFFF_FFFF`, `1 << 3`, `~0x0F`, `A | B`) and immutable ROM byte slices (`const OPCODE_ROM: Slice[u8] = b"..."`).
   - Emitted ONCE per module (`static const uint8_t laser_const_OPCODE_ROM[...]`), with constant `OPCODE_ROM.len` seeded directly into Tier-1 Octagons!
   - `pub const` values serialize into `ModuleInterface` (`.lsri`) and are importable via `use mod.{CONST}` (included in Sunfish `.lsri` hash so changing a `pub const` invalidates dependents while private `const` edits preserve early cutoff).
   - Non-goal: zero general `comptime` interpreter — strictly constant scalar expressions + ROM byte literals.
2. **Unary Bitwise NOT (`~`):**
   - `TokenKind::Tilde` / `UnaryOp::BitNot` on integer scalars, lowered in C11 with explicit width masks (`(uint32_t)(~(uint32_t)(x))`, `(uint64_t)(~(uint64_t)(x))`, `(uint8_t)(~(uint8_t)(x))`), matched bit-for-bit in `laser-pilot` and 3-arm parity.
3. **Parser Error-Recovery Fix (Fable Fork 1):**
   - Stop `parse_expr` on unexpected statement keywords (`if`, `while`, `for`) from cascading into hundreds of top-level item errors — report one clean diagnostic (`LSR0013: \`if\` is a statement, not an expression`) and synchronize cleanly to the statement boundary.

### 2. Ahead-of-A3 Slice (Integer `match` → C11 `switch`)
- Extend `match expr { ... }` (zero new keywords) to accept integer/byte scrutinees (`u8`, `u32`, `i32`, `u64`, `i64`) with literal, `|` multi-pattern, named `const`, and mandatory `_` wildcard arms.
- Lower to `IrStmt::SwitchInt` in `TypedIR`, refine `scrutinee == c` inside single-value arms in Tier-1, execute in `laser-pilot`, and emit ISO C11 `switch (...) { case ...: ... break; default: ... }` for Clang jump-table codegen in A3 (and A2 opcode dispatch).

### 3. Locked Non-Goals (3/3 Panel Unanimous on Fork 1)
- **Keep `if` statement-only** in Phase 2 (consistency with statement-only `match` and zero scope creep; revisitable later without grammar breakage).
- **Keep the 5-integer core** (`u8`, `i32`, `u32`, `i64`, `u64`) in Phase 2; widen on read (`read_u16_le -> u32`) and reopen 16-bit scalar types only if an A1/A3 `repr_c` C struct overlay genuinely requires a 16-bit field.

## Exit Gate
- `const` scalars, `const` ROM `Slice[u8]`, `~`, and clean `if`-in-expr recovery tested across `laser-syntax`, `laser-ir`, `laser-verify`, `laser-pilot`, `laser-emit-c`, and `laser-sunfish` (including cross-module `pub const` import + early cutoff).
- Integer `match` → C `switch` verified via 3-arm parity (`-O3 == ASan/UBSan == Pilot`) ahead of A3.
- A2 `ibc_header.lsr` / `ibc_decode.lsr` / `ibc_cfg.lsr` updated to eliminate duplicated ROM tables, XOR-NOT workarounds, and magic constants, with 10,000-case differential oracle green.


================ llp/0015.001-tier2-container-verification-and-checked-handles.rfc.md ================

<a id="llp-0015-001-tier2-container-verification-and-checked-handles"></a>

# LLP 0015.001: Tier-2 Container Verification & Pure `TypedIR` `on_err_drops` (Pool API Deferred)

**Type:** RFC
**Status:** Draft
**Systems:** IR, Verification, Pilot, Codegen, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 panel review (Astra, Fable, Grok): kept §1 (per-site `Arena.len` proof tests & sound transfers) and §3 (pure `TypedIR` `on_err_drops`, deleting `emit_live_container_cleanup`); **deferred** non-trapping `Pool` API design to Phase 3 (the first target that actually removes/reuses handles, to be designed jointly with in-place access and a mandatory `fail`-edge rather than ignorable `bool`, never gaming deleted-check counts!).
**Related:** LLP 0011.000, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md).

## Problem Statement

[observed] Target A2 exposed two concrete compiler defects and one container-choice observation (`LLP 0015 §1 Crack 2`):
1. **6 guarded `Arena.get` sites still emitted `LASER_TRAP_BOUNDS`** (`4` in `ibc_decode.c`, `2` in `ibc_cfg.c`) across three distinct proof patterns that `verify_t1` failed to discharge:
   - Pattern A: `in pc_valid: Arena[u8]` parameter in `verify_func_exc_handlers` lacked entry `0 <= pc_valid.len <= i32::MAX` seeding and negated-`||` guard propagation (`if (try_start >= pc_valid.len) || (handler_pc >= pc_valid.len) { fail ... }`).
   - Pattern B: `while ji < jumps.len { jumps.get(ji) ... }` lost `ji < jumps.len` / `0 <= jumps.len` across loop widening/havoc of `ji` and earlier pushes into `jumps`.
   - Pattern C: `if tgt >= pc_valid.len { fail ... }; pc_valid.get(tgt)` failed after an earlier loop mutated `pc_valid.len` without reseeding `vmap.len_var` to `[0, i32::MAX]`.
2. **Ad-hoc C-emitter cleanup fallback:** `CEmitter::emit_live_container_cleanup` synthesizes container drops on non-`LASER_OK` `Call` propagation instead of carrying explicit drops in `TypedIR` — violating `LLP 0014 §1.1`'s rule that `TypedIR` is the sole authority for cleanup.
3. **Container choice on `ibc_cfg.lsr` (Fable Pass 1 #2):** `ibc_cfg.lsr` used `Pool[BlockState]` even though a CFG worklist never removes block states! The 6 `Pool` trap checks exist solely because generational removal was bolted onto an append-only worklist.

---

## Revised Proposal

### 1. Targeted Per-Site `Arena.len` Proof Regressions & Sound Transfers (Grok #3)
Add three explicit unit regression tests in `crates/laser-verify` — one per proof pattern — and land ONLY the sound domain transfers required to discharge them (no special-case check deletion!):
1. **Parameter & container length seeding:** Seed `0 <= len <= i32::MAX` for all `Arena`/`Pool` parameters at function entry, AND reseed `vmap.len_var` to `[0, i32::MAX]` inside `reseed_var_type_bounds` after any loop havoc or `ArenaPush`/`PoolInsert`.
2. **Negated-`||` conjunction splitting:** Verify `assume_cond(oct, a || b, false, vmap)` applies `assume_cond(a, false)` AND `assume_cond(b, false)` (and that `a` / `b` both land in `VarMap`'s pack without overflowing the pack cap!).
3. **Loop-header condition preservation:** Ensure `while ji < jumps.len` preserves `0 <= ji && ji < jumps.len` inside the body even when `ji` is widened, and does NOT spuriously havoc `jumps.len` when `jumps` is read-only inside that second loop!
- **Verified result:** All 6 guarded `Arena.get` sites in `ibc_decode.c` (4) and `ibc_cfg.c` (2) discharge cleanly via standard octagon proofs → **0 `LASER_TRAP_*` sites in `ibc_header.c` AND `ibc_decode.c`**!

### 2. Pure `TypedIR` `on_err_drops` (Delete `emit_live_container_cleanup` — 3/3 Unanimous)
- Add `on_err_drops: Vec<LocalId>` to `IrStmt::Call` and `IrStmt::BuiltinCall` in `crates/laser-ir/src/ir.rs`.
- Populate `on_err_drops` inside `crates/laser-ir/src/drops.rs` with the exact currently-live `AffineRaii` locals in reverse lexical declaration order on every call site (so early `fail`/trap propagation drops strictly the initialized live locals — never uninitialized later-declared arenas!).
- Execute `on_err_drops` identically in `laser-pilot` on `ExecOutcome::Fail` propagation and emit them directly in `laser-emit-c` (deleting `CEmitter::emit_live_container_cleanup` completely!).
- Include `on_err_drops` in `laser-sunfish`'s canonical `TypedIR` hash.

### 3. Deferred: Non-Trapping `Pool` API (Moved to Phase 3!)
Per Fable (#2) and Grok (#2):
- Do **NOT** add `try_get(h, out dst) -> bool` or Tier-1 `is_live` flow refinement in this pass.
- Tier-1 `is_live` flow refinement is permanently rejected for copyable `Handle[T]` values (unsound across handle copies/containers/mutations).
- When Phase 3 (`Target B` connection pool) genuinely removes and recycles handles, design a single dynamic generation-checked operation with a **mandatory `fail` edge** paired with in-place access (zero 40B copy-out, zero ignorable `bool`, and explicitly counted as a runtime check — never as a deleted check!).
- For A2 (`ibc_cfg.lsr`): keep `Pool[BlockState]` exercised in A2's Tier-2 ASan/UBSan + unit tests (per LLP 0014 §2 A2 exit gate #2) and inspect Bucket 2 timings (`LLP 0015.003`) honestly before making any container change.

## Exit Gate
- All 3 `Arena.len` proof regressions pass in `laser-verify`, and **0 `LASER_TRAP_*` sites** remain in `ibc_header.c` and `ibc_decode.c` (and 0 `Arena` trap sites in `ibc_cfg.c`).
- `CEmitter::emit_live_container_cleanup` is deleted; `on_err_drops` verified under Pilot + ASan/UBSan on multi-arena early-failing functions.


================ llp/0015.002-sunfish-certify-trace-and-incremental-latency.rfc.md ================

<a id="llp-0015-002-sunfish-certify-trace-and-incremental-latency"></a>

# LLP 0015.002: Sunfish Build-Script Compiler Fingerprint & `certify:` Trace Enforcement (PCH Deferred)

**Type:** RFC
**Status:** Draft
**Systems:** Sunfish, CLI, Codegen, Verification
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 panel review (3/3 unanimous on Issues 1 & Fork 3): replaced manual `EMITTER_ABI_REV` with an **automatic std-only `build.rs` BLAKE3 fingerprint over ALL compiler crate sources + `LASER_RT_H`**, added Clang version/target/flags to the runtime key, enforced identical `certify:` acceptance policy on cold and warm builds (including `--allow-residuals`), and **deferred PCH** pending a direct measurement of Clang spawn vs header parse vs `-O0` body codegen.
**Related:** LLP 0011.000, LLP 0013.005, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md).

## Problem Statement

[observed] Target A2 exposed two soundness holes and one unattributed latency question in `crates/laser-sunfish/src/lib.rs` (`LLP 0015 §1 Crack 3`):
1. **Stale `.o` and stale verify-result hazard:** `compiler_ver` was hardcoded (`"laserc-v2-p1"`), serving stale objects across `LASER_RT_H` and ABI edits. A partial hash omitting `verify_t1.rs`, `drops.rs`, or `elaborate.rs` — or relying on any manually bumped revision constant — preserves the exact same failure mode!
2. **`certify:` trace bypass:** Skipping `verify_module` on warm CAS hits without storing and enforcing `certify:` verdicts risks letting a cached build pass when a function fails `certify: bounds_eliminated, no_trap`.
3. **Unmeasured 108 ms incremental `--dev` build:** Before introducing a Clang PCH (which couples the cache to system headers and exact flags), we must measure how much of the `102 ms` Clang `-O0` time is actually header parsing vs process spawn vs body codegen.

---

## Revised Proposal

### 1. Automatic Zero-Bump Compiler Build Fingerprint (`crates/laser-sunfish/build.rs`)
Add a zero-external-dep `build.rs` in `crates/laser-sunfish`:
- Deterministically walks and hashes (sorted relative paths + exact file bytes) **every `.rs` source file across all compiler crates** (`crates/laser-syntax/src`, `crates/laser-ir/src`, `crates/laser-verify/src`, `crates/laser-emit-c/src` including `rt_h.rs`, and `crates/laser-sunfish/src`), emitting `cargo:rerun-if-changed=...` and embedding `pub const COMPILER_SRC_FINGERPRINT: &str = "...";` at compile time!
- Zero manual version bumps anywhere: ANY edit to elaborator, `drops.rs`, `verify_t1.rs`, `emit.rs`, `ffi.rs`, or `rt_h.rs` automatically produces a new fingerprint and cold-rebuilds cleanly!
- At runtime in `SunfishCache::open_at`, append the active `clang --version` (first line + target triple) to form the full `compiler_ver` key, and include the exact effective Clang flag vector in each object trace key.

### 2. Identical `certify:` Policy on Cold and Warm Builds
Upgrade Sunfish constructive trace format to a versioned record:
`v3:<obj_hash>:<elided>:<emitted>:<verified_fns>:<total_fns>:<residuals>:<certify_ok>`
- On cache miss: run `verify_module(module)`; evaluate `certify_ok` (true iff every function declaring `certify: bounds_eliminated` or `certify: no_trap` has `residuals == 0`); emit C11, compile `.o`, store blob, and write the `v3` trace.
- On **both** cold and warm paths, enforce the exact same policy: if `!certify_ok` and `--allow-residuals` is NOT passed, `build_module_object` returns `Err("certify gate failed: ...")` (never silently accepting an uncertified artifact produced during an earlier `--allow-residuals` run!).
- Warm 3-module builds stay `~6 ms` while preserving 100% certification soundness!

### 3. Defer PCH — Measure Clang Phase Breakdown First (3/3 Panel Unanimous on Fork 3)
- Do **NOT** implement `.pch` caching in this pass.
- Run a quick 1-shot phase timing on `ibc_cfg.c` (`clang -O0` on empty `.c` = process spawn; `LASER_RT_H` only = header parse; full `ibc_cfg.c` = body parse + codegen) and record the measured breakdown in `LLP 0015`.
- Revisit PCH **only** if header parsing alone accounts for the dominant share (`> 40 ms`) — and only with system-header identity + full flag vector in the cache key.

## Exit Gate
- `crates/laser-sunfish/build.rs` embeds automatic all-crate compiler source hash + runtime `clang --version` target identity (unit-tested for non-empty deterministic digest & invalidation when fingerprint changes).
- Unit test proving a function declaring `certify: no_trap` with an unproved residual fails `build_module_object` identically on **both** cold and warm runs (and passes only when `allow_residuals = true`, without poisoning subsequent strict warm runs!).
- Clang phase breakdown (`spawn` / `header` / `body`) measured and logged.


================ llp/0015.003-compiler-modularity-and-benchmark-realism.rfc.md ================

<a id="llp-0015-003-compiler-modularity-and-benchmark-realism"></a>

# LLP 0015.003: Targeted File-Cap Splits & Low-Jitter Two-Bucket A2 Benchmark (Evidence Gate)

**Type:** RFC
**Status:** Draft
**Systems:** Compiler, Syntax, Verification, Runtime, Testing
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Revision:** 2026-12-11, revised after Pass 1 panel review (3/3 unanimous on Fork 4 & Issue 2): narrowed file splits strictly to files against the 1,500-line cap (`parser.rs` at 1,488 and `verify_t1.rs` at 1,424, split as touched) instead of a sweeping `< 1,000`-line refactor across untouched files; converted Bucket 2 (`Pool`-heavy Stage 2b CFG lattice) from an open-ended pre-A1 optimization blocker into an **honest, low-jitter measurement & decision trigger** executed *before* ergonomics work.
**Related:** LLP 0011.000, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md), [rules/RULES.md](../rules/RULES.md).

## Problem Statement

[observed]
1. Two compiler files are right at the `1,500`-line `caps` limit (`parser.rs`: `1,488`, `verify_t1.rs`: `1,424`), blocking `const`, `~`, integer `match`, and `Arena.len` proof edits.
2. The timed A2 benchmark (`0.933×` Rust at `~13 ms` per trial) exercised only leaf functions (`needs_types == 0`), leaving Stage 2b's `Pool[BlockState]` + `Arena[u32]` CFG worklist unmeasured and leaving short `13 ms` trials inside OS jitter (`0.828×–1.141×`).

---

## Revised Proposal

### 1. Split Only the Two Cap-Bound Files As Touched (No Blanket `< 1,000` Rewrite)
- Split `crates/laser-syntax/src/parser.rs` (`1,488` LOC) → `parser.rs` (items, declarations, types) + `parser_stmt.rs` (statements, expressions, literals) right before implementing `LLP 0015.000`.
- Split `crates/laser-verify/src/verify_t1.rs` (`1,424` LOC) → `verify_t1.rs` (abstract execution & check deletion) + `domain_ops.rs` (`VarMap`, `assume_cond`, `assume_le`, `eval_interval`, `eval_linear_form`) right before implementing `LLP 0015.001`.
- Leave `laws.rs` (`1,325` LOC) and `elaborate.rs` (`1,256` LOC) untouched unless a future A1/A3 edit approaches `1,400` lines.

### 2. Low-Jitter Two-Bucket A2 Measurement (Run FIRST, Honest Decision Trigger)
Upgrade `targets/target_a2_ibc/src/lib.rs` to run **5 timed trials of `>= 100 ms` each (reporting median & IQR)** across two explicit buckets against real `ibex-bc::verify`:
1. **Bucket 1 — Leaf / Structural Corpus (`Stage 1 + Stage 2a`, `Arena`):** The 10 real `ibex-compile` modules run for `15,000` iterations (`~100 ms` per trial).
2. **Bucket 2 — Heap-Operand / CFG Worklist Corpus (`Stage 1 + Stage 2a + Stage 2b`, `Pool[BlockState]` + `Arena[u32]`):** Real `ibex-bc` modules containing `NewCell`/`LoadCell`/`StoreCell`, `NewObject`/`PutOwnBySlot`, and multi-block diamond/loop CFG joins (`needs_types == 1` on every function!) timed head-to-head against `ibex-bc::verify_module_header` + `ibex-bc::verify_function`.
- **Decision rule (not an automatic blocker):** Publish both Bucket 1 and Bucket 2 median ratios honestly in `A2_SURFACE.md`. If Bucket 2 is `<= 1.3×` Rust, proceed straight to A1; if Bucket 2 exceeds `> 1.3×` Rust, inspect the profile (per-PC `Pool` vs per-leader `Arena` vs 40B copy) and make an explicit decision on whether to switch `ibc_cfg` to `Arena[BlockState]` or defer optimization until after A1/A3!

## Exit Gate
- `parser.rs`, `parser_stmt.rs`, `verify_t1.rs`, and `domain_ops.rs` each cleanly under `1,000` lines (`npm run check` passing).
- Both Bucket 1 and Bucket 2 low-jitter median-of-5 ratios measured and recorded in `A2_SURFACE.md`.

--- END REVISED LLP 0015 + SUB-RFCS (PASS 2) ---

Report only remaining fundamental issues (at most five, most serious first). If you have no remaining fundamental concerns, say so clearly and state your verdict (ready / ready with minor fixes / not ready) and confidence (0-100).
