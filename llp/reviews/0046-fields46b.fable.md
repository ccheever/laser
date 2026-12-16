# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fields46b.txt, SHA-256 a1757584963afba53768d1d12f61cb003efb9d8d38f51e079ab6f3108d2effdc

**Blocker 1: 0046.014 does not bind conditions to the flag producer.**
After `adds`, `hi`/`ls` mean "carry with a nonzero sum" and its negation, which no single portable unsigned comparison expresses. `eq`/`ne` there test the sum, not the operands.
*Remedy:* record the producer in each flag definition. Admit `subs` with all six conditions and `adds` with `hs`, `lo`, `eq`, `ne` only. Execute every admitted pair, including `1 + u64::MAX` (carry and zero together).

**Blocker 2: Rust is an oracle here, not a competitor.**
Shipping Rust already inlines one `ubfx` or `cmp`+`csel`, and a non-inlined bridge cannot match that. 0046.014's "separate the public bridge from the selected instructions" still invites a timing-by-subtraction claim.
*Remedy:* strike it and record linked byte counts only. Later, K could win by proving descriptor length once outside the loop, emitting no panic edges, and pinning branchless words, a codegen guarantee rustc never makes. Measure against safe, shipping-profile Rust on the full app.
