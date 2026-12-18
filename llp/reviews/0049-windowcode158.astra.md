# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/windowcode158.txt, SHA-256 2c48ab63640d3aa2a4a2082bd48362be540cd1cdac9f94db37094de1270f3e75

**Verdict: land as an inspection experiment after tightening the claims.** I found no concrete instruction-semantics error in the supplied 135 words.

- **ARM model.** CCMP fallback NZCV=2, inverted CSINC aliases, W-register zero extension, ADR byte displacement, scaled addressing, unsigned SIMD comparisons and modular reductions look correct. Document assumptions permitting unaligned vector loads, enabled SIMD and indirect branches without BTI landing-pad enforcement.
- **Termination.** Finite `Runs` to a decoded RET, deterministic transitions and decreasing cascade depth suffice. RET execution remains explicitly excluded. The projected `Live` invariant handles disagreeing CLZ values correctly.
- **Preconditions.** Invalid inputs still require `Input` alignment, extent and separation. State this explicitly. Code/output separation and executable-memory coherence remain unmodeled. `linkedHit` does not expose a register-preservation or access-trace postcondition. Add a corollary restricting reads to initialized prefix addresses.
- **Mutation probes.** Do not expect universal rejection. Flipping bit 21 of `MOVZ W0,#0` preserves the decoded action. Separate exact image identity from semantic layout acceptance. Include accepted aliases and rejected meaningful mutations. For ordering, `[2,0,0,0]`, x=1 gives vector result 3 versus binary result 4.
- **Usefulness.** Replay the reordered linked image unchanged. That demonstrates genuine reuse.

**Performance.** Compare against optimized Rust `partition_point`, equivalent SIMD Rust and shipping Rust under identical guards and ABI costs. Measure paired latency, integrated throughput, uncertainty and footprint across cache regimes and ties. Try issuing independent near loads first and interleaving independent queries while preserving bounds and ownership. Retain Rust until parity is established.
