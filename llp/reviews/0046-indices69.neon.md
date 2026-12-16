# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indices69.txt, SHA-256 4be869e9ac5cca428900b0441fea15e3fdcf8820b57395370c43e62825d63b0c

**Recommendation: Cutpoint-checked invariants, with bounded AI strictly as an untrusted hint generator.** (Review only; no ratification.)

**Soundness, simplification, and evidence.** Pure bounded forward abstract interpretation (AI) with prefix induction on unmodified ARM64 conflates invariant *discovery* with the trusted computing base (TCB). As `span.rs` shows, ad-hoc transfer rules (`previous()`, fixed-register checks, flag-producer heuristics) grow brittle across `chain`, `cycle`, `swaps`, and `solve`. Instead, verify all four with one general mechanism: cutpoint verification conditions (VCs) at loop headers over (1) bit-vector, range, alignment, and address predicates (handling `cycle`, cursor loops, and ordered subranges) and (2) quantified prefix facts over immutable loans (`∀i < k. P(view[i])`, published at `k = len` for `chain`, `swaps`, and `solve`). Bounded AI can *propose* these invariants to reduce author burden, while user-written label invariants handle hard joins without expanding the TCB. Crucially, the Draft’s "concrete replay check" is diagnostic evidence only, not proof; sound admission requires an independently replayed certificate grounded in one ISA semantics table and a Lean-checked induction principle.

**Challenging Rust comparisons.** Comparing against "compact" or shipping Rust is asymmetric: safe Rust cannot erase data-dependent indirect bounds checks (`links[w2]`, `a[pairs[i]]`, `incoming[edges[j]]`), whereas optimized Rust using `get_unchecked` forfeits the safety guarantee. K can beat safe Rust *with identical guarantees* by proving immutable-view content invariants once during validation and erasing every downstream indirect check—while retaining exact register, NEON, and post-increment layout control without LLVM heuristics or `unsafe` trust holes.

**Retaining maximum control.** Separate expressibility from admission: untrusted AI or authors supply cutpoint invariants; a tiny, fixed checker validates VCs against the single ISA model and K’s disjoint-loan semantics. No closed certificate means no execution. No solver-specific rules are needed—only general arithmetic and immutable-prefix quantification.
