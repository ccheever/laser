# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode294.txt, SHA-256 6bec64797d1c0c02df2aa6ab0cf84dcb67ea21c12575fb8d0a1a0af676b80b7c

**No blockers.**

- **Stale facts:** `verify_t1.rs` forgets and reseeds each arm binding; `witness_stmt.rs` emits `(havoc ((v lo hi)))` from `ScalarTy::bounds()` (`0..4294967295` for `u32`) while preserving the opaque fallthrough. Shadowed `raw` bindings receive distinct slots (`0, 1, 3, 4`), preventing cross-arm fact leakage.
- **Implicit conversions & outcomes:** `compact/mod.rs` restricts payloads to `i32 | u32`. Tests cover high-bit comparison, shift, division, remainder, widening, overflow traps, invalid-tag traps, `no_trap` rejection, and invalid literals/casts across Pilot, C, Wasm, and Lean.
- **Minor gap (non-blocking):** `payload.rs` asserts the havoc triple on the all-`u32` revisit test rather than directly on `MIXED`.
- **Performance:** Because these sums stay private, K can outpace generic Rust `enum` codegen by scalarizing tag+payload in registers and folding constant-tag matches (e.g., `Width.Signed(-1)`) without weakening verification guarantees.
