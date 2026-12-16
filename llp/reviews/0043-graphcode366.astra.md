# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode366.txt, SHA-256 8f6310ea4589738f5bccfeeb11aee255e4aca8448509a0ca1ed3e9c7e12b57fa

**High priority**

- `native.rs` emits public entries alongside generated helpers. An entry named `catch_unwind` or `resume_unwind` collides with `frame.rs.in` imports. `__k_hook0` can collide with a trampoline if accepted. Isolate implementation names in a private module and compile collision fixtures.
- `effects()` rejects only `no_gc` and fuel transitively. Setting `may_gc` alone does not establish conservative allocation, trap or other effect tracking. Verify ordinary checker coverage and explicitly reject unsupported guarantees through recursive callers.
- `host_cmd.rs` hashes source, compiler fingerprint and a Wasm boolean. Native32 and native64 share an identity. The shown route also lacks a matching-width check before native compilation. Reject mismatched widths and include the resolved target and ordered ABI schema in binding identity.
- Evaluation order remains unproven. The excerpts show argument temporaries but omit `runtime_args` sequencing. An earlier checked arithmetic failure must precede a later nested callback. Test that trace alongside short-circuit skipping and failure cleanup with live owned locals.

**Performance**

Fewer driver crossings establish no advantage over direct Rust. Compare identical runtime dispatch, failure handling and optimization settings against both direct and shipping Rust. Measure table initialization separately. Try sharing immutable monomorphized function tables across invocations while retaining per-call state, panic containment and reentry checks.

Packet-only review. Tests pending.
