# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port and measurements. No reviewer saw a peer response.
**Input:** Laser-Counts.rPuGc8/panel/counts.txt, SHA-256 4a793d71a7116759d5490b27313dedebbe5ec06381240146f806cd3d2e9a586a
**Redacted:** No substantive redactions. Trailing whitespace normalized.

Packet-only review; nothing executed. "Inferred" marks my own reading.

**Decisions**

- **Keep:** page placement, named `Change` plans, mutation tests and Rust in production. Hold the paired-guard lowering unmerged until finding 1's cases and the previous-compiler differential pass.
- **Storage direction:** change it. Hot per-object counts stay in the host page (22–24% isolated, 5–7% burst, 393 KB less idle in either language, though idle stays twice shipping). Retire the K-owned count table.
- **Next experiment:** before combined insertion, put the Rust graph behind K's generated session ABI and count crossings. The K graph costs 19–28% on edges, mixed and burst, yet edges creates no fragments, so insertion fusion cannot explain it. Landing near `kkp` indicts the boundary; near `rrp`, K codegen and its 140 emitted checks.

**Findings**

1. **Paired guards: trust outruns evidence.** Observed support: one four-function module with identical instructions, plus tests that never pair an ineligible root. Inferred: `live[&a]` indexes unconditionally while `projection()` checks only shape, so unless `read` registers every projection, a projected-local or output-only root panics the compiler. Peers also relax the checked-use restriction that restored the Ibex fixture, and `blob_intern`'s `domain.live>=domain.size` would newly snapshot with no `layout_graph` before/after shown.

2. **Certification depends on `or` operand order.** Observed: comparison-first earns five approvals, `tickets==0 or …` four, yet explicit locals certify the Rust order, so the direct example had to abandon it. The diff notes these projections cannot trap: lift total reads from the conditional half, or make `LEAN_UNTRACKED_FIELD` say "compare first".

3. **Fair for placement, not for language.** K transitions cross an out-of-line fallible boundary while Rust inlines. By my count the section makes 223,920 calls per iteration, so its 183 µs gap is about 0.8 ns per call, and the inlined chapter measured +0.02%. Shipping is the wrong comparator: same-design Rust beats it by 33.6% on edges, K by 20.5%.

4. **"K policy" is now five arithmetic sites.** In `kkp.patch`, `complete` never sees counts, so duplicate accumulation and commit live in handwritten `Writes::stage`, outside any certificate. Refusals all panic, so retry is test-only. Call it certified decisions over host state, not ownership.

**Faster K, same guarantees:** have `complete` return the next head when it is a fragment job. The peek stays non-consuming and borrow-scoped, and `complete` already revalidates origin and ID, so a stale value is refused. That halves drain crossings in fragment runs; expect a few percent, not the gap.

**Confidence:** high on placement and keeping Rust; moderate on finding 1 (`read` not shown); low on the graph gap's cause.
