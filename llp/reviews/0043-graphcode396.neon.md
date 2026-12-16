# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode396.txt, SHA-256 814e811418362025548620c4681c5a8e09620df2a0c99225d4a39c92240eb434

**Independent Review (No Ratification)**

**Correctness & Test Blockers**
1. **ABI layout check gap (`host_views.rs`)**: `check_layout` asserts `offsetof(len) == sizeof(void*)` and `sizeof(T) == 2*sizeof(void*)`. That still passes if C's `LaserSlice*.len` is `size_t`/`uint64_t` while Rust's `View<T>.len` is `u32` (leaving 4 bytes of uninitialized padding). Assert `sizeof(((T*)0)->len) == 4` in C.
2. **Missing RFC-required tests**: `Error::Trap(2)` on overlong entry slices (including a second argument), status `2` on malformed hook descriptors, nonempty loaned `Arena`s (`fresh()` only tests `arena_new(0)`), Wasm missing-return/exception tests (0043.037.002), and the `p3_tree_query` walk harness (0043.037.003) are absent.

**Challenging Rust Comparisons (Timings Provisional)**
- `k::group` (158 ns) vs `dyn FnMut` (758 ns) compares an inlined Rust loop inside the host against per-element dynamic dispatch; it measures Rust, not K.
- Brotli (4.5–15 ms, ±10–28% intervals) drowns ~2 ns FFI overhead in noise.
- `k::known` (256 ns) vs Rust `iter().any` (155 ns) exposes a ~63% K loop gap unrelated to views.

**Faster K Preserving Guarantees**
- **Bulk fuel & BCE**: For bounded `0..<ids.len` loops, charge fuel per block or entry and elide redundant bounds checks, preserving exact fuel and memory guarantees.
- **Leaner host ABI**: Return small scalars in registers instead of `*mut T` out-pointers, specialize static host hooks to drop `Methods` vtable indirection, and hoist unwind boundaries out of per-call `Frame::invoke` hot loops.
