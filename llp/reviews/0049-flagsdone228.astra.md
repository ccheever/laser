# LLP 0049.017.012.000, Selecting values across decisions — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/flagsdone228.txt, SHA-256 6be6c910eea9c147a2c5ff31696665046f3cb26dfbe17caba77b49cd668fcdc8

**No compiler correctness blocker found** in the supplied diff against `7c966ffe9`. Final replay remains pending.

**Correctness.** `E.narrow` covers the clipped comparison difference and selected operand directly. `Trace.refines` transports the acyclic observations. `machineValue`, `Trip.transport` and `low_widen` cover counted execution with arbitrary upper halves. `compareLow` independently establishes the architectural Z interpretation. No additional equivalence-theorem dependency is necessary.

Both operands are resolved before destination replacement. Flag lifetime, first-consumer splitting, helper unwinding and cut resets look consistent. The explicit neutral-operator enumeration and simultaneous flag-access rejection address the earlier audit concerns. The revised duplicate-load control preserves outputs while changing the required trace.

**Evidence revision.** `trial.py` proves all eight writer/reader combinations, but `client.rs::PAIRS` executes only five distinct K combinations. Distinguish proof coverage from execution coverage or add the three missing direct-writer combinations to `check()`.

**Performance.** At 4,096 cells and 50% nonzero, weight takes 0.196–0.201× branching chain time, yet 1.706–1.710× unrestricted iterator Rust. Reader-only ratios remain 1.104–1.106× scalar and 3.629–3.660× iterator. No parity or shipping comparison is established.

Retain weight for mixed inputs. Qualify the branch recommendation by measured distribution. Predictable all-zero inputs still favor weight, while all-nonzero inputs favor branching at 4,096 cells.

Next test verified unrolling with independent wrapping partial sums, ordered reads and exact tails. Investigate verified vector reduction under the same observation contract. Record memory and proof costs alongside paired timings.

No ratification.
