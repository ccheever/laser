# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/maxstudy62.txt, SHA-256 6196c802fb2ace32a885b19078e8b4d2d22dc1e7d00a32b89e3a003ba507ccad

### Critique & Challenging the Rust Comparisons

LLP 0046.040 correctly diagnoses why K’s current `unsafe asm block` loses 35–38% on XOR and trails tuned Rust by 12–13%: straight-line 64-word blocks force Clang to marshal registers (`FMOV`/`DUP`/`MOV`/`ZIP1`/`EXT`), re-check slice bounds (`cmp #4`), and own the loop back-edge.

However, the Rust comparisons are confounded. Beating “shipping Rust” by 19% mostly reflects K’s flat layout and carry algorithm, while losing to “tuned Rust” conflates missing K optimizations (no preflight witness, extra conversions, scalar stores) with codegen. Neither Rust baseline combines compact indices, native sets, carry, and first-use accumulation.

**How K can beat tuned Rust with equal or stronger guarantees:** Rust cannot elide indirect-index bounds checks (`incoming.tail(a)`, `edges[k]`) without `unsafe get_unchecked`, cannot pin registers across loop back-edges, and cannot verify that LLVM preserves a schedule after linking. K can beat tuned Rust *without* weakening safety by combining: (1) **validated index witnesses** from `valid()` that eliminate inner-loop checks portably; (2) **whole-loop native units** assembled directly via the system assembler (`.s`→`.o`), bypassing Clang’s register allocator while respecting the no-general-CPU-backend rule; and (3) **machine-checked equivalence and post-link survival**.

---

### Missing Control Dimensions

Beyond LLP 0046.040’s 12-row audit, maximum control requires:
1. **Control-flow & microarchitecture:** loop/branch alignment (`.p2align`), hot/cold layout, fallthrough order, prefetching (`prfm`), and non-temporal stores (`stnp`).
2. **Proof-carrying bounds & aliasing:** turning K’s `edit` exclusivity into guaranteed disjointness (`restrict`/no-alias) and one-time validation tokens so inner loops carry zero dynamic guards.
3. **Linker & binary placement:** preventing ICF/LTO/PLT interference, controlling section placement, and verifying linked instruction survival and zero bridge shuffles.
4. **Incremental proof & disk hygiene:** content-addressed caching so untouched builds pay zero verification or disk cost.

---

### Coherent RFC Sequence

1. **RFC-1: Validation & Disjointness Witnesses (Portable First)**
   Let `valid(graph, edges)` produce a zero-cost linear/refined capability proving index ranges and alignment, plus `edit` disjointness. Elides inner-loop bounds checks in portable K and native bridges alike.
2. **RFC-2: Whole-Loop / Leaf-Function Native Units**
   Extend `unsafe asm` to structured native routines (local labels, branches, loops, multi-destination `edit` stores, explicit ABI/callee-save sets) emitted as `.s` to the host assembler, with a thin C ABI wrapper. Keeps K’s portable body as the semantic spec.
3. **RFC-3: Post-Link Survival & Multi-Target Contract**
   Parameterize the decoder/emitter beyond Arm64 (adding x86-64) and add a fast post-link check asserting exact reachable bytes, alignment, and absence of bridge shuffles.
4. **RFC-4: Tiered Proofs & Content-Addressed Hygiene**
   Four opt-in tiers: `T0` portable (default), `T1` runtime differential (`--check-asm`), `T2` compositional Lean proof (straight-line bitvectors + loop-invariant obligations), `T3` post-link binary witness. Cache proofs by BLAKE3 in an ephemeral LRU cache; zero committed artifacts.

---

### Conflicts & Aggressive Alternatives

- **Conflicts:** Whole-loop assembly resists Clang inlining/LTO and expands Lean’s proof burden from straight-line equivalence to loop invariants and termination. Aggressive alignment/prefetching can regress small inputs.
- **Aggressive Alternative:** Instead of full-function assembly, support **parametric loop-kernel units**—ordinary K owns outer dispatch, while the hot inner loop is a standalone assembled routine accepting base pointers and register-carried state (`v0..v1`), verified compositionally via a single loop-invariant theorem.

---

### Decisive Tests

Run a 4-way matched Ibex3 liveness benchmark (identical layout, indices, carry, and validity): **Portable K+Witnesses**, **Whole-Loop Native K**, **Checked Rust**, and **Tuned Rust**.
- **Pass criteria:** Native K ≤ Tuned Rust latency with full safety guarantees; 0 `FMOV`/`DUP`/`ZIP1` bridge shuffles and 0 inner-loop bounds checks in linked disassembly; `T2`+`T3` green; <5% incremental build overhead on unrelated edits; 0 retained repo bytes.
