# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostcode421.txt, SHA-256 cf77606ced62001a87957317f51ad834f8c2d1c55bc8af17b6514d4891ffcd07

**Changes since .420 & blockers**
Previously flagged blockers are resolved: `Checked::at_operation` now prefixes `{name}.lsrk:{line}:` on shadowed-operation and `Sig::new` target-ABI failures in graph mode while keeping standalone diagnostics unchanged. `host_records.rs` verifies that redirecting one diamond edge fails before output with `"shared type"` and leaves prior native/Wasm artifacts intact, while valid relocation and same-size field edits invalidate stale adapters. Both regression gates (391-file plus 512-helper IR-hash parity, 16 byte-identical owner controls) and relocation code/text equivalence are now evidenced. No code or evidence blockers remain on this experimental compiler branch (driver adoption is withdrawn).

**Rust comparison & K speedups**
The reader benchmark mostly measures per-line FFI/callback overhead and Rust-side allocation (zero pending polls in 371 calls; unmeasured physical copies), while shipping Rust inlines freely and K host entries retain runtime checks. To match or beat Rust while preserving guarantees: batch work per host call with explicit early-stop bounds, apply closed-world SROA and inlining to non-escaping shared records and wrappers, and discharge host-unit runtime checks via Lean.
