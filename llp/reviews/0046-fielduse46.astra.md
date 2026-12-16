# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fielduse46.txt, SHA-256 7596098daee281169deb1c5f09889eb7ac4bbbda1845adb5068e05cde50df41c

**Research — establish the consumer’s actual cost.** The packet does not show whether the initializer still needs decoded rows. If it does, charge K for producing them or for an additional scan. Measure the shipping check on retained rows, shipping decode plus check, and an integrated initializer with identical outputs. Shipping can stop at the first duplicate on retained rows. Both fused loops must continue validating bytes. Vary duplicate position, cache density and error position.

**Correctness and ownership.** Prove every successful width is positive, fits the remaining slice and advances a representable PC. Specify the input limit or widen `pc` to match Rust’s `usize`. Verify the seven normalized opcodes against every wire encoding, including `0x81`, and each operand’s actual offset. The shown consumer still imports only the function. Supply the successful two-module source and identify which checks remain at runtime. The Lean totals alone establish neither consumer coverage nor ownership equivalence. Keep the slice borrowed and seen storage local. Fix the private-result diagnostic independently.

**Field membership — revise the scalar RFC explicitly.** It excludes repeated field loads, and two rejection tests encode that boundary. Share one alternative validator and expander. Recognize the complete receiver before stripping preceding `not` tokens and checking both comparison boundaries. Reject `a+r.op in (...)`, `ok == not r.op in (...)` and `a.b.op in (...)`. Test 16 alternatives under indexed guards at the budget. Retain `let op=r.op` if field resolution cannot exclude checked or effectful reads.

**Performance.** Try packing a cache flag into existing width metadata, inlining decode and keeping PC and width in registers. Compare a 32-byte bitmap against byte flags. Give optimized Rust identical options, target features and inlining opportunities. Report paired uncertainty, stack usage and emitted checks. A combined-module timing cannot establish imported-call performance.
