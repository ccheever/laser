# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanecode59.txt, SHA-256 5867c00b08183298c53466f13b60a11736a19571e081896d8c46f81d629572da

### Code, Proof & Semantic Findings

1. **1-field record lane mismatch (bug):** `laser-syntax` (`machine.rs`), `laser-emit-c`, and `prove.py` accept a 1-field record with `outputs f v0.d[0]`, but `MachineResult.lean` rejects it via `guard (p.arity > 1 || p.outputs.all (· < 16))`. Either reject 1-field lane outputs in `MachineLeaf::parse` or track scalar vs. record explicitly in Lean.
2. **`inline` + `stores` pessimization:** In `lanes.lsrk` (`repeated`), `inline` with `stores x8` forces the caller’s local `Triple` onto the stack via `"=m"(*out_ret)` and `"r"(kdest)`, causing a store-to-load reload in `folded` that `outputs` (lanes) avoids. Warn or prefer lanes for `inline` blocks.
3. **Encoding & ownership soundness:** All four Arm64 store opcodes (`0xf9000000`, `0x3d800000`, `0xa9000000`, `0xad000000`), negative `imm7` rejection (`scaled ≥ 64`), base preservation, and `stp x15, x15` legality are sound in Rust and Lean `storeMask`. Because all loads precede the store-only suffix, input/output aliasing is safe within the block; `exclusive_result: caller_obligation` accurately scopes C-caller obligations.
4. **Metadata inconsistency:** `prove_asm.rs` switches keys (`output_registers` vs. `output_locations`) and reports `"store_target":"result"`, whereas `verify_cmd/machine.rs` reports `"result_or_comparison_scratch"`. Document or unify this schema.

### Compiler Time, Disk & Experiment Design

- **Build/time/disk growth:** `transfer.py` now compiles 10 K variants (6 running Lean), 13 Rust crates, 3 link orders, and 17,712 timed pairs (+52%). Measure per-variant Lean time and peak scratch disk, and add a fast smoke mode.
- **Brittle `inspect()`:** Requiring exact `stp q0, q1` / `stp q6, q7` for `lanes` and `thin` contradicts LLP 0046.034 (which permits extra compiler instructions) and risks flakes across LLVM versions.
- **Weak Rust comparisons:** `transfer.rs` runs `direct!` against scalar `rustborrow` and artificially crippled `#[inline(never)]` `rustthin`, omitting `direct!(rustsimd, klanes)` and `direct!(rustsimd, kstores)`. Shipping Rust (`rustsimd`) inlines NEON on `&[u64; 4]` with zero bounds checks, no status `.unwrap()`, and no stack-spilled `out_ret` (K’s 4 fat slices fill `x0..x7`, pushing `out_ret` to `[sp]`).

### How K Can Beat Shipping Rust (Same Guarantees)

1. **Fixed-extent ABI (`[u64; 4]`):** Eliminate the 4 `len` arguments and per-call guards statically so pointers fit in `x0..x3` and `out_ret` stays in a register.
2. **Hoist the loop into K:** Run the liveness sweep in K using `inline` lane outputs and fused NEON change-detection (`eor`/`orr`), eliminating per-block FFI/memory round-trips while preserving Lean proofs—or support ThinLTO inlining of proved K bitcode into Rust.

### Concrete Tests & Changes

1. Align 1-field record lane rules between `MachineLeaf::parse` and `MachineResult.lean`; add a regression test.
2. Add `direct!(rustsimd, klanes)` and `direct!(rustsimd, kstores)` in `transfer.rs`.
3. Test `stores` with a mutated input (`add x0, x0, x0` before `str x0, [x8]`) to exercise `"+&r"`, `"=m"`, and `"r"(kdest)` together.
4. Relax `inspect()` for `lanes`/`thin` to check store coverage rather than fixed register numbers.
