# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writerentry88.txt, SHA-256 2e036f34b6ec215df8e8332b5e5dac3647de1d0a7ebff5e6e47e99d273b2460d

**Verdict: revise before building.** Packet-only review, nothing run; this is not ratification.

## Issues, by priority

1. **The ceiling is unestablished.** Removing the second scan bought 1.2–1.8%, yet the gap is 10.9–11.3%. Nothing shows the remainder is bounds evidence rather than fuel metering, `affordable`, the `values[]/ptr[]` call bridge, or C-via-Clang codegen. Count the residual checks in the Arm64 loop and time a test-only build without them first.

2. **The Rust comparisons are not matched.**
   - Specialized Rust consumes a private producer, so input and guarantee both differ: it panics on a bad index, while K returns `ALL` under fuel.
   - The 12.9–13.0% win is on a 97-pass graph. That suggests matched Rust iterates in a poor order, and a worklist or reverse-postorder Rust would likely erase it.
   - The three-pass loss of 5.7–6.4% looks like fixed admission cost.
   - "Rebuilt original" being slower than shipping calls the build into question; pin LTO, PGO, target-cpu and panic mode to the shipping artifact.
   - Ranges this tight on 96 rows need alignment randomization, not just link orders.

3. **The Trial section mixes plan and results.** Figures sit under `[inferred]` with unnamed baselines. "Revise" then asks for the single-producer comparison Trial already required, so that requirement was apparently not met.

4. **Evidence scope is one table, but `valid` is relational over two.** `observe_row` tracks one slot and cursor and applies the sentinel exception to every lane. Edge targets (`h<n`, no sentinel) and `next<=edges.len` have no stated carrier. If the edge loop keeps its checks, say so.

5. **"Retain the original K checks" is ambiguous.** State exactly which checks leave the timed path.

6. **`write_graph` never reserves the graph column.** The excerpt shows no `reserve_graph`, and `push_graph` returns `Full` at capacity. Either callers pre-size (hidden coupling that skews allocation counts) or it fails.

## Simpler routes

- **Evidence as a type.** Make `CheckedView<'a>` the only admissible argument to the private entry. That drops by-name method requests, ordered-input matching and the direct-register replay.
- **Skip the Lean growth model for now.** Lanes are checked against a fixed `n`, and the edge relation is a running state plus a final equality. Fuzzing "`finish()` is `Some` implies `valid()`" covers a test-link trial.

## How K could beat Rust under the same guarantees

Define the guarantee first: no out-of-bounds access, total on all inputs, bounded steps.

- **Check-free indexed loads.** Safe Rust cannot carry "every lane < n and aligned" across a slice boundary; `validated` can.
- **Branchless sentinel.** Have the writer commit an absorbing row so `NONE` needs no test.
- **Order evidence.** Track back-edge count in the writer's state. Acyclic graphs get a single pass with no fixed-point test, so dispatch follows evidence rather than a threshold.
- **Cheaper fuel.** Derive `affordable` in O(1) from the writer's lengths and charge per pass.
- **Layout.** Since the writer owns it, co-locate defs and uses with their rows.
