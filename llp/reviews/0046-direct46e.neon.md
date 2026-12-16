# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46e.txt, SHA-256 e8cd516c832c2128f9b995e340d1295dda6df21729737768fb657a0fc0fcc682

**Rust Challenge & K Advantage**
Shipping Rust already provides `#[repr(C, align(64))]` with safe `[T; N]` fields, nesting, and LLVM-inferred aligned loads. Because .012 bans nesting and forbids alignment assumptions on derived slices, it trails Rust in both expressiveness and codegen. K can beat Rust with equal guarantees by pairing its verified offset/alignment invariants with static bounds-check elimination on `FixedArray` slices and emitting compiler-verified alignment hints where `offset % A == 0` is proved—unlocking SIMD/aligned loads without `unsafe` or Rust’s manual `const` assertions.

**Mandatory Fixes**
1. **Layout consumers:** Apply requested alignment *inside* `resolve_aggregates` (before Pass 2.5/3), not post-hoc via `@k_layout`, so IR queries, identity hashes, `validate_k_statements`, and C emission share one layout. Generalize `natural_fixed_layout` and `extract` for numeric `FixedArray` (excluding `bool`) and over-aligned stride.
2. **Private-only scope:** `fixed_fields::check` silently bails when `!m.closed_calls`, ignores `is_pub`/externs/imports, and uses a leaky `_ => false` match in `contains`. Require exhaustive `Ty` containment, reject `!closed_calls`, and block all public, extern, heap, and owner escapes.
3. **Safe C11:** Alignment above `alignof(max_align_t)` is implementation-defined extended alignment. Set `asserted_layout`, emit `_Static_assert` on `_Alignof`, `sizeof`, and every `offsetof`, and reject targets lacking stack realignment or extended-alignment value ABI.

**Keep Criteria**
Keep only if all fixes land, containment is exhaustive, C witnesses verify runtime stack alignment (`addr%N==0`), and proved alignment reaches codegen.
