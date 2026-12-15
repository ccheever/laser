# LLP 0035 interleaved chunk heads — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the replay and proposed prefix trial before comparative timing. Dispositions are in LLP 0035.
**Input:** Laser-Heads.IHbXdn/panel/heads.txt, SHA-256 2b3dbc6341332e1b3d6ecdc3af1f3265a111073f2929cca11efa04cd8274ed87

**Recommendation — proceed with width four as a research experiment. Keep adoption gated on integrated parity with shipping Rust.**

1. **Ownership and queue correspondence.** Observed: K sees scalar tags, while Rust owns the chunk cursors. The proposed gather examines the first deque. Inference: if spill exists, rotating that deque locally could place continuations ahead of older spilled payloads. Require an empty spill chain for the initial experiment, or prove global FIFO equivalence and allocation-free rotation. Test a spill boundary immediately after an accepted prefix, including a callback that inspects subsequent ordering.

2. **Commit semantics and K ergonomics.** Observed: K commits queue mutations before Rust applies counts and advances cursors. The exclusive borrow prevents observation, while the Transfer guard handles interruption. Inference: a flat mutable word slice makes the distinction between immutable identities and writable counts unnecessarily fragile. Prefer a typed borrowed pair representation if existing K permits it. Specify exact shape validation, an unambiguous fatal result distinct from every prefix length, and poison on any failed host revalidation after commitment. Inject failures between individual host writes and rotations. Verify successor ticket availability independently of head survival.

3. **Performance and comparison fairness.** Observed: width four groups 43,311 large-workload steps in 11,599 calls. Width eight reduces calls to 6,131. Earlier equivalent Rust already incurred substantial overhead against shipping Rust. Inference: batching alone may amortize the language boundary while leaving the dominant ownership costs intact. Measure actual accepted widths, speculative reads, ticket writes, trim frequency and cycles per committed step. Give optimized Rust identical staging and lookup opportunities. Include width eight on large.

**Direction.** Exploit the constant queue occupancy of surviving continuations. Prove when one initial trim check suffices across the prefix, then specialize the remaining ring advances while preserving capacity, fuel and failure semantics. This gives K a concrete opportunity to eliminate repeated work without relaxing ownership guarantees.
