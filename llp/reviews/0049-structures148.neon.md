# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/structures148.txt, SHA-256 dc06cd9f11f70dd678f41c82e4ee108ce9e30cfdc591bf6b333f15831835ae43

# Challenge to LLP 0049.017

LLP 0049.017 diagnoses the symptoms accurately—four decisions about one call live in four mismatched scopes—but leaves its core assumption unchallenged: that the **C-ABI function call over raw slices** is the right unit of composition.

Treating raw-slice calls as the boundary guarantees three failures:
1. **Invariant erasure:** Module boundaries discard `a.len == b.len`, `% 3 == 0`, and disjointness, forcing duplicate runtime guards in `score` and `plain` and brittle proof replay.
2. **Decomposition tax:** Calling `plain` twice on `take(3)` and `tail(3)` turns a logical split into two physical call boundaries, blocking fusion and inflating register pressure.
3. **The verification/SIMD trap:** Scalar register-pinned assembly is provable but kills vectorization, while K's autovectorized widening multiply-accumulates (`umull`/`umlal`) cannot be authored or verified directly—explaining why K sits at 1.86× tuned Rust and 2.04× tuned Arm64 on `score`.

Patching more facts onto calls will not close that gap. Below are three fundamentally different units of composition, ordered from conservative to radical.

---

## Proposal — Linear Proof-Carrying Views

**Design.** Make the unit of composition a **View**: a linear/affine capability value that bundles raw pointers, a single shared extent, alignment/modulus invariants, and borrow permissions into a zero-cost ABI struct. Validation happens *once* at the FFI boundary to construct a View; internal helpers accept Views and never re-check invariants. Splitting a View linearly partitions its extent without copying or re-proving length equality.

**Example.**
```k
view Pair3 { a: *const u32, b: *const u32, triples: u32 }
  invariant live(a, 3*triples) && live(b, 3*triples)

pub fn score(a: Slice[u32], b: Slice[u32]) -> Pair:
  let v = Pair3::from_slices(a, b) else return {4, 0}
  if v.triples == 0: return {0, 0}
  let (dc_v, ac_v) = v.split_first() // zero runtime checks
  return {0, plain_v(dc_v) *% 4 +% plain_v(ac_v)}
```

**Where truth lives.** In View constructors (runtime checks at FFI entry) and View combinators (`split_first`, `join`), whose algebraic and memory laws are proven once per View type in Lean—never re-proved per caller.

**Composition.** *Ownership* is linear/affine on the View handle; mutable views (`edit View`) enforce disjointness at split time. *Effects* are qualifiers on View handles. *Proofs* travel as types, eliminating caller-side precondition replay across modules. *Failure* is isolated to View construction; internal calls on valid Views are total. *Implementation* remains ordinary separately compiled K functions lowered to a compact 3-register ABI (`a, b, triples`).

**Cheapness and speed.** Eliminates duplicate length registers, redundant `a.len == b.len` and `% 3` guards, and empty-tail checks inside `plain_v`. Exposing a clean `0..<triples` counted loop lets LLVM autovectorize unencumbered by guard branches, beating matched Rust and closing in on tuned Rust.

**Discriminating experiment.** Implement `plain` and `score` across a module boundary using `Pair3` on all five primary triple sizes. *Positive:* linked Arm64 for `score` contains one entry guard and zero guards inside `plain_v`; swapping `plain_v`'s implementation requires zero caller proof edits. *Negative:* passing mismatched lengths, non-multiples of 3, or swapping `b` for an unlinked slice is rejected at `Pair3::from_slices` or typechecking.

**Relative cost & weaknesses.** Low compiler cost (refines K's type/ABI layer, preserves separate compilation). *Weaknesses:* Risk of nominal View proliferation for niche predicates; still depends on backend autovectorization, so it cannot guarantee matching hand-tuned Arm64 `umlal` schedules or fusing across the two logical calls.

**Rejection criterion.** Reject if internal guards survive in linked `score`, or if `score` at 4,096 triples remains slower than 1.25× tuned Rust.

---

## Proposal — Semantic Kernels with Verified Schedules

**Design.** Split the unit of composition into two orthogonal artifacts: (1) a pure, executable **Semantic Kernel** (ordinary K with no ABI, no placement, and no module-boundary guards) and (2) a composable **Schedule** (a declarative sequence of verified lowering transforms: guard hoisting, inlining, split-fusion, widening SIMD vectorization, and ABI wrapping). Modules organize source code, not optimization boundaries; composition applies schedules to linked kernels before native lowering.

**Example.**
```k
kernel plain(a: Seq[u32], b: Seq[u32]) -> u64:
  sum(i in 0..<a.len) as_u64(a[i]) *% as_u64(b[i])

kernel score(a: Seq[u32], b: Seq[u32]) -> u64:
  if a.len == 0: 0 else plain(a[..3], b[..3]) *% 4 +% plain(a[3..], b[3..])

schedule score_arm64 for score:
  guard(a.len == b.len && a.len % 3 == 0) else return {4, 0}
  inline plain; fuse_weighted_prefix(k=3, w=4)
  vectorize_widen_mac(u32 -> u64, lanes=4, unroll=2)
  export_abi DarwinArm64
```

**Where truth lives.** Functional truth lives in the executable K kernel. Physical truth lives in a small, Lean-verified catalog of schedule combinators (each proved to refine its input IR, including Arm64 widening `umull`/`umlal` lane semantics).

**Composition.** *Proofs* compose mathematically at the kernel level—no compiler-generated worker IDs, step functions, or unfolding lists. *Implementations* compose by chaining schedules (`S2 ∘ S1`) without touching kernel proofs. *Ownership and aliasing* are checked as side conditions of mutating schedule steps (read-only aliasing trivially permits `fuse_weighted_prefix`). *Effects and failure* are explicit schedule stages: validation is hoisted once to the ABI wrapper.

**Cheapness and speed.** Directly attacks the 2.04× gap to tuned Arm64. The programmer keeps the clean two-call `score` source, while the schedule fuses `dc * 4 + ac` into a single vectorized widening-MAC loop with exact unrolling—matching hand-tuned assembly without fragile inline asm.

**Discriminating experiment.** Compile the unchanged two-call `score` kernel with `score_arm64` and a standalone `plain` schedule. *Positive:* identical kernel proof validates both; linked Arm64 emits fused `umull`/`umlal` within 1.10× of tuned Arm64 at 4,096 and 32,768 triples. *Negative:* applying `fuse_weighted_prefix` to a mutating kernel with aliased outputs, or dropping the `% 3` guard, fails schedule checking.

**Relative cost & weaknesses.** High upfront compiler cost (rewrite IR + Lean refinement proofs for SIMD/loop combinators). *Weaknesses:* Weakens opaque separate compilation (cross-module fusion needs kernel IR, not just `.o` files); schedule mismatches can be opaque to debug.

**Rejection criterion.** Reject if a second reduction (`scan`) requires algorithm-specific compiler code, or if scheduled `score` lags tuned Arm64 by >15% at 4,096 triples.

---

## Proposal — Staged Region-Indexed Machine Graphs (Radical)

**Design.** Invert the compilation stack. Instead of compiling high-level K downward and proving facts backward across calls, make the unit of composition a **Staged Machine Graph**: a typed fragment of explicit virtual-ISA scalar and SIMD operations parameterized by compile-time **memory regions** and **exit continuations**. Helpers are compile-time graph morphisms that specialize and splice directly into callers—no runtime call boundary exists unless explicitly marked `@outline` or `@export_abi`.

**Example.**
```k
graph plain[R1, R2](a: Ptr[R1, u32], b: Ptr[R2, u32], n: Reg[u32]) -> Reg[u64]:
  // Explicit typed Arm64-class ops; staged into caller CFG
  let acc = vmov_u64x2(0)
  loop i = 0..<n step 4:
    acc = vumlal_u32(acc, vld_u32x4(a + i), vld_u32x4(b + i))
  return vhadd_u64x2(acc)

@export_abi
graph score(a: Slice[u32], b: Slice[u32]) -> Pair:
  branch (a.len != b.len || a.len % 3 != 0) -> fail: return {4, 0}
  branch (a.len == 0) -> ok: return {0, 0}
  let dc = stage plain(a.ptr, b.ptr, 3)
  let ac = stage plain(a.ptr + 3, b.ptr + 3, a.len - 3)
  return {0, dc *% 4 +% ac}
```

**Where truth lives.** Directly in the typed machine-graph IR: every virtual-ISA op carries an exact Lean bitvector denotation, and region types carry live-extent and alignment facts directly on pointer edges.

**Composition.** *Implementation* composes by compile-time staging (graph splicing and register-class unification), eliminating call overhead and hidden optimizer heuristics. *Ownership* is encoded as region constraints (`R1 ⊥ R2` for writes; unconstrained sharing for reads). *Effects and failure* compose via typed exit continuations (`fail`, `ok`), making partial writes on failure explicit on every edge. *Proofs* compose by graph homomorphism against a Lean specification—bypassed value edges or misbound registers are structurally unrepresentable.

**Cheapness and speed.** Zero abstraction penalty. Challenges handwritten Arm64 directly by making widening vector ops, tail handling, and branchless exits first-class composable units rather than uncheckable inline blobs.

**Discriminating experiment.** Author `plain` and `score` as staged graphs in separate modules targeting Arm64. *Positive:* `score` stages `plain` twice, passes all aliasing/empty/malformed ABI tests, proves functional equivalence to the spec without unfolding generated loops, and hits ≤1.05× tuned Arm64 across primary sizes. *Negative:* swapping `b.ptr` to an out-of-region pointer or dropping a `vumlal` value edge fails graph/Lean verification.

**Relative cost & weaknesses.** Very high authoring and portability cost (per-ISA Lean semantics; low-level syntax; risk of code bloat without disciplined `@outline`). *Weaknesses:* Too low-level for general application logic; viable only as K's verified systems/kernel substrate beneath a higher-level surface.

**Rejection criterion.** Reject if proof authoring exceeds 2× current K effort on `score`, or if staged `score` is slower than 1.05× tuned Arm64 at 4,096 or 32,768 triples.
