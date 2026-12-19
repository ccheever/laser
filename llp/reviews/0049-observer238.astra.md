# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observer238.txt, SHA-256 33e171dba70d1574de99010b08d0b17b22527ccade2df446a151284f197c6f69

**Blockers**

- Bind the value grant to the whole exported entry, including retained callees, in the theorem and linked artifact. State explicitly that verification does not establish raw caller obligations. Specify pointer widths, unsigned W lengths, output register (X5 for Lift, X6 for Repair), alignment, nonwrapping spans, frame separation and preservation. Require no view accesses on length mismatch.
- The existing `actual = spec` theorem cannot support differing histories. Require two successful extractions and prove projected equivalence through execution. Refuse unbound samples, malformed arities and missing carries before zero-default evaluation can conceal them.
- For mixed BL, check each retained target, argument convention, W/X alias clobbers, live registers, link and continuation independently of result liveness. Clarify whether a changed guard alone warrants refusal. Equivalent guards should pass under values when every physical access remains authorized.

**Advice**

Lift and Repair, both orders, mixed calls and a frozen-compiler independent transfer are sufficiently general for a first scalar experiment.

Keep unrestricted optimized Rust primary. Add matched scalar Rust to isolate SIMD cost and call-preserving Rust to isolate ABI cost. Report paired uncertainty, branch distributions and memory traffic. No shipping comparison exists here.

Try frameless Lift forwarding the difference directly into subtraction, and Repair selecting both the stored value and accumulation contribution. Benchmark sparse skips against unconditional stores. Later, prove independent modular partial sums and vector groups to challenge optimized Rust.
