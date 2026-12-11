# Target A2 Comparison Surface (`A2_SURFACE.md`)

**Milestone:** LLP 0014 §2 — Milestone A2 (`ibex-bc` `.ibc` v2 Bytecode Verifier, Tier-2 Container & Arena/Pool Prove-It)

## Exact Enumerated Verification Surface

Laser A2 (`laser/ibc_header.lsr` + `laser/ibc_decode.lsr` + `laser/ibc_cfg.lsr`) implements and differential-tests against real `ibex-bc::verify` (`9fa85c9`) across three stages:

1. **Stage 1 (`ibc_header.lsr`) — Full `.ibc` v2 Header & Section Verifier:**
   - `IBC_MAGIC` (`"IBC0"`), `IBC_VERSION == 2`, `HEADER_SIZE == 68`, known flags mask (`0x000F`).
   - `num_functions > 0`, `entry_func < num_functions`, `num_consts / num_obj_tmpls / num_arr_tmpls <= 65536`.
   - Compact strings section (`verify_strings_section`: overflow table, small/overflow offsets, UTF-16 even-byte alignment).
   - Overflow-safe `consts` (`stride = 8`) and `code` (`stride = 1`) range checks.
   - Sparse varint exception table (`verify_exc_section`: strictly ascending `func_id`, ULEB128 handler streams, total count match).
   - Compact 12-byte + 28-byte overflow function metadata table (`verify_funcs_section` + optional `IBC_FLAG_FUNC_PACKAGES`).
   - Optional debug section (`verify_debug_section`: monotonic per-function offsets, `IBC_FLAG_DEBUG_FUNC_FILE`).
   - *Excluded from Stage 1 surface (explicitly tracked by staged oracle):* `IBC_FLAG_CAP_MANIFEST` (`flag & 4`) UTF-8 manifest validation, and SLP object/array literal template decoding (`num_obj_tmpls > 0` / `num_arr_tmpls > 0` internal SLP bytecode checks).

2. **Stage 2a (`ibc_decode.lsr`) — Full 147-Opcode Variable-Width Structural Verifier:**
   - **100% of all 147 IBC v2 opcodes (`0x00..=0xA2`)** packed into a single 1,024-byte ROM descriptor table (`lookup_opcode_desc`).
   - Full `FunctionMeta` validation (`name_str`, `package_str`, `1 <= num_regs <= 256`, `num_params <= num_regs`, `num_upvalues <= 255`, entry `num_upvalues == 0`, non-empty `code_len`).
   - Linear sweep decoding into Tier-2 `Arena[InstrMeta]`, `Arena[u32]` (`pc_to_idx`), and `Arena[JumpFixup]` — all auto-dropped on every `ok` and `fail` path via explicit `TypedIR` `DropLocal`.
   - Every register operand (`< num_regs`), `Call`/`Construct` window (`base + 2 + argc <= num_regs`), `CallBuiltin` window (`base + argc <= num_regs`), exact 35-entry `(bid, argc)` `CallBuiltin` allowlist, `Const`/`Str`/`Atom`/`ObjTmpl`/`ArrTmpl`/`Func`/`Ic`/`Upval` bounds, `NewClosure*` upvalue-count validation, fused immediate checks (`GetUpvals`, `JTypeOf*`, `ThrowError*`, `IterClose`, `DefineOwn`).
   - Function terminator check (`Ret`, `RetUndef`, `Throw`, `ThrowError*`, `Jmp`, `Jmp8`, `Jmp32`).
   - Pass 2 jump-target instruction-boundary check (`Rel8`/`Rel16`/`Rel32`).
   - Pass 3 per-function exception handler `(try_start, try_end, handler_pc, exc_reg)` boundary & bounds checks.

3. **Stage 2b (`ibc_cfg.lsr`) — Tier-2 `Pool[BlockState]` + `Arena[u32]` Worklist CFG & Register-Type Lattice:**
   - Allocates one `BlockState` per bytecode offset in Tier-2 generational `Pool[BlockState]`, maps `pc -> Handle[BlockState]` in `Arena[Handle[BlockState]]`, and runs a monotone fixpoint over `Arena[u32]` worklist.
   - Enforces `Cell` (`LoadCell`/`StoreCell`/`NewCell`, zero cell escape on `Ret`/`Throw`/general ops, `Cell ⊔ non-Cell = Conflict`), `Object` (`PutOwnBySlot`), and `Closure` (`SetClosureUpval`) invariants across CFG joins.
   - *Excluded from Stage 2b inter-procedural upvalue surface (tracked by staged oracle):* cross-function closure `UpvalDemands` fixpoint (`num_upvalues > 0` / `NewClosure` targeting closures with `num_upvalues > 0`), `HostCapResolve` (`bid == 405`) const-string checks, and functions with `num_regs > 64`.

## Classified Residual Check Ledger & Measured Benchmarks (Updated Post-LLP 0015 Step 1)

- **Stage 1 (`ibc_header.lsr`):** **50/50 checks deleted by Tier-1 Octagons (`0 LASER_TRAP_*` call sites in `ibc_header.c`!)**.
- **Stage 2a (`ibc_decode.lsr`):** **49/49 bounds checks deleted by Tier-1 Octagons (`0 LASER_TRAP_*` call sites in `ibc_decode.c`!)** (1 remaining `u32` division `/ 2` in binary search `mid` — proved non-zero by Clang/constant divisor `2`).
- **Stage 2b (`ibc_cfg.lsr`):** **26/26 Arena & slice bounds checks deleted (`0` Arena trap sites!)**; the 6 remaining sites are exclusively input-independent `Pool[BlockState]` generational handle checks (`laser_pool_get_mut`, always live by construction; deferred to Phase 3 per `LLP 0015.001 §3`).
- **Observed traps across entire real + 10,000-case malformed `.ibc` fuzz corpus:** **0** (every malformed, truncated, or overflowing input returns `LaserError::Fail(...)`, never `BoundsTrap`/`OverflowTrap`/`DivZeroTrap`).
- **Low-jitter median-of-5 benchmarks vs. real Rust `ibex-bc::verify` (`9fa85c9`, identical host CPU):**
  - **Bucket 1 (Leaf / Stage 1 + Stage 2a `Arena`, `5 × 15,000 × 10` compiled `.ibc` modules):** Rust med = `95.77 ms`, Laser med = **`75.83 ms`** → **`0.792×` Rust** (range `0.735×..0.792×`, **21% faster than Rust**!).
  - **Bucket 2 (Heap-Operand / Stage 2b `Pool[BlockState]` + `Arena[u32]` CFG worklist, `5 × 30,000 × 4` modules):** Rust med = `74.88 ms`, Laser med = **`84.12 ms`** → **`1.125×` Rust** (range `1.115×..1.132×`, well under the `1.3×` trigger in `LLP 0015.003 §2` after coalescing `LaserPool` from 4 `calloc`s to 1 `malloc`!).
- **Exclusive median-of-5 Clang `-O0` phases on `ibc_cfg.c` (warm page cache):** `T_spawn = 24.87 ms` (`36.5%`), exclusive `T_header = 11.69 ms` (`17.1%`), exclusive `T_body = 31.67 ms` (`46.4%`), total `68.23 ms` → PCH stays deferred (`LLP 0015.002 §3`).
