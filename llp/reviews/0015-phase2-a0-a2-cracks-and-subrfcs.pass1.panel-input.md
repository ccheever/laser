You are one reviewer on a panel. Do not spawn agents, clone anything, run remote commands, or edit files. Read only.

Context: We just completed Milestones A0 (live Cargo link against ibex3 `ibex-seam`) and A2 (live 3-module 147-opcode `.ibc` v2 bytecode verifier, 1,590 Beam LOC, 0/10,000 differential diffs, 0 observed traps, 50/50 Stage-1 checks deleted, 0.933x Rust latency on 10 compiled leaf modules, 255 ms cold / 5.97 ms warm Sunfish builds) under LLP 0014.

Before starting Milestones A1 (`ibex-seam` core: IBSL v1 + `is_ascii_simd` + Class-2 seam tokens) and A3 (`dispatch_arith_laser.h` static inline handlers in `dispatch.c`), we wrote an empirical post-mortem (`LLP 0015`) and four focused sub-RFCs (`LLP 0015.000`–`0015.003`) to fix the cracks A2 exposed.

Please review the full LLP 0015 + 0015.000–0015.003 bundle below, including the explicit directional forks:
- Fork 1 (0015.000): `if` statement-only vs `if` expression; keep 5-int core (`u8/i32/u32/i64/u64`) vs add `i8/u16/i16`.
- Fork 2 (0015.001): Non-trapping `Pool` access (`try_get`/`try_update -> bool` vs Tier-1 `is_live` flow refinement), plus pure `TypedIR` `on_err_drops`.
- Fork 3 (0015.002): Sunfish-cached `.pch` for `LASER_RT_H` vs compact C11 only for sub-100ms incremental `--dev` builds.
- Fork 4 (0015.003 & overall sequencing): Is this 4-RFC pre-A1 polish pass the right investment right now (vs trimming or deferring parts until after A1/A3)?

--- BEGIN LLP 0015 + SUB-RFCS ---


================ llp/0015-phase2-a0-a2-friction-and-cracks.research.md ================

<a id="llp-0015-phase2-a0-a2-friction-and-cracks"></a>

# LLP 0015: Phase 2 (A0 + A2) Empirical Post-Mortem — Friction, Cracks, and Compiler Pressure Points

**Type:** Research
**Status:** Draft
**Systems:** Language, Syntax, IR, Verification, Codegen, Sunfish, Runtime, Interop
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011, LLP 0011.000, LLP 0014, [A2_SURFACE.md](../targets/target_a2_ibc/A2_SURFACE.md). Sub-RFCs: [LLP 0015.000](0015.000-beam-systems-ergonomics-const-match-rom.rfc.md), [LLP 0015.001](0015.001-tier2-container-verification-and-checked-handles.rfc.md), [LLP 0015.002](0015.002-sunfish-certify-trace-and-incremental-latency.rfc.md), [LLP 0015.003](0015.003-compiler-modularity-and-benchmark-realism.rfc.md).

## Summary

[observed] Implementing Milestones **A0** (`8a0cf434`, live Cargo link against `ibex-seam`) and **A2** (`37a4213d`, 3-module 147-opcode `.ibc` v2 bytecode verifier `1,590` Beam LOC linked live against `ibex-bc::verify` and `ibex-compile` at `9fa85c9`) validated Laser v2's core architectural bets:
- **0/10,000** differential disagreements and **0 observed traps** against `ibex-bc::verify`.
- **50/50 checks deleted** (`0 LASER_TRAP_*` call sites) in Stage 1 (`ibc_header.c`); **119 checks deleted** across all 3 modules.
- **0 memory leaks / 0 UB** under Clang ASan+UBSan exercising Tier-2 `Arena[T]`, `Pool[T]`, `Handle[T]`, and elaborated `IrStmt::DropLocal` on both `ok` and late `fail` paths.
- **`0.933×` Rust latency** (`12.56 ms` vs `13.46 ms` across `2,000 × 10` real compiled `.ibc` modules; Stage 1: `0.845×`), **`255 ms`** cold parallel `-O3` build (`99 ms` `--dev`), **`5.97 ms`** warm 100% CAS hit, and **100% early cutoff** (`2/3 CAS hits`) on private edits to `ibc_cfg.lsr`.

[observed] At the same time, writing Laser's first real multi-module, 1,590-line systems component exposed **six concrete, measurable friction points and compiler cracks** that toy Phase-1 benchmarks (`slab_scan.lsr`, `http_head.lsr`) never triggered. Fixing them systematically *before* Milestones **A1** (`ibex-seam` core) and **A3** (`dispatch_arith_laser.h`) avoids baking workarounds into every subsequent target.

---

## 1. Observed Friction & Cracks (Evidence Inventory)

### Crack 1 — Beam Systems-Code Ergonomics & Duplicate ROM Tables (`Language` / `Syntax` / `Codegen`)
[observed] Direct static inspection of `targets/target_a2_ibc/laser/*.lsr` (`1,590` lines total):
- **38 raw decimal magic constants** (`4294967295`, `2147483648`, `18446744073709551615`, `8388607`, `65520`, `4194303`, `16383`) because Beam currently has **no top-level `const NAME: Ty = <expr>` declarations**!
- **Two duplicated 4,099-byte escaped byte-string literals (`b"\x32\x00..."`)** embedded inside *two separate function bodies* in `ibc_decode.lsr` (`lookup_opcode_desc` and `verify_function_stage2a`) because Beam lacks module-level `const` / ROM byte-table items (`const OPCODE_ROM: Slice[u8] = b"..."` or `const OPCODE_DESC: FixedArray[u32, 256]`).
- **16 `else if` dispatch chains** (`11` in `ibc_cfg.lsr`, `5` in `ibc_decode.lsr`) because `match` only supports algebraic `sum` variants, not integer/byte literals (`match op { 0x54 => ..., _ => ... }`) — hurting both readability and Clang jump-table codegen!
- **2 XOR-all-ones workarounds (`b ^ 18446744073709551615`)** in `ibc_cfg.lsr` because Beam lacks unary bitwise NOT (`~`).
- **78 explicit cast calls (`as_u32`, `as_u64`, `as_i64`, `sext_i8_i32`)** and no `if`/`else` value expression (`let stride = if wide { 4 } else { 2 }` failed parsing with 573 cascading errors!).
- **Impact on A1 & A3:** A1 (`IBSL v1` flags, headers, `SLAB_MAGIC`, `SLAB_DIR_ENTRY_BYTES`, `DEFAULT_DECODE_BUDGET_BYTES`) and A3 (arithmetic opcode dispatch + NaN-boxing bitmasks) will be dominated by named bitmask constants, `~`, and integer `match`/`switch`.

### Crack 2 — Residual `LASER_TRAP_BOUNDS` Sites on Tier-2 `Arena` & `Pool` (`Verification` / `IR` / `Runtime`)
[observed] While Stage 1 (`ibc_header.c`) reached **0 `LASER_TRAP_*` call sites**, inspecting generated C for Stage 2a and Stage 2b revealed **12 remaining `LASER_TRAP_BOUNDS` sites**:
- **`ibc_decode.c` (4 sites):** ALL 4 are `Arena.get` calls (`jumps.get(ji)`, `pc_valid.get(tgt)`, `pc_valid.get(try_start)`, `pc_valid.get(handler_pc)`) even though EVERY ONE is immediately preceded by an explicit user guard (`while ji < jumps.len`, `if tgt >= pc_valid.len { fail ... }`, `if (try_start >= pc_valid.len) || (handler_pc >= pc_valid.len) { fail ... }`)!
  - Root cause #1: `verify_t1.rs` failed to seed `0 <= container.len <= i32::MAX` for `in Arena[T]` parameters (`verify_func_exc_handlers`) and lost the `while ji < jumps.len` bound because `ji` had a widening havoc or `jumps.len` wasn't known `>= 0` after the earlier `while` loop pushed into `jumps`!
- **`ibc_cfg.c` (8 sites):** 2 are `Arena[Handle[BlockState]].get` sites (`pc_handles.get(jmp_tgt)` / `pc_handles.get(next_pc)`) immediately preceded by `if jmp_tgt >= pc_handles.len { fail ... }`, and **6 are `Pool[BlockState].get` / `Pool[BlockState].update` sites** (`if (_pg == NULL) return LASER_TRAP_BOUNDS;`).
  - Root cause #2: `Pool.get(h)` and `Pool.update(h, v)` currently expose **only trapping semantics** — there is no non-trapping `Pool.try_get` / `with_live` / `fail`-returning handle lookup, so any function using `Pool[T]` CANNOT achieve zero `LASER_TRAP_*` sites even when every stale handle should return a domain error!
- **Also caught during A2 (`drops.rs`):** `DropLocal` originally ran *before* evaluating `return insts.len | ...`, zeroing `insts.len` before returning it! Fixed in `37a4213d` by hoisting return expressions mentioning live affine locals into a temp `Let` before `DropLocal`, but **early `fail` / `Call` propagation cleanup in `emit.rs` still calls `emit_live_container_cleanup`** (an ad-hoc C-emitter fallback rather than pure `TypedIR`-level cleanup!).

### Crack 3 — Sunfish Trace Soundness & Incremental `--dev` Latency (`Sunfish` / `CLI`)
[observed] Two real issues in `crates/laser-sunfish/src/lib.rs`:
1. **Unverified-trace bypass risk:** In `37a4213d`, `SunfishCache::build_module_object` was upgraded to check the CAS trace keyed on `pre_ir_hash` *before* calling `verify_module(module)`, cutting 3-module warm builds from `34 ms` to **`5.97 ms`**. However, the trace file currently records only `obj_hash:elided:emitted` — it does **not** record whether `certify:` / `verify_module` passed (`verified_ok`, `residual_count`) nor reject builds when `certify: bounds_eliminated, no_trap` has residuals!
2. **Incremental `--dev` latency (`108.06 ms` vs `< 100 ms` target):** On a private edit to `ibc_cfg.lsr`, `ibc_header` and `ibc_decode` hit CAS in `~5 ms`, while recompiling the 1,480-line `ibc_cfg.c` (which prepends the entire 442-line `LASER_RT_H` + `#include <stdlib.h> <string.h> ...` on every invocation) through a cold Clang `-O0` subprocess took `~102 ms`.
3. **Cache invalidation on compiler/runtime header changes:** `SunfishCache.compiler_ver` is still hardcoded to `"laserc-v2-p1"`. When we modified `LASER_RT_H` (`rt_h.rs`) and `emit.rs` during A2 tuning, stale `.o` files compiled against the *old* `LaserArena` struct layout (different `sizeof(LaserArena)`!) were served as **CAS hits** because `compiler_ver` didn't hash `LASER_RT_H` or emitter version! That is a **silent ABI-corruption hazard** during compiler development!

### Crack 4 — Compiler Source Modularity & Benchmark Realism (`Architecture` / `Testing`)
[observed] Two structural debts accumulated during Phase 1 + A0/A2:
1. **File-cap pressure (`rules/RULES.md` 1,500-line hard cap):**
   - `crates/laser-syntax/src/parser.rs`: **`1,488 / 1,500` lines** (12 lines of headroom!).
   - `crates/laser-verify/src/verify_t1.rs`: **`1,424 / 1,500` lines** (76 lines of headroom!).
   - `crates/laser-ir/src/laws.rs`: **`1,325 / 1,500` lines**.
   - `crates/laser-ir/src/elaborate.rs`: **`1,256 / 1,500` lines**.
   - Any new syntax (`const`, int `match`, `~`, `v128`) or verifier improvement will immediately breach the cap unless we split cleanly first.
2. **Benchmark blind spot & jitter in A2:**
   - The 10-snippet real compiled corpus in `targets/target_a2_ibc/src/lib.rs` exercised pure leaf functions (`needs_types == 0`), meaning the **`0.933×` Rust latency number did NOT stress Stage 2b's `Pool[BlockState]` + `Arena[u32]` CFG worklist path** under timing! (Stage 2b was exercised in parity tests and ASan/UBSan, not in the timed benchmark.)
   - 5 consecutive runs showed `0.828× – 1.141×` variance because total runtime per run was only `~13 ms` (susceptible to OS scheduler/frequency scaling noise).
   - Also: `verify_ibc_module_full` re-ran `verify_function_stage2b` with a `40-byte` `BlockState` copied by value on every `states.get(h)` / `states.update(h, ...)`, which we have never timed against `ibex-bc`'s real closure/cell Pass 4 (`verify_types.rs`).

---

## 2. Proposed Sub-RFC Breakdown (Panel Review Scope)

To address all four crack families cleanly without scope creep before Milestones **A1** and **A3**, we split the design into four focused sub-RFCs:

| Sub-RFC | Scope | Cracks Addressed |
|---|---|---|
| **[LLP 0015.000](0015.000-beam-systems-ergonomics-const-match-rom.rfc.md)** | Top-level `const` scalars & ROM byte/int tables, integer `match` → C `switch`, unary `~`, and minimal `if`/`else` expression decision (or explicit rejection). | Crack 1 |
| **[LLP 0015.001](0015.001-tier2-container-verification-and-checked-handles.rfc.md)** | Tier-1 `Arena.len` propagation (eliminating the 6 spurious `Arena` `LASER_TRAP_BOUNDS` sites in A2), non-trapping `Pool` handle access (`try_get`/`if_live`), and removing ad-hoc C-emitter `emit_live_container_cleanup` in favor of pure `TypedIR` `DropLocal` on `try`-call error edges. | Crack 2 |
| **[LLP 0015.002](0015.002-sunfish-certify-trace-and-incremental-latency.rfc.md)** | Auto-keyed Sunfish `compiler_ver` hashing `LASER_RT_H` + emitter ABI (closing the silent stale-`.o` ABI bug!), `certify:` gate enforcement in Sunfish traces, and pulling incremental `--dev` Clang compiles reliably under `< 100 ms`. | Crack 3 |
| **[LLP 0015.003](0015.003-compiler-modularity-and-benchmark-realism.rfc.md)** | Clean structural split of `parser.rs`, `verify_t1.rs`, `laws.rs` (well under 1,000 lines each), plus a real `Pool`-exercising Stage 2b closure/cell benchmark (longer warmup/duration for low jitter) before declaring A2 + 2.1 closed and starting A1. | Crack 4 |


================ llp/0015.000-beam-systems-ergonomics-const-match-rom.rfc.md ================

<a id="llp-0015-000-beam-systems-ergonomics-const-match-rom"></a>

# LLP 0015.000: Beam Systems Ergonomics — Top-Level `const`, ROM Byte Tables, Integer `match`, and Bitwise `~`

**Type:** RFC
**Status:** Draft
**Systems:** Language, Syntax, IR, Pilot, Codegen, Sunfish
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011.000, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md).

## Problem Statement

[observed] Target A2 (`1,590` Beam LOC) revealed severe readability and codegen friction when writing real binary-protocol and VM code in Beam (`LLP 0015 §1 Crack 1`):
- **38 raw decimal magic constants** (`4294967295`, `2147483648`, `18446744073709551615`, `8388607`) because Beam lacks top-level `const`.
- **Two duplicated 4,099-byte escaped byte-string literals** inside functions in `ibc_decode.lsr` because Beam lacks module-level `const` ROM slices/tables.
- **16 `else if` dispatch chains** because `match` only accepts algebraic `sum` variants, not integer/byte literals.
- **XOR-all-ones bitmask workarounds** (`b ^ 18446744073709551615`) because Beam lacks unary bitwise NOT (`~`).

Milestones **A1** (`IBSL v1` flags & headers) and **A3** (arithmetic opcode handlers & NaN-boxing bitmasks) hit these exact four pain points even harder.

---

## Proposal (Strictly Minimal, LL(1), Zero Keyword Bloat Where Possible)

### 1. Top-Level `const` Declarations (Scalars + Immutable ROM Byte Slices)
Add one top-level item form (`pub const NAME: Ty = <const_expr>` and private `const NAME: Ty = <const_expr>`), supporting:
- **Scalar integer/bool/byte constants** with simple constant folding (`0xFFFF_FFFF`, `1 << 3`, `0x0F`, `~0x0F`, `A | B`).
- **Immutable ROM byte slices:** `const OPCODE_ROM: Slice[u8] = b"..."` (emitted ONCE per module as `static const uint8_t laser_const_OPCODE_ROM[...] = {...};` and usable directly as `Slice[u8]` with known constant length `OPCODE_ROM.len` seeded into Tier-1 Octagons!).
- **Cross-module `.lsri` export:** `pub const` values are serialized into `ModuleInterface` and imported via `use mod.{CONST_NAME}` (and included in Sunfish's `.lsri` hash so changing a `pub const` invalidates dependents, while changing a private `const` preserves early cutoff!).
- **Keyword impact:** Adds `const` (31st keyword — or contextual top-level keyword if preferred; adding `const` to `TokenKind` is unambiguous in LL(1) and matches `LLP 0011.000` / Rust / Zig / Go).
- **Non-goal (explicit):** Do **NOT** build a general Turing-complete `comptime` interpreter or generic array-comprehension evaluator here; restrict `const` initializers to literals, unary/binary scalar constant expressions over prior `const`s, and byte-string ROM literals!

### 2. Integer `match` Statements → C11 `switch`
Extend the existing `match expr { ... }` statement (zero new keywords!) to accept integer/byte scrutinees (`u8`, `u32`, `i32`, `u64`, `i64`):
- Arm patterns: single integer literal (`0x54 => { ... }`), multi-value `|` pattern (`0x40 | 0x41 | 0x4D | 0x86 => { ... }`), named `const` identifier (`OP_ADD => { ... }`), and mandatory exhaustive wildcard `_ => { ... }`.
- **ANF / `TypedIR`:** Add `IrStmt::SwitchInt { scrutinee, arms: Vec<IrIntArm>, default: Vec<IrStmt>, span }` (separate from `IrStmt::Match` on `SumId` so Tier-0, Tier-1, Pilot, and C emitter stay crystal clear).
- **Tier-1 Octagons:** Inside each `case c:` arm, assume `scrutinee == c`; inside `default:`, assume `scrutinee != c` for single-valued cases when useful.
- **C11 lowering:** Direct ISO C11 `switch (sc) { case ...: ... break; default: ... }` so Clang emits jump tables cleanly in A2 and A3!

### 3. Unary Bitwise NOT (`~`)
Add `TokenKind::Tilde` (`~`) and `UnaryOp::BitNot` on integer types (`u8`, `u32`, `i32`, `u64`, `i64`, `usize`):
- Lowered in C11 with explicit width cast (`(uint32_t)(~(uint32_t)(x))`, `(uint64_t)(~(uint64_t)(x))`, `(uint8_t)(~(uint8_t)(x))`) to avoid C integer-promotion surprises!
- Evaluated identically in `laser-pilot` (masked to the type's exact bit width) and verified by 3-arm parity!

### 4. Directional Fork for the Panel: `if` Value Expressions & Small Int Types (`u16`/`i16`/`i8`)
- **Fork A (`if cond { a } else { b }` expression vs. statement-only):**
  - *Option A1 (Recommended):* Keep `if` **statement-only** in Phase 2 (zero expression-vs-statement grammar ambiguity in LL(1) Beam; avoids needing expression-level `DropLocal` or block-tail typing!).
  - *Option A2:* Add ternary/block `if` expression (`let x = if c { a } else { b }`) restricted to pure expressions only.
- **Fork B (Keep `u8`/`i32`/`u32`/`i64`/`u64` vs. add `i8`/`u16`/`i16`):**
  - *Option B1 (Recommended):* Keep the compact 5-integer core (`u8`, `i32`, `u32`, `i64`, `u64`) for Phase 2 — widening `read_u16_le -> u32` and `read_i16_le -> i32` avoids integer-promotion boilerplate across arithmetic and keeps `laser-verify` / `laser-emit-c` / `laser-pilot` small. Revisit `u16`/`i16` only if A1/A3 `repr_c` structs genuinely require 16-bit struct fields (note: `IBSL v1` fields are all 4B/8B/1B; `ibex-bc` header is parsed via `read_u16_le`, not C struct overlay!).

## Exit Gate
- Refactor `ibc_header.lsr`, `ibc_decode.lsr`, and `ibc_cfg.lsr` to use `const`, single shared `OPCODE_ROM`, integer `match`, and `~`:
  - **0 raw magic constants** (38 → 0), **0 duplicated ROM literals** (2 → 0), **0 XOR-all-ones workarounds** (2 → 0), and all opcode/operand dispatch chains converted to `match` → C `switch`.
  - 3-arm parity (`-O3 == ASan/UBSan == Pilot`) + Target A2 10,000-case differential oracle green.


================ llp/0015.001-tier2-container-verification-and-checked-handles.rfc.md ================

<a id="llp-0015-001-tier2-container-verification-and-checked-handles"></a>

# LLP 0015.001: Tier-2 Container Verification, Non-Trapping `Pool` Access, and Pure `TypedIR` Cleanup

**Type:** RFC
**Status:** Draft
**Systems:** IR, Verification, Pilot, Codegen, Runtime
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011.000, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md).

## Problem Statement

[observed] Target A2 exposed three concrete gaps in how Tier-2 containers (`Arena[T]` and `Pool[T]`) interact with Tier-1 verification and `TypedIR` RAII cleanup (`LLP 0015 §1 Crack 2`):
1. **6 spurious `LASER_TRAP_BOUNDS` sites on `Arena.get`** in `ibc_decode.c` (4 sites) and `ibc_cfg.c` (2 sites), even though *every single one* was explicitly guarded right above it (`while ji < jumps.len`, `if tgt >= pc_valid.len { fail ... }`, `if jmp_tgt >= pc_handles.len { fail ... }`)!
2. **6 unavoidable `LASER_TRAP_BOUNDS` sites on `Pool.get` / `Pool.update`** in `ibc_cfg.c` because `Pool[T]` only exposes trapping `.get(h)` / `.update(h, v)` — there is no non-trapping handle lookup or conditional liveness proof, making it *impossible* to write a `Pool`-using function with 0 `LASER_TRAP_*` sites!
3. **Ad-hoc C-emitter cleanup fallback:** While `drops.rs` inserts explicit `IrStmt::DropLocal` before `return`, `fail`, `break`, `continue`, and branch joins, `crates/laser-emit-c/src/emit.rs` still synthesizes `emit_live_container_cleanup(f)` on non-`LASER_OK` `IrStmt::Call` propagation (`if (_st != LASER_OK) { laser_arena_drop(...); return _st; }`). That violates `LLP 0014 §1.1`'s core rule that **all cleanup lives explicitly in `TypedIR`** so Pilot, Sunfish hashes, and future lift-back checkers observe the exact same drops!

---

## Proposal

### 1. Fix Tier-1 `ContainerLen` Seeding & Preservation (Delete All 6 Spurious `Arena` Traps!)
In `crates/laser-verify/src/verify_t1.rs`:
- **Seed `0 <= len <= i32::MAX` for ALL `in`/`inout` `Arena`/`Pool` parameters** at function entry (matching `Slice`/`SlabView` parameters, which fixes `verify_func_exc_handlers(in pc_valid: Arena[u8])` immediately!).
- **Seed `0 <= local.len <= i32::MAX` after `ArenaPush` / `PoolInsert` / `While` havoc:** Right now `collect_modified_vars` havocs `arena.len` on a loop that pushes, and `reseed_var_type_bounds` only re-seeds `vmap.local_var`, NOT `vmap.len_var`! Re-seeding `vmap.len_var` to `[0, i32::MAX]` after any forget/havoc restores `0 <= arena.len` and allows `while ji < jumps.len` + `if tgt >= pc_valid.len { fail ... }` to discharge 100% of `Arena.get` checks!
- **Result on A2:** All 4 `LASER_TRAP_BOUNDS` sites in `ibc_decode.c` drop to **0**, and the 2 `Arena` trap sites in `ibc_cfg.c` drop to **0**!

### 2. Non-Trapping `Pool` Handle Access (Zero `LASER_TRAP_*` for `Pool` Code!)
Instead of forcing every `Pool[T]` consumer to emit `LASER_TRAP_BOUNDS`:
- **Fork for the Panel — Non-trapping `Pool` API shape:**
  - *Option A (Recommended — Explicit `try` / `fail`-friendly `Pool` ops or `is_live` flow-refinement):*
    Provide explicit checked methods on `Pool[T]` returning a status/bool or out-param, OR a `with_pool_get` / `try_get` form, e.g.:
    - `pool.try_get(h, out dst) -> bool` (writes `dst` and returns `true` iff `h` is live; returns `false` with zero trap if stale!)
    - `pool.try_update(h, val) -> bool` (updates slot and returns `true` iff `h` is live; returns `false` with zero trap if stale!)
    - Keep trapping `pool.get(h)` / `pool.update(h, val)` ONLY for non-`no_trap` code (or delete trapping forms once `try_get`/`try_update` exist).
  - *Option B (Type-state / Octagon handle-liveness tracking):* Track `live_handles: Set[(PoolId, HandleId)]` in Tier-1 so `if pool.is_live(h) { pool.get(h) }` elides the trap check statically without changing the `pool.get(h)` call syntax (invalidated on any `pool.remove(...)`).
  - *Note:* Option A (`try_get` / `try_update -> bool`) works universally even when handles are stored inside an `Arena[Handle[T]]` (like `pc_handles.get(jmp_tgt)` in `ibc_cfg.lsr`!), whereas Option B only tracks bare local handle variables unless alias tracking is added. Option A is strictly more general and 100% honest about the dynamic generation check!

### 3. Eliminate Ad-Hoc `emit_live_container_cleanup` — Pure `TypedIR` `on_err_drops`
In `crates/laser-ir/src/ir.rs` & `drops.rs`:
- Attach `on_err_drops: Vec<LocalId>` directly to `IrStmt::Call` and `IrStmt::BuiltinCall` (populated by `drops.rs` with the exact currently-live `AffineRaii` locals in reverse lexical order whenever `is_try == true` or the callee can fail/trap!).
- Remove `CEmitter::emit_live_container_cleanup` completely from `crates/laser-emit-c/src/emit.rs` — C emission simply iterates `on_err_drops`, and `laser-pilot` executes the exact same `on_err_drops` before propagating `Flow::Fail`!
- **Invariant restored:** Zero hidden cleanup logic in C codegen; `TypedIR` is once again the single authoritative source of every drop (fixing a subtle double-drop/uninitialized-drop hazard if a function has multiple sequentially-scoped arenas!).

## Exit Gate
- `ibc_header.c` AND `ibc_decode.c` AND `ibc_cfg.c` all reach **0 `LASER_TRAP_*` call sites** in their generated function bodies (verified by automated binary/C grep test in CI)!
- `CEmitter::emit_live_container_cleanup` deleted; `TypedIR` `on_err_drops` verified under Pilot + ASan/UBSan on early-failing multi-arena functions!


================ llp/0015.002-sunfish-certify-trace-and-incremental-latency.rfc.md ================

<a id="llp-0015-002-sunfish-certify-trace-and-incremental-latency"></a>

# LLP 0015.002: Sunfish ABI-Keyed Cache Soundness, `certify:` Trace Ratchet, and Sub-100ms Incremental `--dev` Builds

**Type:** RFC
**Status:** Draft
**Systems:** Sunfish, CLI, Codegen, Verification
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011.000, LLP 0013.005, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md).

## Problem Statement

[observed] Target A2 exposed three concrete issues in `crates/laser-sunfish/src/lib.rs` (`LLP 0015 §1 Crack 3`):
1. **Silent ABI-corruption hazard on compiler/runtime edits:** `SunfishCache.compiler_ver` is hardcoded to `"laserc-v2-p1"`. During A2 tuning, changing `LaserArena`'s struct layout in `rt_h.rs` (adding the 1 KiB SBO `inline_buf`) and changing `const T *` large-record ABI in `ffi.rs` caused Sunfish to serve **stale `.o` files compiled against the old ABI** as CAS hits!
2. **`certify:` gate bypass on warm `build`:** Because `37a4213d` moved the CAS trace lookup *before* `verify_module(module)` (cutting warm 3-module builds from `34 ms` → `5.97 ms`), the trace only stores `obj_hash:elided:emitted`. It does NOT persist `certify_ok` / `residual_count`, nor enforce declared `certify: bounds_eliminated, no_trap` gates during `laser build`.
3. **Incremental `--dev` build latency (`108.06 ms` vs `< 100 ms` target):** On a 1-line private edit to `ibc_cfg.lsr`, `ibc_header` and `ibc_decode` hit CAS in `~5 ms`, while invoking cold `clang -O0` on `ibc_cfg.c` (which re-parses the full 442-line `LASER_RT_H` + libc `<stdlib.h>`/`<string.h>` headers every time) takes `~102 ms`.

---

## Proposal

### 1. Content-Addressed Compiler Fingerprint (`compiler_ver` Derived Automatically!)
Replace the hardcoded `"laserc-v2-p1"` string with a **content-addressed fingerprint** computed automatically at startup in `SunfishCache::open_at`:
- Hash `BLAKE3(LASER_RT_H || EMITTER_ABI_REV || clang_version_line)` (where `EMITTER_ABI_REV` is bumped whenever `emit.rs`/`ffi.rs` calling convention changes, and `LASER_RT_H` is hashed verbatim so ANY struct or helper change in `rt_h.rs` automatically busts stale `.o` cache entries!).
- Also include `target_triple` / `clang --version` first line so upgrading Clang or switching machines never reuses incompatible `.o` blobs!

### 2. Persist Verification & `certify:` Results in Constructive Traces
Extend the Sunfish constructive trace payload from `obj_hash:elided:emitted` to a versioned single-line record:
`v3:<obj_hash>:<elided>:<emitted>:<verified_fns>:<total_fns>:<residuals>:<certify_ok>`
- On cache miss: run `verify_module(module)`; check every function's declared `certify:` flags (`bounds_eliminated` / `no_trap` fail the build if `residuals > 0`, unless `--allow-residuals` is passed during exploratory `--dev` edits); write `certify_ok` into the trace.
- On cache hit: read `certify_ok` from the trace in O(1) — **never** skipping a failed `certify:` obligation while keeping warm 3-module builds at **`~6 ms`**!

### 3. Pull Incremental `--dev` Latency Below `< 100 ms` (Two Simple Levers, Zero New Deps)
Measure and adopt the simplest lever that brings single-module incremental `--dev` edits on `ibc_cfg.lsr` cleanly under `< 70 ms`:
- **Lever A (Cached Precompiled Header `laser_rt.h.pch` in Sunfish CAS!):** Compile `LASER_RT_H` **once** per `(compiler_fingerprint, opt_flag, sanitize)` into `$LASER_CACHE_DIR/blobs/core/<pch_hash>.pch` via `clang -x c-header -std=c11 ...`, and pass `-include-pch <pch_path>` when compiling module `.c` bodies (emitting only the module body without prepending 442 lines of `LASER_RT_H` + system headers on every `-O0` build!). Portable `--emit-abi` still writes self-contained `.c` files including `laser_rt.h`!
- **Lever B (Compact C11 emission):** Emitting `switch` for integer `match` (`LLP 0015.000`) and skipping redundant double-parentheses trims Clang parse/AST work further.
- **Directional Fork for the Panel:** Is a Sunfish-cached `.pch` worth the ~40 LOC of cache logic (keeps C11 clean, zero external deps, accelerates *every* future module including A1/A3/Target B), OR is `108 ms` already close enough that we should only take Lever B (compact C11) and defer PCH until modules grow larger?

## Exit Gate
- Unit test proving modifying a byte of `LASER_RT_H` (simulated fingerprint) causes **0 stale CAS hits**.
- Unit test proving a function with `certify: no_trap` and an unproved residual fails `laser build` on BOTH cold and warm runs.
- Incremental `--dev` private edit to `ibc_cfg.lsr`: **`< 80 ms`** with 2/3 Sunfish CAS hits (`100%` early cutoff on `ibc_header.o` & `ibc_decode.o`).


================ llp/0015.003-compiler-modularity-and-benchmark-realism.rfc.md ================

<a id="llp-0015-003-compiler-modularity-and-benchmark-realism"></a>

# LLP 0015.003: Compiler Source Modularity (File-Cap Headroom) & Realistic Tier-2 `Pool` Benchmark Gate

**Type:** RFC
**Status:** Draft
**Systems:** Compiler, Syntax, Verification, Runtime, Testing
**Author:** Antigravity, requested by ccheever
**Date:** 2026-12-11
**Related:** LLP 0011.000, LLP 0014, [LLP 0015](0015-phase2-a0-a2-friction-and-cracks.research.md), [rules/RULES.md](../rules/RULES.md).

## Problem Statement

[observed] Two engineering debts surfaced at the end of Milestone A2 (`LLP 0015 §1 Crack 4`):
1. **Hard 1,500-line file cap exhaustion (`rules/RULES.md`):**
   - `crates/laser-syntax/src/parser.rs` is **`1,488 / 1,500` lines** (only 12 lines left!).
   - `crates/laser-verify/src/verify_t1.rs` is **`1,424 / 1,500` lines** (76 lines left!).
   - `crates/laser-ir/src/laws.rs` is **`1,325 / 1,500` lines**.
   - `crates/laser-ir/src/elaborate.rs` is **`1,256 / 1,500` lines**.
   Implementing `LLP 0015.000–0015.001`, A1 (`v128` SIMD + Class 2 typestate FFI), and A3 (`static inline` dispatch header emitter) on top of these files will repeatedly collide with `caps` unless we split them cleanly along natural module boundaries now.
2. **A2 timing benchmark blind spot & noise:**
   - The 10-snippet `ibex-compile` corpus used in `a2_runtime_benchmark_laser_vs_rust_on_real_compiled_corpus` consisted entirely of leaf functions (`needs_types == 0`), so the **`0.933×` Rust latency** benchmark measured Stage 1 + Stage 2a (`Arena`), **NOT Stage 2b (`Pool[BlockState]` + `Arena[u32]` CFG worklist)**!
   - At `~13 ms` per trial, 5 consecutive trials showed `0.828× – 1.141×` scheduler jitter.

---

## Proposal

### 1. Clean One-Time Structural Split (All Compiler Source Files `< 950` Lines)
Split four oversized files cleanly along cohesive responsibilities (zero behavioral change, verified by existing test suite):
- `crates/laser-syntax/src/parser.rs` (`1,488` LOC) → `parser.rs` (items, declarations, types, ~700 LOC) + `parser_stmt.rs` (statements, expressions, literals, ~800 LOC).
- `crates/laser-verify/src/verify_t1.rs` (`1,424` LOC) → `verify_t1.rs` (abstract execution & check deletion, ~850 LOC) + `domain_ops.rs` (`VarMap`, `assume_cond`, `assume_le`, `eval_interval`, `eval_linear_form`, ~550 LOC).
- `crates/laser-ir/src/laws.rs` (`1,325` LOC) → `laws.rs` (Laws 1–6 ownership & lock checker, ~950 LOC) + `bms_lint.rs` (Bradley–Manna–Sipma `forall` decidability linter, ~350 LOC).
- `crates/laser-ir/src/elaborate.rs` (`1,256` LOC) → keep under ~1,000 LOC by moving `const` & type resolution into `elaborate_types.rs` when implementing `LLP 0015.000`.

### 2. Honest Two-Bucket A2 Benchmark (Leaf Corpus + `Pool`-Heavy Closure/Cell Corpus!)
Upgrade `targets/target_a2_ibc/src/lib.rs` to report **two explicit, low-jitter (`>= 100 ms` per timed bucket, median of 5 runs) benchmarks** against real `ibex-bc::verify`:
1. **Bucket 1 — Leaf / Structural Corpus (`Stage 1 + Stage 2a`, `Arena`):** The 10 real `ibex-compile` modules run for `15,000` iterations (`~100 ms` per side) so OS scheduler noise drops below `±3%`.
2. **Bucket 2 — Heap-Operand / CFG Lattice Corpus (`Stage 1 + Stage 2a + Stage 2b`, `Pool[BlockState]` + `Arena[u32]` worklist!):** A dedicated corpus of real `ibex-bc` modules containing `NewCell` / `LoadCell` / `StoreCell`, `NewObject` / `PutOwnBySlot`, and multi-block diamond/loop CFG joins (`needs_types == 1` on EVERY function in the bucket!), timed head-to-head against `ibex-bc::verify_module_header` + `ibex-bc::verify_function` (which executes Rust's `verify_types.rs` Pass 4 `RegState` + `VecDeque` worklist!).
   - **Honest stop/pivot check:** If Bucket 2 (the `Pool`-heavy Stage 2b path!) lags Rust `verify_types.rs` by `> 1.3×`, diagnose whether `Pool` per-PC allocation (vs. Rust's per-leader allocation) or value-copied 40B `BlockState` is the culprit — and fix it *before* declaring A2 closed and starting A1!

## Exit Gate
- Every hand-written `.rs` file in `crates/` is **`<= 1,000` lines** (`>= 500` lines headroom below the `1,500`-line `caps` limit).
- Both Bucket 1 (leaf) AND Bucket 2 (`Pool`-heavy Stage 2b CFG lattice) report median-of-5 ratios against `ibex-bc::verify`, with both **`<= 1.0×` Rust** (or an explicit documented architectural fix before A1).

--- END LLP 0015 + SUB-RFCS ---

Report only fundamental issues: wrong problem, wrong approach, a load-bearing assumption that does not hold, a materially simpler design, a constraint that breaks it. At most five, most serious first. For each: the issue, why it is fundamental, and what you would do instead.

Also state your clear recommendation and confidence (0-100) on Forks 1-4 and whether the revised pass is ready to implement (ready / ready with minor fixes / not ready).

Do not report nitpicks, naming, edge cases, or details that implementation will surface. If you have no fundamental concerns, say so — that is a useful answer.
