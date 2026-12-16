# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode371.txt, SHA-256 02ff464ceaabafb3f46e150885e26ece4afcf7fc84e0d422b01270c7867ada7d

**Defects & Gaps**
- `has_host` (`compact/host.rs`) matches any `extern`-leading line, misrouting other `extern` forms (e.g. `extern "C"`) during `check`.
- `check.rs` does not verify `requires` clauses cannot invoke `extern fn`. Tests omit `i64` values, negative Wasm `i32` inputs, unreachable Wasm imports, and independent multi-instance Wasm calls.
- `host_cmd.rs` renames `.a`, `.c`, and `.rs` sequentially; partial failure leaves mismatched artifacts.
- `frame.rs.in` uses `RefCell` for `error`/`panic` even though `active` already ensures exclusive access.

**Rust Comparison**
- Native callback controls omit `catch_unwind`, reentrancy guards, and C-ABI crossings, overstating K's overhead.
- Wasm timings use trivial callbacks dominated by JS/BigInt marshaling, and `batch` pays `tag32` BigInt for values fitting `u8`.

**Faster With Guarantees**
- Enable cross-language `--thin-lto` for `--host` so LLVM inlines `laserk_body_*` into the monomorphized Rust entry and devirtualizes the constant `Methods` table, removing indirect FFI dispatch while preserving all runtime checks, reentrancy guards, and panic containment.

Review only; no adoption authority.
