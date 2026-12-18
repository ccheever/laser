# LLP 0049.016.006, Upper vector registers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bankcode145.txt, SHA-256 d891807ea3c31e8b1c2b3dd99141548e3e2e06bb8456b1a4d3c8663dc632bca0

**Findings**

- **High — `vector_bank.rs` has false-positive rejection tests.** Changing `dead.registers` to `[32,33]` or `[80,81]` leaves V31 uninitialized. Changing its outputs reads uninitialized registers. These cases can pass without the new location checks. Exercise `locationOK` directly and construct self-consistent malformed packets.
- **High — The W16 extraction test is independently invalid.** `UADDLV` leaves V31 partial while `full31.outputs` still requests both full lanes. Removing the integer destination guard would still yield rejection. Add a valid W15 control and vary only a dead extraction destination with matching clobbers.
- **Medium — Rust’s modular ADD rejection lacks regression coverage.** The new `reg()` matrix bypasses `ModularLanes::parse`. Test reserved registers independently in all three ADD positions, including bindings.
- **Medium — Linked store verification checks register numbers but ignores STP width.** Decode the Q-pair opcode and verify addressing offsets before claiming eight complete deferred results.

**Decision**

The shown Lean and Rust bank checks appear consistent. Retention remains unproven. Missing evidence includes linked bitmap words through the backedge, unchanged historical low-register bytes and paired performance results.

The Rust comparator has matching arithmetic, but inspect its optimized schedule and compare against a four-accumulator bitmap implementation. Try four independent checked K accumulators to shorten dependency chains, preserving access coverage and proving the final modular reduction. Keep production Rust pending parity.
