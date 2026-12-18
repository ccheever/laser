# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sourcecode159.txt, SHA-256 1f21e2942f707657e34816ecb5ee31d8bd325887e6090edbce2ea6e7561b34a1

**Medium — Missing semantic counterexamples.** The wrong-comparison test requires “unsolved goals,” which establishes proof failure without establishing disagreement. For `line=[7], used=1, x=7`, prove the regenerated `<` source returns 0 and the linked machine returns 1. Change `hi<=line.len` to `hi<line.len` on the same input and prove `.stuck`. Neither the invariant mutation nor a rejected unsupported translation appears in the supplied tests. Also test a false guard with a false invariant.

**Medium — ABI drift.** `initial` and `output` independently reconstruct register allocation from parameter tags. Clamp’s symmetric `min` cannot detect swapped scalar arguments. Add an asymmetric scalar fixture and an interleaved scalar/view fixture, checking generated slots against the actual ABI planner, including dirty upper W-register bits.

**Medium — Trust boundary.** `Budget::block` and `expr` ignore fields through `..`. Future semantic additions to accepted IR variants could silently escape serialization. Explicitly destructure semantic fields and reject unsupported values. Differentially test Pilot against generated evaluation at arithmetic boundaries, masked shifts and short-circuited traps.

The conditional `Agrees` formulation looks sound within the supplied models. Both successful derivations are required, and `stable` preserves completion. The exporter and ABI interpretation remain trusted.

**Performance.** No timed-shape change supports a speed claim. Compare against optimized Rust `partition_point` with identical guards, duplicates and input distributions. Explore interleaving independent searches to hide load latency while retaining bounds and frame proofs.
