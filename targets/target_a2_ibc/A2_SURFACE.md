# Target A2 Comparison Surface (`A2_SURFACE.md`)

**Milestone:** LLP 0014 §2 + LLP 0023.000 Step 8.2 + LLP 0024.000 Step 9.2a — Milestone A2 (`ibex-bc` `.ibc` v2 Bytecode Verifier)

## Exact Enumerated Verification Surface (Phase 9 Step 9.2a — `531/531` = 100% Lean-Certified, `0` Runtime Checks Emitted!)

Laser A2 (`ibc_manifest.lsr` + `ibc_header.lsr` + `ibc_decode.lsr` + `ibc_cfg.lsr`) implements and differential-tests against real `ibex-bc::verify` across four modules:

1. **Stage 1 (`ibc_manifest.lsr` + `ibc_header.lsr`) — Full `.ibc` v2 Header, Section, `CapManifest`, & SLP Template Verifier:**
   - `IBC_MAGIC` (`"IBC0"`), `IBC_VERSION == 2`, `HEADER_SIZE == 68`, known flags mask (`0x000F`).
   - `num_functions > 0`, `entry_func < num_functions`, `num_consts / num_obj_tmpls / num_arr_tmpls <= 65536`.
   - Compact strings section (`verify_strings_section`), overflow-safe `consts` (`stride = 8`) and `code` (`stride = 1`), sparse varint exception table (`verify_exc_section`), compact 12-byte + 28-byte overflow function metadata table (`verify_funcs_section` + optional `IBC_FLAG_FUNC_PACKAGES`), and optional debug section (`verify_debug_section`).
   - **Stage 1 `CapManifest` (`IBC_FLAG_CAP_MANIFEST`):** verifies `required_profiles & !0x7F == 0`, `num_caps`, bounds, and strict UTF-8 `pkg`/`cap` entries, exposing `cap_manifest_off` (`U32_MAX` when absent) in `IbcHeaderView`.
   - **Stage 1 SLP Object & Array Templates (`verify_obj_tmpls_section`, `verify_arr_tmpls_section`):** verifies narrow/wide directories, keysets, string-ID bounds, and `validate_lit_slice_leaf` (including tag-13 RLE `run == 0` / `done + run > count` rejection).

2. **Stage 2a (`ibc_decode.lsr`) — Full 148-Opcode Variable-Width Structural Verifier:**
   - **100% of all 148 IBC v2 opcodes (`0x00..=0xA3`, including `IncDec`)** packed into a single 1,024-byte ROM descriptor table (`lookup_opcode_desc`, verified exhaustively across all 256 bytes against `ibex_bc::spec::OPCODE_SPECS`) with explicit `DST_WRITE` (bit 27), `DST_READ` (bit 28), and `CAN_THROW` (bit 29) flags.
   - Full `FunctionMeta` validation (`1 <= num_regs <= 256`, `num_params <= num_regs`, `num_upvalues <= 255`, entry `num_upvalues == 0`, non-empty `code_len`), call/builtin windows, 35-entry `(bid, argc)` `CallBuiltin` allowlist, fused immediates, terminators, jump-target boundaries, and per-function exception handlers.

3. **Stage 2b (`ibc_cfg.lsr`) — Bounded Basic-Block-Leader-Indexed 256-Register Type Lattice:**
   - Allocates compact 8-byte `RegSlot { tag: u8, nuv: u8, pad0: u8, pad1: u8, aux: u32 }` entries indexed by `leader_id * meta.num_regs` inside a flat `Arena[RegSlot]` with pre-allocation bound `num_leaders * meta.num_regs <= 524_288` (`4 MiB`, returning explicit `IbcErr.FuncTooLarge` before allocating!) and distinct `IbcErr.CfgFuelExhausted` (`1,000,000` step cap).
   - Enforces all intraprocedural invariants across all **256 frame registers (`r0..r255`)**:
     - `Cell` (`LoadCell`/`StoreCell`/`NewCell`, zero cell escape on `Ret`/`Throw`/general ops/frame windows `NewRestArray`/`Call`/`Construct`/`CallBuiltin` incl. `415`, `Cell ⊔ non-Cell = Conflict`),
     - `Object` (`PutOwnBySlot`),
     - `Closure` (`SetClosureUpval` type check + per-closure `uv_idx < nuv` bounds check!),
     - `ConstStr` (`CallBuiltin(405)` `HostCapResolve` pinned 1-to-1 to `verify_core.rs::join_reg_type_core`, `package_str` check, and surrogate-aware UTF-16LE ↔ UTF-8 `CapManifest` lookup),
     - `IterNext`/`IterNext8` taken `done`-branch pre-write cell preservation, and pre-write exception-handler CFG edges (`exc_reg` cleared on handler entry).
   - *Explicitly deferred to Phase 10 (`9.2b`, pending assurance-architecture RFC vs Verus-verified `verify_core.rs`):* per-closure `cell_init` bitset (`inst.closure_uninit`) and inter-procedural `UpvalDemands` fixpoint (`inst.upval_type` / cross-fn `inst.cell_type`).

## Verification Ledger (`[observed]` — 2026-12-12)

- **Lean certification across all 4 modules (`ibc_manifest` + `ibc_header` + `ibc_decode` + `ibc_cfg`):** **`531 / 531` (100.0%)**, **`365` interior checks elided**, **`0` runtime checks emitted**!
- **Observed traps (`BoundsTrap`/`OverflowTrap`/`DivZeroTrap`) across real + malformed `.ibc` corpus:** **0**.
