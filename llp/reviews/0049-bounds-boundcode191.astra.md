# LLP 0049.015.001, Reusing checked extents across calls — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/boundcode191.txt, SHA-256 fc36cc1afed3d73c5c967710da034c6754d52df4e78d923738e25ba6f1c8767c

**Recommendation — revise before landing.** No new soundness defect is evident in the supplied verifier. Checked arithmetic, original premise indices and independent Lean replay preserve the intended trust boundary.

- **High — the motivating failure remains unexplained.** The reported inline cutpoint lacks `__t0 <= 510`. Its displayed facts admit `table.len=512, __t0=511, __t1.len=1`. No sound witness search can establish the requested bound from those premises. Confirm that the actual search and Lean replay receive the offset postcondition. Require post-change 7/7 replay and both Ibex3 `take` approvals.

- **Medium — verification cost.** `ATTEMPTS` counts calls, not candidate checks. The new loop can attempt nearly 256 certificates per call, cloning multipliers and rebuilding ordered maps each time, before trying an available direct bound. Try the direct bound first. Measure adversarial misses, witness-generation time and Lean replay separately. The reported 47 seconds is almost entirely Lean.

- **Medium — fallback coverage.** The integration test checks approval masks only. Verify generated guards and runtime rejection for `shorter` and `changed`, including forced-check builds. Add a failed candidate followed by a valid candidate and a variable-ID boundary test at 31/32. The `i128::MIN` test flips the required bound direction, so it exits before exercising weight conversion. Supply the matching upper bound.

- **Rust comparison.** Identical archives establish no runtime benefit. Existing integrated K timings remain 3.9–14% slower across reported medians. Rerun paired local, borrowed, matched Rust and shipping Rust workloads after the change, recording uncertainty and memory. Keep Rust in production.

Packet-only review. Post-change results remain unverified.
