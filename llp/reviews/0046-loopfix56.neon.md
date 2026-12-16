# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/loopfix56.txt, SHA-256 af64ee2fd1d1c71863b131d5795e0d49cffd48e36ac89d220c53f671a39d2b4d

### Priority Remaining Issues

1. **Asymmetric benchmark harness and link-order swing (`live.rs`):** `wide`, `neon`, and `rust` use `run(black_box(fn_ptr))` (indirect FFI), while `split`, `portable`, and `borrow` call safe wrappers directly. `split` also regresses +19% (`0.67×`→`0.80×`) under `reverse` link order without alignment/disassembly explanation. Unify the call harness before drawing conclusions.
2. **Unsound `repr(Rust)` borrow (`live.rs`):** `RegSet` lacks `#[repr(transparent)]`/`#[repr(C)]`. Pinning `analyze.rs` by SHA-256 and checking `size_of` does not guarantee layout or endianness for `from_raw_parts`.
3. **Untested `.full` halfword decode (`MachineResult.lean`):** `umov wD, vN.h[0]` on a `.full` vector (`.halfLane`) has no positive or negative test in `proof_cases.py`.
4. **Incomplete shadowing fix (`ffi.rs`):** Conditionally qualifying `::core::result::Result` diverges from `output_prefix.rs` and leaves `Option` (`from_tag`) vulnerable to the same shadowing bug. Qualify both unconditionally.

Earlier concerns (coupled ALU, 256-node/slot bounds, AST-pinned step) are resolved.

### Challenging the Rust Comparisons

- **Shipping Rust (`engine`):** K’s `0.56×` win beats scalar `u64::count_ones()` (four scalar↔SIMD transfers per `RegSet`), not vectorized Rust. With packing (`conversion`), K is `17×`–`226×` slower, and real `ibex-aot` queries `RegSet::len` individually rather than summing contiguous slices.
- **Optimized Rust (`neon`):** K’s `wide` **loses by 7%–12%** (`1.07`–`1.12×`). LLVM unrolls and schedules `neon_total`, whereas K’s `asm block` is an opaque 32-byte barrier paying per-iteration guard and `umov` extraction overhead.

### How K Could Beat Rust (Same Guarantees)

- **Proved multi-set batching:** Accumulate `cnt` lanes across up to 15 sets (or widen with `uadalp`/`uaddw`) inside one proved block before a single `uaddlv`+`umov`, proved against the ordinary K loop.
- **Elide inner guards:** Discharge `data.tail(i).len >= 32` from `i <= limit` and emit an unrolled, pointer-stepped loop.
- **Sound zero-copy:** Upstream `#[repr(transparent)]` on `RegSet` (or pass `&[[u64; 4]]`).
