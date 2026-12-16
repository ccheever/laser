# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode366.txt, SHA-256 8f6310ea4589738f5bccfeeb11aee255e4aca8448509a0ca1ed3e9c7e12b57fa

**Defects & gaps:**
1. **Error-path leaks (`elab`):** `__modcall_` emits `on_err_drops: Vec::new()`, leaking any owned local live across a failing host call.
2. **ABI sentinel collisions (`web.rs`, `frame.rs.in`):** Hardcoding `101`/`102` for host error, bad reply, and reentry risks misclassifying K traps as host failures.
3. **ABI hash churn (`host_cmd.rs`):** `material` hashes raw `source`, contradicting RFC 0043.034.001; comments or formatting break link/import identity.
4. **Routing & effects:** `has_host` matches any line starting with `extern`, colliding with `extern "C"`. `effects()` only rejects `no_gc`/`fuel` transitively, leaving other resource/trap claims unchecked if present.

**Rust comparison & faster K:**
Benchmarking against Rust callback pointers hides that idiomatic Rust inlines monomorphized traits, while K pays stack `Table` init, indirect C calls, `catch_unwind`, `RefCell`, and global `force_all_checks`.

Faster K without weakening guarantees:
- Emit a `'static` vtable per `H`, use `active`-guarded `UnsafeCell` instead of `RefCell`, and skip `catch_unwind` under `panic=abort`.
- Scope runtime checks to host-tainted values rather than forcing `force_all_checks` unit-wide.
- Use tagged `i32` or Wasm multi-value for `bool`/`u8` to avoid JS `BigInt` boxing.

**Focused changes:** Populate `on_err_drops` on `__modcall_`, reserve disjoint trap/host status codes, hash canonical IR+schema, and restrict `has_host` to `extern fn`.
