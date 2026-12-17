# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer96.txt, SHA-256 b13907b2baace9fffdc07cc1e7a77db02b654436b737ca21f833ce65e0e73fd2

**The experiment establishes a reproducible expressiveness gap.** One author encountered missing vector operations, restricted cursor formation and fragile proof reuse. It does not establish K’s performance ceiling or the generality of independent authoring.

**Comparison risks**

- Optimized Rust intrinsics are the strongest measured competitor at 960 outputs. Explicit K loses by 9.53×, versus 7.11× against libyuv. Portable K lacks a directly paired intrinsics comparison.
- Rust retains shape assertions while explicit K receives prevalidated arguments. Portable K includes its ABI wrapper. Separate equivalent checked and unchecked comparisons. The wrapper experiment lacks a direct checked-versus-unchecked pair.
- Five builds per order limit confidence in small differences. Link order reverses K and libyuv while Rust remains ahead of both. The identical-arm control cannot establish placement neutrality across implementations.
- Shipping Rust is unavailable. Integrated performance, memory costs and production parity remain unresolved.
- Matching artifacts mitigate the compiler identity discrepancy but leave the original freeze provenance uncertain.

**Highest-value next move**

Build a general typed vector facility with independently checked encoding, exact memory footprints and reusable arithmetic bounds. Test whether K can beat intrinsics Rust through interleaved independent accumulation chains, fused rounding narrowing and proof-driven elimination of redundant checks, preserving ownership, fuel and tail safety.

Freeze again and require an independently chosen irregular workload with genuine helper reuse before claiming broader transfer.
