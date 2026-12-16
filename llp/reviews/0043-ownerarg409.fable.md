# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/ownerarg409.txt, SHA-256 a979244dd23f51a31d00aef93e99550d8fc104020377f51288a484d6c473e91e

**Lean no; otherwise a front-end-only expansion.**

- **Expansion:** earns its place only as sugar lowered before IR. Admit top-level, explicitly named `check_result`-eligible records, at most four fields, declaration order. Generated C, Wasm size (7,885 bytes) and Lean approval counts must match the split; only the schema gains grouped `record/origin` labels, and only for owners using it. On Wasm those labels are advisory: hosts still pass bare integers. Scope: CorePagedColumn, plus GcBreakPage for sibling-type identity.
- **Adapter:** zero proof cost, but K source still needs six edited lines. The baseline.
- **Packed pair:** reject. Caps at two u32, adds an ordering convention, likely saves nothing measurable.

**Rust comparison is weak.** Inlined Rust versus K across a session-checked call measures the boundary, not the name. Control: same directory, free chain, cell layout, `try_reserve` refusal, run inlined and behind `#[inline(never)]`, one call per row.

**Faster K, separately:** `insert` and `remove` look up the directory twice; `CoreColumnRead` returns through a pointer; cells likely pad to 24 bytes.

**Withdraw if** any existing prefix or schema changes, any stale-generation case diverges, the compiler diff exceeds split plus adapter, or no second refusal appears.
