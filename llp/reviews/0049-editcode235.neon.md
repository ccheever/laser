# LLP 0049.017.012.002, Independent edits under a single loan — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editcode235.txt, SHA-256 3aab7fd6fbf62f3f800483d77a6629c56121cbc33b6d399b5fa9238b3f3f870d

**Verdict:** Satisfactory to integrate experimentally (not production; not ratified). The Lean proof (`Commute.accepted`, `conclude`) is sound: `Log` is strictly directional, preserves read/write order and per-cell histories, and `Scope.graph` confines commuting to the authorized range while retaining exact `Together` checks elsewhere.

**Blockers:** None found in Lean semantics, authorization, checked scope, carried-word substitution, or CLI/declaration opt-in agreement.

**Advice (Concrete Defects):**
1. **Inspector parser (`entry.rs`):** `Body::parse` gates `commute` on `!inspect`, so the inspector will reject valid `.lsrm` files declaring `commute`.
2. **Helper root lookup (`entry.rs`):** `parse_for_export` assumes `module.functions.first()` and that parameter position equals GP register. Lean catches mismatches, so this is not a soundness hole, but it is brittle for multi-function modules or non-scalar leading parameters.
3. **Linked demand:** Machine-word equality alone cannot distinguish exact vs. commuting caller contracts; ensure linked-entry verification also checks matching `commute` scope metadata.

**Rust Comparison & Beating Rust:**
- **Challenge:** Comparing 3-pass K `calibrate` against fused Rust is asymmetric—passes 2 and 3 can fuse, cutting memory traffic ~33% at 4096+ elements. Moreover, LLVM uses immediate-offset/post-index `ldp`/`stp` and inlines small calls, whereas K's `mwide` recomputes `add x6, ...` four times per 16 elements because `Quad.apply` consumes derived addresses on every load/store.
- **How K can beat Rust with the same guarantees:**
  1. Allow **reusable derived addresses** or immediate-offset `ldp`/`stp` to remove redundant address ALU instructions.
  2. Prove **range fusion** (forwarding pass-2 stores directly into pass-3 accumulation) within the abstract model.
  3. Support **inlined machine entries** to eliminate call-boundary overhead at small sizes (257).
