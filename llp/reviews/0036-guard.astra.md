# LLP 0036.003 initialized output, revised trial — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.003.
**Input:** Laser-ASCII.WDtqRV/panel/guard.txt, SHA-256 c39e61559ba6c67d08a06d9701629fdb30fe37e910ad9b4cd56f1cf6b588b639

**Verdict — Proceed with the diagnostic, conditional on two blockers.** The independent cursor is simpler to audit than structural recognition and accommodates ordinary K control flow.

### Blockers

- **Store and return lowering.** Evaluate index, value and return expressions exactly once, preserving existing trap order. Check the original index before narrowing. Store through `real_output[written]` only after equality and capacity checks. Increment afterward. Route every successful exit through one publication check. Reject unsupported fallthrough.
- **Binding integrity.** Include compiler/emitter revision and contract version in the symbol identity. Source and options alone cannot distinguish incompatible emitter revisions. Require an exclusive raw pointer derived from spare capacity, checked input and output widths, successful status and an independently bounded count before `set_len`.

### Restrictions and ergonomics

Keep the proposed narrow fragment, including rejection of incoming calls, output forwarding and implicit reads. Fail closed on new IR variants. Preserve guard checks independently of Lean masks. The Lean invariant establishes an abstract property, while emitter correspondence remains trusted.

Document `Ok(0)` as refusal with potentially modified spare storage. Distinguish it from insufficient wrapper capacity and native traps. Report the rejected operation and source location. No new syntax is warranted.

### Tests

Add adversarial producers with holes, repeated indices, positive underclaims, overclaims, zero after writes, nested early returns and trapping index/value expressions. Exercise nonempty vectors, zero spare capacity, dirty storage, relocation and stale bindings across compiler revisions. Run sanitizer builds and verify initialized-prefix and untouched-suffix canaries independently.

### Performance and Rust controls

The 1.38 µs probe combines allocator behavior and initialization. Separate fresh allocation from reused capacity. Compare Rust `push`, reserved range `extend`, and equivalent checked contiguous stores alongside shipping Rust. Match sizing, validation and final conversion in diagnostic arms.

For K, try wider ASCII reduction, CRLF-aware contiguous range fills and early high-bit rejection. Inspect whether Clang merges the independent cursor with `n` and vectorizes stores. Preserve per-store guards in emitted C.

Retain the proposed experimental gate and shipping Rust.
