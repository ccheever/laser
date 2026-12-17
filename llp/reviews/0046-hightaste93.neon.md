# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hightaste93.txt, SHA-256 962841a0fb2bb560d8568517c64a20678cb314384d3f4840dca33b745107d316

`[Fact]` = packet evidence; `[Hyp]` = testable hypothesis.

**Likes**
- `[Fact]` `validated valid(graph:,edges:)` decouples validation from hot consumers (`solve`, `gather`), enabling cross-function bounds/stride proofs.
- `[Fact]` Call-site `edit` and label punning (`edit incoming:`, `CacheUse(pc:,distinct:)`) clarify mutation and wiring.
- `[Fact]` Explicit layouts (`record Instruction size 40 align 8`) plus `facets no_gc, fuel` and `certify no_alloc` put contracts in signatures.

**Dislikes**
- `[Fact]` Everyday friction: no bitwise NOT (`defs[i]^ALL`), noisy casts (`as_u32(code[pc-1])`), dummy `for i` counters (`cache_use`), and manual `invariant i<=n` on strided `while` loops.
- `[Fact]` Sentinels (`status: 5`, `ALL`, `NONE`) leak across APIs instead of typed outcomes.
- `[Fact]` Manual 4-wide scalarization (`m0..m3`, 8-field `Row` in `solve`/`step`) substitutes for fixed-width vectors.

**Ranked Friction**
1. `[Fact]` **Fragile proof coupling (architectural):** Syntax grouping shifts guard classification (`LLP 0045.000`); record-prefix checks couple validator/consumer strides (`LLP 0046`).
2. `[Fact]` **Token-level desugaring (`predicates.rs`, `statements.rs`):** `in (...)` allows only 2–16 atoms with brittle delimiters; `FixedArray` is special-cased only on bindings.
3. `[Fact]` **Weak error ergonomics:** Callers repeatedly check `status` and `ALL` (`quick`, `checked`, `decode_inst`).
4. `[Fact]` **Everyday boilerplate:** `^ALL`, `as_u32`, `+%` vs `+` drift (`valid` vs `solve`), and `.tail(...).take(...)`.

**Preserve**
- `[Fact]` Single-file Beam boundary, `validated` separation, call-site `edit`, `facets`/`certify`, and layout-pinned records.

**Compiler Traps**
- `[Fact]` `Emitter` caps blocks at `32 - outer_guards`; flat K can trip hidden Beam depth limits.
- `[Fact]` `predicates.rs` rewrites narrow token contexts; minor edits silently drop guard recognition.
- `[Fact]` Validator/consumer width mismatches (`LLP 0046`) reject valid in-bounds sub-offsets (e.g., two words into a four-word row).

**Challenging & Beating Rust**
- `[Fact]` Rust comparisons mislead when algorithms, caller storage, or integrated costs diverge (`LLP 0045.000`).
- `[Hyp]` Safe shipping Rust pays indirect bounds checks (`incoming[a>>2]`, `values[link>>1]`) unless using `unsafe`. K can beat safe Rust *with equal guarantees* by turning `validated` + `edit` exclusivity into provably unchecked gathers and auto-vectorized lanes, while beating `unsafe` Rust on auditable `no_alloc`/`fuel` bounds.

**Testable Hypotheses**
1. `[Hyp]` Native bitwise NOT and strided/reverse `for` cut solver boilerplate >15% with zero extra Lean obligations.
2. `[Hyp]` `validated`-elided indirect checks let K match `unsafe` Rust and beat safe Rust on `solve`/`gather` for indirect-heavy graphs.
