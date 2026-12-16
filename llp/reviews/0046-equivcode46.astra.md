# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/equivcode46.txt, SHA-256 3bd45b6c078567b6953d693a90e6f788dd7e876c64729c6a62e8044c3942820b

**Review disposition — changes requested.** Packet-only inspection. No execution or ratification.

- **Always-true conclusion.** I found no vacuity in the supplied `agree`. Either failure produces `False`, and `Nat → Word` is inhabited. However, the driver accepts a mutable model and checks axiom names without independently checking the conclusion. A weakened `Equivalent` could pass with permitted axioms. Pin the reviewed specification separately, check the elaborated theorem type against it, and require mutation tests replacing the conclusion with `True`, self-equality and equality of failures.

- **Decoder.** No obvious erroneous mask in the supplied subset. Independently test every fixed bit, reserved encoding, operand field and alias against assembler-produced words. Emphasize UBFM boundaries, EXTR source equality, UMOV lane encoding and CSEL conditions. `reads_nzcv` is silently discarded. Track flag reads and compare them with the declaration.

- **Typed extraction.** `packet` infers parameter kinds from machine footprint. Explicitly validate parameter and return types, immutable byte-view provenance, shift operand types and comparison semantics. Serialize the signature. Both interpreters share `eval`, `Op.apply` and `Rel.test`, so a common semantic mistake can survive equivalence. Differentially test against independent portable K and Arm execution.

- **Offline proof.** `check_axioms` rejects legitimate axiom-free reports. Accept Lean’s exact no-axioms form and retain strict transitive allowlisting. Record extractor binary, driver and toolchain identities. Distinguish unsupported decoding, malformed input, timeout and failed automation. Cover `rev`, `rbit`, `clz`, `cnt`, `addv` and identity-only leaves explicitly.

- **Linked evidence.** `observe` accepts matching sequences without establishing a final Arm64 executable. Validate architecture, image kind and executable section. Report observed words, absolute addresses, symbol-relative offsets and multiplicity. Preserve the caller-verification exclusion.

**Rust comparison.** The packet supplies no timings or parity evidence. Compare equivalent optimized Rust SIMD and shipping Rust independently, including integrated scans, tails, alignment, early exits, paired uncertainty and memory costs. K could win through balanced vector reductions, fewer register moves and hoisted redundant bounds checks while preserving ownership, fuel and exact read bounds. Keep these as experiments. No production change recommended.
