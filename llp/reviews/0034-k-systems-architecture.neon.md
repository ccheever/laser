# LLP 0034 and its ten sub-RFCs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter, google/gemini-4-neon
**Date:** 2026-12-12
**Redacted:** No substantive redactions. Line endings and trailing spaces normalized.
**Method:** One-shot text response without tools. Both rounds covered the full family. Reviewers received the same text within each round. No outside answers were supplied in either prompt.

Round one refers to provisional draft number 0033. Upstream allocated that number separately before publication. The second round uses 0034. The same three-digit suffix always refers to the same proposal. The [research document](../0034-k-systems-architecture.research.md) records author dispositions. The packet digests identify the review inputs in the companion research bundle.

## 2026-12-12 · Pass 1

Input SHA-256 `546510303f74f8d8ad139cf1847072f660e926c71b45781ded45e0b501525d95`

**Overall Decision:** Revise and Gate (conditional accept for a narrowed Stage 1; material objections are ranked below).
**Confidence:** 78/100 (high on internal contradictions, dependency order, and soundness gaps; bounded by text-only access without code or prior LLPs).

**Strengths:** Rigorous epistemic discipline (`[observed]` vs. `[inferred]`, candid caveats on unpinned/concurrent benchmarks); prioritizing a real soundness bug (`certify: no_alloc` bypassed by `ArenaPush` heap growth in experimental K `7c4d640c`); and disciplined falsification gates that defer premature complexity (custom backend in `.009`, raw regions in `.000`, automatic TS lowering in `.002`, syntax compression in `.007`).

**Highest-Priority Implementation:** Fix `.001`’s `ArenaPush` effect-charging bug across direct, wrapped, and separately compiled calls; ship `.000`’s minimal lexical `fixed_arena()` alongside it as the verified replacement; and pull `.004`’s K-to-Beam source-location mapping into Stage 1 ahead of `.007`.

---

### Document Verdicts

- **0033:** Revise sequencing and upstream integration. Cleanly distinguishes experimental K (`7c4d640c`, `d14e09a1`) from upstream (`2c41c448`), but ten RFCs plus a simulated ledger over-stretch scope and invert `.007`/`.004` dependencies.
- **.000:** Narrow and accept Part 1. Lexical fixed arenas are essential; defer persistent region splits and async `Pending` I/O quarantine until real OS I/O requires them.
- **.001:** Accept with revision. Fixing `ArenaPush` and adding transitive effect summaries is top priority, but reconcile `no_alloc` vs. `no_heap` and drop-path effects.
- **.002:** Revise. Good zero-copy skepticism and digest-bound schema, but splitting from upstream Target B’s ABI and assuming confirmable JS view detachment are risky.
- **.003:** Revise and narrow. Shared runtime lengths and lexical `split` are sound, but block backend `restrict`/`noalias` emission until provenance lifetimes are proven.
- **.004:** Split; promote Part 1 (K source/expansion maps) to Stage 1 immediately. Keep Part 2 (direct K parser) and sub-module caching strictly conditional on profiling.
- **.005:** Defer compiler layouts; ship library codecs only. Bundling private AoS/SoA/AoSoA projections with on-disk wire formats conflates unrelated compiler risks.
- **.006:** Defer to Stage 3. `const N` specialization is sensible, but descriptor-polymorphic sharing plus an 8-version budget is premature before multi-client duplication is measured.
- **.007:** Accept read-only queries after `.004` source maps; defer edit previews. Testing queries against syntax compression is smart, but the 24-task trial depends on Stage 2 features.
- **.008:** Revise trust boundary. Independent TypedIR checking is pragmatic, but leaving C emission and Clang outside Lean needs explicit UB-free C-generation constraints.
- **.009:** Accept as a measurement gate. Properly defends `NOT-DOING.md` and upstream Phase 18 (`136.98 ms`); do not start template codegen speculatively.

---

### Ranked Fundamental Concerns

1. **Stage 1/2 Dependency Inversion (`.007` vs. `.004`, `.002`, `.008`):** `0033` puts `.007` in Stage 1 to report call chains at original K locations and diff lexical parents, yet `.004` (Stage 2) is what preserves K source origins through Beam/owner expansion. `.007`’s 24-task trial also exercises TS migration (`.002`) and optimization (`.008`).
   *Consequence:* Stage 1 `.007` either leaks Beam locations or builds throwaway span hacks, and its trial is confounded.
   *Fix:* Move `.004` Part 1 (source/expansion maps) into Stage 1 before `.007`; ship `.007` read-only queries first and defer edit previews and the 24-task trial until Stage 2 lands.

2. **Experimental K vs. Upstream Fork Risk & Dual-ABI Split (`0033`, `.002`, `.009`):** Experimental K (`7c4d640c`, plus `d14e09a1` for Checked Sums) already differs from upstream (`2c41c448`). `.002` explicitly keeps its typed Ibex schema separate from Target B’s C ABI, while `.004`/`.009` benchmark against upstream Target B’s `136.98 ms` rebuild.
   *Consequence:* Unmergeable fork drift, duplicated ABI/runtime maintenance, and incomparable build measurements.
   *Fix:* Land `.001`, `.000`, and `.003`/`.008` in shared upstream TypedIR/verifier first; unify `.002`’s boundary schema with Target B (or define Target B as a strict subset) instead of maintaining parallel ABIs.

3. **Underspecified Effect/Lifecycle Contract Between `.000` and `.001`:** `.001` introduces `no_heap` (banning alloc, resize, and last-reference `free`) while keeping legacy `no_alloc`, leaving their boundary ambiguous. Meanwhile, `.000` jumps from lexical slices to persistent region splits and async `Pending` quarantine whose teardown releases providers or delays for quiescence.
   *Consequence:* Early-exit drops could silently violate `no_heap` or block; designing async I/O ownership around a simulated ledger risks overfitting the simulator.
   *Fix:* Formally specify `no_alloc` vs. `no_heap`, require provider release paths to declare `.001` effects, and restrict `.000` Stage 1 strictly to lexical fixed arenas.

4. **C-Emission UB Hazard Across `.003` and `.008`:** `.008` validates guarded loops in TypedIR outside Lean, while `.003` considers emitting backend alias assertions (`noalias`/`restrict`), both lowering to C (`laser-emit-c`).
   *Consequence:* Any bug in C emission, ABI checks, or alias scope becomes silent C UB rather than a fail-closed trap.
   *Fix:* Unify loop-invariant and disjointness facts in TypedIR; prohibit `.003` from emitting C `restrict` initially; constrain `.008` to emit UB-free C (unsigned arithmetic, explicit checked fallback) tested under sanitizers.

5. **Unverified Runtime Assumptions & Speculative Scope (`.002`, `.005`, `.006`, `0033`):** `.002`’s zero-copy byte borrows require confirming detachment of all JS aliases—retiring the session otherwise—without establishing that Ibex deterministically detaches subviews. Simultaneously, bundling a synthetic ledger, compiler-managed SoA/AoSoA (`.005`), and descriptor-polymorphic generics (`.006`) dilutes engineering focus.
   *Consequence:* Session-killing borrow failures under normal JS usage and high compiler complexity ahead of proven Exact3 demand.
   *Fix:* Verify deterministic `ArrayBuffer`/subview detachment in Ibex before promising zero-copy borrows (defaulting to reported copies if unconfirmable); hard-gate `.005` compiler layouts and `.006` on post-Stage-2 bottlenecks.

---

### Open Questions & Next Step

**Open Questions:**
1. Does upstream (`2c41c448`) share experimental K’s `ArenaPush` bug, and what is the merge strategy between `7c4d640c` and upstream?
2. Can Ibex3 deterministically detach borrowed `Uint8Array` views and nested subviews on exception?
3. How do `no_alloc` and `no_heap` relate to existing upstream Beam contracts and implicit drop glue?
4. Which real Exact3 or production workload (beyond the synthetic ledger) needs `.000`’s async quarantine or `.005`’s `Columns`/`Blocks`?

**Next Step:** Freeze Stage 2–3 RFCs; land one vertical slice on shared TypedIR/verifier implementing `.001`’s `ArenaPush` fix + transitive effects, `.000`’s lexical `fixed_arena()`, and `.004`’s K source-map origins, validated by the `256`/`2,048`-byte witness and an idle rerun of the UTF-16/Exact3 benchmarks.

## 2026-12-12 · Pass 2

Input SHA-256 `a100a7096e6575c0d6eab361fdabcfac0aa4655b5f2f9715ca806d408c1f8c9d`

### Overall Decision & Confidence
**Decision:** **Approve Stage 1 with revisions; Defer Stages 2–3 pending Stage 1 gates.**
**Confidence:** **85 / 100**

**Strengths:** The family exhibits unusual engineering discipline: clear `[observed]`/`[inferred]` epistemic tagging, explicit separation of the experimental K snapshot (`7c4d640c`, based on `c24467d2`) from upstream (`2c41c448`, `dd2d3040`), strict preservation of existing scope fences, and concrete falsification criteria. Grounding the roadmap in a verified `no_alloc` soundness bug reproduced across both K and upstream prevents speculative design.

**Highest-Priority Implementation:** Rebase K onto upstream (`dd2d3040`+), fix the `ArenaPush`/primitive effect-checking bug and CLI verdict mismatch (`.001`), and ship lexical `FixedArena[u32]` (`.000`) together so broken callers immediately have a certified non-allocating replacement.

---

### Document Verdicts
* **`0034` — Approve with revisions:** Strong umbrella framing and empirical grounding, but its crash-recovery ledger scope conflicts with `.000`’s anti-simulator rule and oversells borrowed-view gains before `.002` proves Ibex3 loan safety.
* **`.000` — Approve Stage 1; Defer extensions:** Lexical `FixedArena[u32]` is well-scoped and urgent. Persistent splits and async I/O quarantine belong in a separate future RFC once real host demand exists.
* **`.001` — Approve with revisions:** Essential soundness fix. Needs static runtime-symbol auditing alongside dynamic allocator counters so untested branches cannot slip past certification.
* **`.002` — Revise before Stage 2:** Sound safety posture (copy-by-default, digest binding, no new C ABI), but must gate implementation on proving whether Ibex3 can actually enforce full subview/closure revocation.
* **`.003` — Approve Stage 1; Defer backend hints:** Keeping `split` and shared `Slice[T, n]` as TypedIR-only facts without emitting `restrict` is smart. Deferring `Index[n]` and multidimensional shapes is justified.
* **`.004` — Approve Stage 1:** Carrying K source maps through Beam expansion first—while gating a direct parser and fine-grained caching on measured bottlenecks—avoids premature compiler duplication.
* **`.005` — Approve as deferred (no material objection):** Starting with an ordinary library page codec and gating compiler SoA/AoSoA layouts on handwritten benchmarks plus `.006` is appropriately conservative.
* **`.006` — Approve as deferred (no material objection):** Starting with constant capacity parameters (`const N`), deterministic definition-site specialization policies, and report-only budgets avoids monomorphization bloat.
* **`.007` — Revise trial design:** Read-only semantic queries on K source maps are high-leverage and should ship in Stage 1, but the 24-task evaluation is over-fragmented and unnecessarily blocked on `.002`/`.008`.
* **`.008` — Approve with tighter trust labels:** Validating loop guards via a separate fail-closed checker is an improvement, but a trusted Rust checker must remain visibly distinct from Lean proofs and cannot alone authorize alias hints.
* **`.009` — Approve with lighter initial protocol:** Correctly protects upstream Target B thresholds from K bridge noise and prioritizes PCH/object reuse over a custom backend, though the 200-sample p95 protocol is premature before coarse phase attribution.

---

### Fundamental Concerns (Ranked)

1. **Upstream vs. Experimental K Drift (`0034`, `.001`, `.004`, `.009`)**
   * *Concern:* Experimental K (`7c4d640c`) already trails upstream (`dd2d3040`) on verifier CLI verdicts, while `.004` contemplates a K-specific parser and `.009` establishes K-only baselines. Building ten RFCs on a stale snapshot contradicts `0034`’s goal to avoid a semantic fork.
   * *Consequence:* Divergent verification verdicts, painful rebases, and double maintenance across shared compiler layers.
   * *Fix:* Rebase K onto latest upstream before starting Stage 1. Land shared verifier, `FixedArena`, shape, and guard-checker changes directly upstream; confine K-only experiments to source maps, UX, and bridge packaging.

2. **Cross-RFC Scope Bloat and Simulator Conflict (`0034`, `.000`, `.003`, `.005`, `.006`)**
   * *Concern:* `0034` defines a multi-fault transfer ledger with simulated async durability as a core acceptance fixture, directly conflicting with `.000`’s own rule that *"a simulator alone cannot justify a new language feature."* Hidden dependencies also tangle stages (`.000` persistent splits rely on `.003` intervals; `.005` blocks rely on `.006` const params).
   * *Consequence:* Language features like async page quarantine get designed around a toy simulator instead of Exact3, delaying Stage 1 delivery.
   * *Fix:* Strip async transfer/quarantine from `.000` until a real host client requires it. Keep the ledger strictly synchronous as a library-level stress test of `.000` + `.005` codecs, not a driver of new language semantics.

3. **Silent TCB Expansion in Verification and Optimization (`.001`, `.008`, `.003`)**
   * *Concern:* `.001` validates its primitive effect table using dynamic allocator counters, which only prove absence of allocation on executed paths. `.008` introduces an unmechanized Rust checker to validate loop optimizations, and `.003` treats `.008` as the future gate for emitting C `restrict` / alias metadata.
   * *Consequence:* The trusted computing base quietly shifts into three unproved Rust components (effect table, loop checker, C emitter) while outputs risk blurring Lean-proved guarantees with trusted heuristics.
   * *Fix:* Pair `.001`’s runtime counters with a static audit/link check verifying `no_alloc` translation units cannot reach heap symbols in `rt_h.rs`. Label `.008` outputs explicitly as `trusted_opt` (never `proved`), and forbid `.003` from emitting `restrict` until formal provenance semantics exist.

4. **Performance vs. Safety Contradiction at the Ibex3 Boundary (`.002` vs. `0034`)**
   * *Concern:* `0034`’s boundary case rests on low-overhead borrowed views (`TS -> K`), yet `.002` defaults to copying unless the runtime guarantees read-only attachment and full revocation across nested subviews and captured closures—a property not yet established across Ibex3.
   * *Consequence:* Stage 2 either degrades to copies (undermining Exact3 batching gains) or enables loans on unsound runtime assumptions.
   * *Fix:* Run the Ibex3 revocation/detachment stress audit as a hard entry gate *before* designing `.002` schemas, and benchmark copy vs. borrow on real Exact3 payload distributions.

5. **Misaligned Experimental Design in Tooling and Build Trials (`.007`, `.009`)**
   * *Concern:* `.007` blocks its trial on `.002`/`.008` and splits 24 tasks across six categories and multiple models (too noisy for a 20% token target). `.009` specifies 200 samples per arm across multiple edit classes and workloads, risking measurement paralysis when Phase 18 already achieves 136.98 ms.
   * *Consequence:* Delayed feedback on high-ROI agent queries and excessive benchmarking overhead.
   * *Fix:* Run `.007`’s pilot immediately after Stage 1 using 12–16 focused verification/ownership tasks on one primary model. In `.009`, gather 10–30 phase-attributed runs first; trigger the 200-sample p95 protocol only if medians approach a scope-fence threshold.

---

### Open Questions & Next Step
**Open Questions:**
1. How many existing Exact3 and upstream certified functions fail once `ArenaPush` is conservatively charged, and can all immediate clients use typed `FixedArena[T]`?
2. Does current Ibex3 actually support revoking all nested subviews and closure captures on exit/exception, or must Stage 2 budget for copies?

**Next Step:** Rebase K onto upstream `dd2d3040`+, land `.001`’s verifier/CLI fix plus `.000`’s `FixedArena[u32]` and `.004`/`.007` K source-mapped diagnostics as a single Stage 1 milestone, and publish the certification-fallout count before greenlighting Stage 2.
