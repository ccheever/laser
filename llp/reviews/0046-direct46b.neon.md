# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46b.txt, SHA-256 7b7125cf83a6009a2f66af25ab2a1b2de7da80009d994ceaace277b2598a9d95

**Status:** Independent read-only review of revised LLP 0046 (.000–.009). No ratification.

**Remaining Blockers & Required Fixes:**
- **.000 Layout:** Enforce `size % align == 0` (e.g., `Batch` tail padding) and emit compile-time size/offset/alignment asserts in both C and Rust FFI headers.
- **.001 Scratch:** Reconcile `decode_inst`’s `u64` PC with `as_u32(pc)` truncation and the `INT32_MAX` byte-span cap; specify a deterministic overflow status before looping.
- **.002 Machine body:** `assembly.rs`’s `total()` still permits variable shifts (C UB). Emit fixed leaves as standalone `.s` units, not C wrappers, so Clang cannot insert prologues, BTI, or PAC breaking `.009`.
- **.003 Inspect:** Resolve the contradiction between “source-only” and “object/final evidence”; restrict `query machine` to source facts and predicted words, leaving linked checks to the driver.
- **.004 Compare:** `emit_assembly` sets `force_all_checks = true` in trusted mode; clarify whether caller/bridge checks stay enabled in trusted timings and match Rust’s check boundary.
- **.005 Lanes:** Pin exact Arm64 opcodes and wrapping vs. widening semantics (`addv` mod-256 vs. `uaddlv`) in the grammar; avoid implicit zero-extension assumptions outside `.007`.
- **.006 Footprint:** A single `len < 16` guard diverges from two-stage portable reads (0, 8) if bounds traps carry index payloads; prove identical status or mirror both guards.
- **.007 Registers:** Ban flag-setting opcodes (`adds`/`subs`) while flags remain unmodeled, and enforce `.s` PCS/symbol rules without clobbering `x18`/`x30`.
- **.008 Storage:** Share one opcode-width and error-precedence helper across full-row, PC-column, and fused-count paths so malformed/truncated behavior cannot drift.
- **.009 Words:** Inspect raw linked bytes by symbol address and exact extent (not text disassembly) and fail closed on veneers, BTI, or PAC.

**Challenging Rust Comparisons:**
“Matched” and shipping Rust benchmarks conflate inlining, FFI/call boundaries, and representation choices with codegen; K’s Ibex gap includes a non-inlined `decode_inst` call, stack copy, and 40-byte row materialization. K can beat safe Rust with identical guarantees by exploiting closed-world `certify no_alloc` and lexical loans to hoist capacity checks, write full rows in-place without per-element bounds checks, and statically specialize per-consumer layouts (`.008`) without `unsafe`.
