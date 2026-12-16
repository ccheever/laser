# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode360.txt, SHA-256 e20f3be7720e2c804ddbdf8d94ff82a605963a497feb24e6114b3bee9e0e19eb

**Concrete Defects**
1. **ABI mismatch (`wasm_owner.rs` vs `owner.rs`)**: `emit_call` unconditionally unpacks `uint64_t` for all `ScalarTy::Bool` returns, but `owner.rs` only packs `bool` when `receiver == "&mut self"`. Any read-only (`&self`) method returning `bool` emits `uint32_t @methodN(..., bool *out)`, causing a C signature mismatch/compile failure.
2. **Command-routing regression (`targets.rs` vs `main.rs`)**: `targets::validate` rejects `--guard-loops` and `--guard-sums` when `--target=native32|native64` is passed, contradicting `main.rs` help and default-target behavior.
3. **Cross-device publish (`owner_cmd.rs`)**: `fs::rename(staged, out)` fails with `EXDEV` if `scratch` and `out` are on different filesystems; stage inside `dir`.
4. **Zero-stride UB (`wasm_owner.rs`)**: `@span(out, 1, size, align)` divides by `size`; guard `size > 0` before emitting.

**Rust Comparison & K Speedups**
Forcing the Rust Wasm control onto K’s exchange-offset ABI conflates marshaling with execution and masks allocator differences (`laserrt_reserve` O(N) hole scans vs Rust’s allocator).

Faster K with identical guarantees:
- Emit Wasm **multi-value returns** `(status, value)` for scalar methods (502/507 surveyed), eliminating `out` checks, `memcpy`, `DataView` reads, and JS `BigInt` packing.
- Add checked **batch-slice** methods to amortize Wasm crossings.
- Replace `laserrt_reserve`'s linear hole scan with an intrusive free list for O(1) reuse.
