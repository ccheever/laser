# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editcode167.txt, SHA-256 b8ccaa50db876d9ec239d178d5cde9b4f25479f45920270f01d8696e1b406e11

**Blocking for ABI certification.** `Wide.Matches` omits the register preservation guarantee that `Edit.Agrees` provides. An implementation could overwrite undeclared `x2` after publishing the correct result and still pass. Require `Frame.check` and compose preservation across the prefix, publication and return suffix.

`Sample.args` initializes `x30` to 999, an unaligned return address. The proof reaches a decoded `RET` but never executes the transfer. This is acceptable for a return-boundary theorem. Avoid claiming successful architectural return.

**Decoding and execution.** I found no incorrect new instruction mask or arithmetic transition by inspection. ADDS carry, shifted ORR, unsigned extended comparison, post-index writeback and eight-byte publication appear correct. The result guard excludes subsequent modeled memory accesses. Generalizing to arbitrary states requires architectural bounds on vector lanes. `lowLane` currently exposes an unrestricted natural.

**Vacuity and coverage.** Phase monotonicity handles both conditional successors and rejects positive-phase indirect jumps. `Mask.reuse` remains conditional on reachability, which `twoVisits` concretely supplies. The retry, large-width and invalid-shape examples strengthen coverage considerably. The supplied material contains neither the mixed-store boundary-load example nor evidence that all four Willow schedules pass. Add negative tests for a backedge into initialization, overlapping output and post-publication loads. I could not verify Lean elaboration without tools.

**Performance.** Unchanged Rust and fixed binaries establish experimental continuity, not parity. Compare against optimized equivalent Rust and shipping Rust using paired timings, uncertainty and memory costs. Compute both twelve-word totals independently, inject the incoming width late, and overlap prefix reconstruction with validation while withholding stores until success. Preserve the ordered-write theorem, retry behavior and ownership checks. Benchmark short inputs, exact fits and early rejection separately before adoption.
