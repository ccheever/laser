# LLP 0049.010.000, Check a guarantee through a K call — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/recheck189.txt, SHA-256 a59929f5f0cc890cae45b3dc42d6aa839938473d7bb2ac51a70e4308eef0bc72

**Revise, then keep experimentally.** One order-dependent admission blocker remains.

`intern` returns an existing ID for a repeated diamond dependency without checking its remaining depth. `roots` also accepts previously interned definitions without independently checking their closure.

Consider `R` calling `H` directly, then calling `B`. Both `B` and `H` contain 50 nested branches, with `B` calling `H` at its deepest point. Resolving `R` first admits both because the second traversal of `H` short-circuits. Resolving `B` first exceeds depth 96 and marks it opaque. Caller order can therefore change certification.

**Remedy:** Cache each completed definition’s maximum internal traversal depth and check it against the current depth on reuse. Add this diamond in both caller orders and assert identical admission decisions.

The revised linkage, replay diagnostics, rollback and warm-edit tests address my other objections.

**Rust comparison:** Identical linked walk bytes support zero observed code-generation penalty for extraction. The archive still grows 11.8%. The 0.90–0.93 ratio establishes neither transformation benefit nor shipping-decoder parity. Report paired uncertainty, replay latency, peak memory and integrated throughput before adoption. Keep production Rust.
