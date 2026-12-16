# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/solvergate68.txt, SHA-256 e7bb2f797d90cf4054344a2ca52fd299a7d065568c558cd3b6d6ea5cd8caceca

**1. Generality-Gate Problem: Bounded Cycle Detection (Floyd)**
*Arguments & semantics:* Immutable `next: &[u32]` (length $n$), `start: u32`, `limit: u64`. Let $t_0=h_0=\text{start}$; for $k\ge 1$, $t_k=\text{next}[t_{k-1}]$, $m_k=\text{next}[h_{k-1}]$, $h_k=\text{next}[m_k]$. Return least $k\in[1,\text{limit}]$ with $t_k=h_k$, `0` if exhausted, or `u64::MAX` if $\text{start}\ge n$, `limit==u64::MAX`, or any evaluated $t_{k-1}, h_{k-1}, m_k\ge n$.
*Dependencies:* Two-speed, data-dependent pointer chasing with non-monotonic reads and per-step dynamic bounds checks—distinct from listed workloads, expressible in ~25 ops.
*Boundary/negative:* $n=0$ (invalid); `limit=0` with $\text{start}<n$ (exhausted, zero reads); self-loop ($k=1$); match at `limit`; `limit=u64::MAX` (invalid); OOB `start`, tortoise, first or second hare hop (reject before dereference).

**2. Revision Critique — Verdict: Revise**
Counting six added ops and one capacity miss against the freeze is disciplined; 475/475 replay and 46/46 oracle checks show parity without claiming proof. Three gaps remain:
- All 17 solver spans are open; without checked witnesses, this is a prototype, not safe native selection.
- Same-author region and Darwin comparator weaken control independence.
- Hardware measurements are pending; no speed claim holds.
Keep the six general ops and negative tests; revise to require an independent comparator author, run the blind generality gate on the frozen ISA, and land checked witnesses first.

**3. Rust Controls & How K Can Beat Rust Safely**
*Challenges:* 13 scalar arguments spill 5 lengths to the stack (the 3 Darwin instructions), skewing ABI cost versus Rust's inlinable slices or structs. Compact/shipping Rust conflates representation with codegen; even the new safe Rust control may underperform unless given `[u64; 4]` rows so LLVM can hoist checks and vectorize `handler`.
*How K can beat safe Rust with equal guarantees:*
- **Data-dependent bounds:** Safe Rust cannot elide checks on indices loaded from `graph`/`edges`; K's immutable-loan witnesses can safely drop all 17 inner-loop checks without `unsafe`.
- **ABI & allocation:** Packing arguments avoids the stack spill; loan disjointness and explicit SIMD registers avoid LLVM alias checks, spills, and brittle auto-vectorization.
