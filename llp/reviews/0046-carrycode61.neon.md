# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrycode61.txt, SHA-256 9bd1e96e6e1b55c19ab14594e02369a31291d2a19116e24c3a78637b23029e47

**Compiler & Verification Review (.038, Lean, .039)**

1. **Missing vector-lemma trigger (`proof.rs:223`)**: `vectors` is set from `output_registers()` and specific vector opcodes (`ldr`/`str`/`orr`/`bic`/`eor`), but not `input_registers()`. A block taking paired vector inputs and only extracting lanes via `umov` to scalar outputs leaves `vectors` false, risking missing lemmas.
2. **Untested end-to-end paths**: `carry.lsrk` is only borrow-checked (`direct.rs`), never proved, lowered, or executed in tests. Thus `inline` + tied `v0`/`v1` + 8-field `Row` has no runtime or Lean coverage here. Read-only vector inputs without vector ops/outputs are also untested.
3. **Lowering & proof-script fragility**:
   - `register_block` assumes `args[low]`/`args[high]` are pre-evaluated locals, unchecked locally.
   - `proof.rs` slices `MachineLemmas.lean` on comment markers (`-- Maximum lemmas.`), while `prove.py` concatenates all lemmas unconditionally—creating drift and avoidable Lean parse cost.
4. **Lean model**: `machine` soundly validates complete, distinct, non-leaf `u64` pairs and keys `VectorValue.full` by `(r-16)/2` using `startWord p other` across intervening views. `vWrites` stays unset on entry, matching C constraint selection (`"+&w"` vs `"w"`). No kernel defect found.
5. **`.039` `carry.lsrk` lowering hazard**: Each iteration packs scalars into `kpair`, runs `__asm__ volatile` with a blanket `"memory"` clobber, snapshots `savedv0..3` into an 8-field scalar `Row`, emits 8 scalar stores, and repacks `p..s`. The `"memory"` barrier and `Row` round-trip inhibit register persistence and store coalescing; per-iteration `tail`/`tail_mut` calls retain inner-loop guards.

**Challenging Rust Comparisons & How K Can Beat Rust**

Comparing `carry.lsrk` against optimized/compact Rust is asymmetric in Rust's favor: LLVM auto-vectorizes safe `chunks_exact(4)` Rust into `ldp q`/`bic`/`orr`/`stp q` with zero `"memory"` clobbers, hoisted bounds checks, and native vector carry. On short solver runs (3–4), a `"memory"`-clobbered block with 8 scalar stores and `Row` round-trips will likely trail compact Rust (and even shipping Rust if CFG/handler dispatch dominates).

To beat Rust with identical guarantees:
- **Hoist loop guards** using `invariant i <= n` and `(n & 3) == 0` for a branchless inner loop.
- **Carry a typed 128-bit pair** across iterations instead of unpacking/repacking `Row`.
- **Replace the `"memory"` clobber** with exact `"m"` operands backed by K's disjoint `edit` borrow guarantees, and fold `stp q` stores into the proved block.
