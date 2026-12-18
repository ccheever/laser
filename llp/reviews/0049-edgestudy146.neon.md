# LLP 0049.016, Value calls and inner loops — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/edgestudy146.txt, SHA-256 c0ff7f78407bbbdc261d0a12ed1e951691dc0637ca3feef7387fe296a0f22e12

**Review & Evidence Critique**
The scratch `always_inline` probe is untimed and tests only a trivial forwarder; it does not validate real callers, register pressure, or trap-path preservation. More fundamentally, `_dual_value_different` is slow at 32B not merely because of `bl`, but because it duplicates `requires` checks and unpacks/rechecks `status` (`cbz w0`), defeating tail-call optimization.

**Challenging Rust & Assembly Comparisons**
Comparing a checked public K wrapper against direct Rust conflates ABI/contract overhead with compute. At 512B, direct K still trails tuned Rust by 3.3–6.7% while emitting 616–668B vs. Rust's 396B; the gap is likely tail-loop and outer-control bloat, not the inner loop. Meanwhile, packet proofs over an inner loop certify neither outer flush costs nor remainder paths.

**Simplest Author-Controlled Direction**
* *Cross-module value calls*: Remove the mutual exclusion by requiring explicit ABI-qualified edges (e.g., `pixels.value_different=tile.value_scan`) and emitting split declaration + statement `always_inline` in C, keeping existing acyclicity, multiplicity, and linked-entry checks.
* *Nested loop demands*: Replace whole-SCC detection (`cycle`) with a minimal enclosing backedge check: find the tightest `latch -> head` spanning the packets, enforce single-entry dominance at `head` and unbroken fallthrough through `past_last`, while permitting exits after `past_last` even if an outer loop re-enters `head`.

**Discriminating Trials**
Test a non-forwarding caller with live accumulators across two calls, invalid-length trap paths, all mod-16 remainders (32B–512B), and an unrelated nested-loop kernel (e.g., blocked checksum), compared against a Rust wrapper with identical exported checks.

**Speed Improvements (Preserving Guarantees)**
1. Elide redundant callee `requires` checks when caller preconditions already discharge them.
2. Forward `{status, value}` directly in tail position to unlock TCO without inlining.
3. Shrink scalar tail-loop bloat (`odd` path) to match Rust's 396B footprint.

**Withdraw If**
Inlining spills registers in non-trivial callers, minimal-backedge checks allow disguised inner skips, or 512B parity still fails due to non-call code bloat.
