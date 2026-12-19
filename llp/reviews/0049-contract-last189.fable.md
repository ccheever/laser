# LLP 0049.010.000, Check a guarantee through a K call — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/last189.txt, SHA-256 668994424decc49fdb5768e2035876c2d9a4d4066e7fd42ea613c8681786877d

**Keep.** No correctness blocker remains for compiler-elaborated K (read only; nothing run).

- **Height:** fixed. Reuse checks `depth + height`, and visiting entries reject cycles. Root-level `ids` reuse is safe: an admitted closure's sub-closure always fits from depth 0, so caller order cannot change admission.
- **Linkage:** fixed. Every `emit_fn_sig` branch gives copies `static`, regardless of `static_internal`.
- **Absent diagnostics:** fixed. A missing map yields empty `lines`.
- **Error order:** slot-indexed results follow module order, but the collection tail is cut off in my excerpt.
- **Rollback:** fixed and tested, provided `nested` is cloned before the ROM rejection; otherwise the test still drains nothing.

Rust: contextual only; keep production Rust.
