# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/architecture69.txt, SHA-256 1c8f88118d3470f8e5fcdd1f3332e55acb780261372405f351fe1d2b3619034f

**Challenge to Rust Comparisons & Framing**
The Ibex3 evidence refutes the current framing. Beating shipping Rust by ~25% reflects flat-array layout, not assembly control. Against scheduled safe Rust on identical flat storage, hand assembly gains only 0.3–4% on isolated `rows` and *loses* 2–5% on integrated `live` against compact and prepared Rust. Optimizing an isolated leaf behind an ABI wall cannot beat whole-program Rust.

K can beat safe Rust *with equal guarantees* only when verified invariants cross pass boundaries: fusing construction, validation, scratch initialization, and solving; erasing redundant bounds and zero checks via checked loan witnesses; and choosing custom inter-procedural ABIs and layouts without `unsafe`.

Furthermore, expanding automatic analyzers (like the uncommitted bounded span inference) is the wrong direction: it couples discovery heuristics to soundness, still leaves semantics and termination unproved, and chases an unbounded inference treadmill.

**Architectural Decision: Two Alternatives**
1. **Preferred — Proof-Carrying Native Artifacts (PCNA):** Authors write readable, owned K as the executable spec and portable fallback. Agents supply *both* exact machine bytes (covering whole fused subsystems, layout, and custom ABIs) *and* a checkable proof certificate (cutpoint invariants, K-to-machine simulation, loan footprints, stack/termination bounds). The compiler performs zero discovery; a small, frozen checker validates certificates directly against typed K and final linked bytes. Linear, cached per-artifact checking keeps builds fast while agents pay search costs offline.
2. **Strongest Alternative — Derived Explicitly Scheduled IR (Exo/Halide-style):** Lower K once via semantics-preserving schedule rewrites (fusion, vectorization, register/instruction binding). Correctness is by construction, avoiding hard relational proofs. However, every novel microarchitectural or ABI trick requires extending the rewrite vocabulary—recreating compiler lock-in. Crucially, agents can use derived schedules *externally* to synthesize PCNA code and certificates without bloating the trusted compiler.

**Trusted Boundary**
*Trusted:* K’s typed and ownership semantics, one authoritative ISA decode/step table, the certificate checker, and post-link byte/ABI boundary verification.
*Untrusted:* Agents, inference engines, Clang/LLVM, and portable optimizers.

**Hardest Limitation**
Synthesizing relational equivalence certificates for deeply transformed, stateful subsystems (fused construction plus multi-pass fixed-point loops) is hard; if agents cannot reliably emit certificates without domain-specific proof hacks, PCNA stalls.

**Decisive Ibex3 Experiment**
Specify the entire Ibex3 `live` pipeline (construction, validation, scratch init, `solve`, conversion) as one K boundary. Have an agent emit a fused Arm64 artifact with an independently checked certificate (safety, K-equivalence, linked bytes). Benchmark end-to-end `live` on Mini React and Dashboard across ≥2 link orders against *prepared* and *compact* safe Rust.

**Falsifying Result**
Reject PCNA if the verified fused artifact fails to beat *both* prepared and compact safe Rust on `live` by >5% outside layout/noise intervals, or if certificate checking exceeds 100ms, or if synthesis requires solver-specific rules in the checker.
