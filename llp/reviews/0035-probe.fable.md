# LLP 0035 combined constraint lookup — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable, Anthropic subscription, high effort, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the combined probe, its measurements and proposed code generation trials in LLP 0035 and 0035.002. Rejection handling and the ID-only experiment followed this review.
**Input:** Laser-Probe.eUc4Wf/panel/probe.txt, SHA-256 eb536337971cdc21f56529cb9e6258b5abbdd00610e26c19d24e9a444f9e2821

**Verdict:** the conclusion (keep as an experiment, production stays Rust) is supported. The proposed follow-up experiment and the Rust headline are not.

**1. The uninitialized-output test targets a function off the measured path.**
- *Observed:* the zero-and-copy assembly comes from the split driver's `laser_space_key` call. The joined path calls `probe`, so `space_key` survives only in the no-cache branch, and no joined-path assembly is shown. Fusion saved about 2.1 µs of 19.0 on hot; 2.7 µs remains against joinedR.
- *Proposal:* disassemble the joined helper first. Zeroing 80 bytes is three stores. Likelier costs (my inference) are ten integer arguments (two spill past x0–x7), four length checks, an exclusive `borrow_mut` plus liveness check for a read-only probe, and encode→unpack→normalize→repack.

**2. Replace the four slices with fixed-size records.**
- *Observed:* host and K duplicate field order, lengths are checked dynamically, and the hash travels in a length-one slice.
- *Proposal:* `probe(in: ProbeIn, edit out: Prepared)` with fixed arrays. Malformed shapes become unrepresentable, the length checks disappear, arguments fit in registers and the generated binding owns field order. Guarantees get stronger.

**3. `NONE` conflates reject with miss.**
- *Observed:* a rejected call returns `NONE` with outputs untouched, and the adapter then hands back the zeroed `Prepared` as a reusable miss key. This is unreachable today only because lengths are literals and `node_flags` is `u8`. The shape test covers K, not the adapter.
- *Proposal:* route rejection through the status the adapter already unwraps, so `Ok` + `NONE` means "outputs fully written". Any uninitialized-output variant needs that full-write contract.

**4. The Rust comparison is selective and confounded.**
- *Observed:*
  - joinedR is not shipping Rust: it is 40.9% slower than original on miss and 21.2% on half, yet 15–31% faster on mixed, edges and burst.
  - joinedK against original on miss is +58.9%, which the draft does not report.
  - Rust gains nothing from fusion: all four targeted brackets include zero.
  - K trails matched Rust by 13–22% on insert, edges, mixed and burst, where joined ≈ split.
- *Inference:* fusion removes boundary cost, not algorithmic cost. The miss regression belongs to the matched-graph design (possibly decode-on-miss), not to K. K's integrated deficit lies outside lookup.
- *Proposal:* report the language gap (K against matched Rust) and the design gap (matched against original) separately. Target insertion next, for example a probe that returns a slot hint so insert and retain skip re-probing, with lookup still taking no hold.

**5. The brackets cannot adjudicate.**
- *Observed:* ranks 5 and 27 of 31 are either a ~71% spread of rounds or a >99.9% sign interval for the median, yet the draft treats "includes zero" as a test. Same-binary brackets span roughly ±4–7%. Early and late medians drift (hot −10.4 → −6.3; miss against original 55.7 → 86.5).
- *Proposal:* state what the interval means (ranks 10 and 22 give about 97%). Count lookups per primary workload to predict the saving, and if it falls below the same-binary floor, use instruction counts instead of wall time. Explain the drift before reusing the harness.
