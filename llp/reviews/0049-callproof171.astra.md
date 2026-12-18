# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callproof171.txt, SHA-256 325b47d47ef25eb2e9711298907eee1520ce3aa3d7bd87569c548bd95622a09d

**No critical soundness defect found in the supplied proof, within its stated partial Arm64 model.** The balanced-frame objection is resolved. The W/X distinction, signed branch displacement checks, actual continuation, restricted consumer reads and materialized output cells address the earlier concerns.

Three findings remain.

1. **High — Inspection succeeds before verification.** `append` exports linked words and emits a Lean theorem without checking their correspondence itself. A corrupted caller can therefore produce successful query output followed by failed Lean compilation. Document this distinction explicitly. Add end-to-end negative tests that mutate linked caller bytes and require verification failure at both placements.

2. **Medium — The exported execution contract understates ABI obligations.** `Run` requires restored SP, FP, LR and final status, but omits nonvolatile GPR/SIMD preservation and the producer’s successful status. `produce` discards the latter despite obtaining it. Expose these facts in a strengthened application theorem. Require a representable, aligned incoming LR before claiming a valid architectural return. The native register checks provide useful supplementary evidence.

3. **Medium — Proof acceptance needs an explicit trust check.** The shown harness checks that axiom reports exist without inspecting their contents. Unless `compile` already enforces an allowlist, reject `sorryAx`, unexpected axioms and unapproved evaluation shortcuts. Keep extraction, symbol association, decoding semantics and image loading in the documented trust boundary.

**Memory:** The separated private frame, ordered edits, full reserved capacity and arbitrary canary are convincing for the four fixtures. The theorem establishes equality of modeled partial memory. Avoid extrapolating to arbitrary allocations.

**Rust:** The sequential oracle and optimized Rust comparison are appropriate correctness controls. Rust source was omitted, so null-pointer handling on rejected inputs remains unverified. No performance or adoption claim is supported.

Recommend retaining the experiment as development evidence pending the unrelated pair and verification checks. Static review only.
