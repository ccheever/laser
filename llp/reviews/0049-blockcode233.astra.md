# LLP 0049.017.012.000, Independently checked labels — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockcode233.txt, SHA-256 58b69630131c2618b4bdcc4474f4348cb096cd86d5ee796412581f63d692cf17

**Verdict — Continue bounded research only. No ratification.** Static review of the supplied packet. I found no demonstrated semantic counterexample to the termination argument.

**Findings**

- **Proof boundary.** `Blocks.assemble` checks unique PCs but omits structural reachability. Append `orphan: b tail` after `ret`, declaring `orphan` immediately before `tail` with identical bindings and interval. Lean can validate the orphan independently. Rust should reject it. The 256-word and 1,024-step limits similarly depend on the frontend. Test these boundaries explicitly.
- **Caller composition.** `composed` proves abstract wiring. It assumes restoration of the original base and length and forwarding of the writer result. Both machines clobber argument registers. Require tests against actual linked caller instructions, including exhausted length, stale base, wrong result address and substituted branch words.
- **Misleading diagnostics.** `explainEdge` traces speculative failures before `Group.check` tries consuming another source iteration. An eventless incrementing loop with an incorrect index increment can report “no progress” before the actual index mismatch. Report the final failed comparison.

The decreasing rank and fresh header environments look sound. Legacy `Cycle.walk` ignores destinations, but `cycleFor` generates only destination zero. Add regression tests for both legacy replay modes, stale flags, repeated-store rereads, disconnected cycles and exact budget boundaries.

**Performance.** No measurements establish parity. Try two ordered writer iterations per guard and a decrement-and-branch scalar tail. Compare previous K, equivalent optimized Rust, unrestricted Rust, shipping Rust and fused control with paired timings, uncertainty, memory and proof costs. Keep production Rust.
