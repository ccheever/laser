# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fielduse46.txt, SHA-256 7596098daee281169deb1c5f09889eb7ac4bbbda1845adb5068e05cde50df41c

**1. Field Membership (0045.001.000) & Alternatives**
Token-level `expand` is brittle for `r.op in (...)`:
- **Context/precedence:** Scanning at `op` sees `.` as `prev`. Matching `r . op` must check `begins_after` before `r` (after `not`), and reject `a.b.op`, `f().op`, and `a[i].op` to avoid rewriting partial operands.
- **Duplication:** Desugaring into up to 16 `r.op==k` terms inflates AST/Lean obligations and risks duplicating checked projections if field semantics widen.
- **Alternatives:** Reject token sugar. Keep `let op=r.op` or lower `in` in the parser/AST as a single-evaluation node. Better, expose a decoder-owned `has_ic` flag to eliminate the 7-way test.

**2. Research (0045.001), Ownership & Rust Comparisons**
- **Apples-to-oranges:** Shipping `decode_all` allocates `Vec<DecodedInst>` because `initializer.rs` uses it; `distinct_inline_caches` then exits early on duplicates without re-decoding. `cache_use` discards instructions and keeps decoding. Merging two modules into a temporary file for native benchmarks also hides cross-module ABI/inlining costs.
- **Ownership:** Hardcoding 7 opcodes and `code[pc-1]` in `cache_use.lsrk` duplicates layout invariants outside `decode.lsrk` (which `spec_for_op` owns in Rust).
- **Runtime:** `cache_use` still emits 35 checks (`lean_approved: 37/72`), zeroes a 256-byte `FixedArray`, and maintains a redundant `for i in 0..<code.len` fuel counter alongside `pc`.

**3. How K Can Beat Rust With Equal Guarantees**
1. **Zero hot-loop checks via Lean:** Prove `r.width>=1` and `pc+r.width<=code.len` when `status==0`, eliding `code[pc-1]` bounds, `pc` overflow, and the dummy `i` counter (use `code.len-pc` as fuel).
2. **32-byte bitset:** Replace `FixedArray[u8,256]` with 4×`u64` in registers (no 256-byte stack zeroing; `u8` guarantees bounds).
3. **Fuse `IcU8` in decode:** Return a flag/offset from `decode_inst`, cutting Rust's second `spec_for_op` + operand loop while preserving single ownership.
4. **Fair baseline:** Benchmark real two-module K against an equivalent no-alloc, bitset, fused-table Rust loop, and separately against fused `decode_all` when `insts` are needed.
