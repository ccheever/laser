# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweepcode63.txt, SHA-256 8ec24ba0486e9b3a7f2d6655cb7777f7eed968462b458dffc79d6cc62d46e160

### Substantive Bugs & Fixes

1. **`--inline-record` ABI mismatch (`crates/laser-emit-c/src/reverse/mod.rs`, `assembly.rs`)**: The CLI permits `--asm --inline-record` via `emit_assembly_with_record`, but `reverse::render` ignores `named_record` and unconditionally emits `out_ret->field = ...; return LASER_OK;`. Inlining the reverse function’s return record (e.g., `State`) will break compilation or emit a mismatched C signature.
   - **Fix**: Pass `named_record` to `reverse::render` to emit direct struct returns when matched, or explicitly reject `--inline-record` for `reverse` return records.

2. **Fuel / effect inconsistency (`reverse::validate`, `reverse::render`)**: `validate` never checks `f.facets` or fuel-instrumentation modes (`--dev` and `--force-all-checks` are allowed with `--asm`). A `fuel` function like `sweep` silently skips fuel accounting in the `--asm` path, diverging from portable K.
   - **Fix**: Reject `reverse` selection whenever fuel instrumentation is active (or require `--release` without fuel).

3. **Assembler binding & target traps (`reverse::render`)**:
   - Top-level `__asm__(".text\n...")` never restores the prior section (`.pushsection`/`.popsection` or `.previous`).
   - Pairing `extern ... __asm__("_{sym}")` with a non-`.globl` local label breaks under LTO/ThinLTO partition splits, omits ELF `.type %function`/`.size` metadata, and lacks a `bti c` landing pad (trapping with `SIGILL` on Arm64 targets using `-mbranch-protection=standard`).
   - **Fix**: Use `.pushsection`/`.popsection`, emit `.globl` with `.private_extern` (Mach-O) or `.hidden` + `.type %function` (ELF), and emit `bti c` at entry (or gate target support).

### Challenging Rust Comparisons & How K Can Beat Rust

- **Challenge**: Safe, shipping Rust using `&slice[lo..hi]`, `chunks_exact(4).rev()`, and `zip` already hoists bounds checks and autovectorizes to Arm64 NEON `ldp`/`stp`/`bic`/`orr`/`eor`—while **inlining** into callers with zero scalar-to-vector packing overhead. K’s opaque `extern` asm leaf forces `bl`/`ret` plus 8 scalar-to-vector packs/unpacks per call, risking losses on short Ibex3 runs.
- **How K can beat Rust with the same guarantees**:
  1. Keep `State` in `v0..v3` across the caller boundary (compose `--inline-record`/HVA layout with `reverse`) to eliminate scalar-vector marshaling.
  2. Software-pipeline/unroll 2 rows per iteration using free caller-saved `v16..v31` to hide `ldp` latency without LLVM’s heavy epilogues.
  3. Hoist the 6 range guards to the graph driver via checked run descriptors.
