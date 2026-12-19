# LLP 0049.017.012, Composition through a loop — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rankcode225.txt, SHA-256 009516292708c0283a2558ab16db428a28eb741035c069f18a8c4a6439bb4713

**Ranked findings**

1. **High — Source replay has no aggregate work bound.** `sourceTrip` gives both branches the same remaining fuel and duplicates their continuation. Sequential conditionals can generate exponentially many paths within 254 statements, independently of Rust’s 1,024-step machine walk. The heartbeat ceiling limits replay but does not establish the proposed shared budget. Charge source expansion cumulatively and test reconverging branches.

2. **High — Clarify the theorem boundary.** `equivalent` compares two extracted `Trip` models. Correct ANF serialization, symbolic extraction by `sourceTrip` and `explore`, and correspondence between decoded operations and hardware remain trusted. `address` proves conditional arithmetic separately. It is never instantiated by `equivalent`. Connect each modeled access to that lemma before claiming physical address coverage. Allocation extent, alignment, exclusivity and disjoint output storage remain caller obligations.

3. **Medium — Valid source expressions disappear at reentry.** `counted` constructs body and result environments without the view. Consequently `cells.len` resolves during setup but fails in the body or return, despite `term` accepting it. Document this restriction or preserve an immutable original-length binding independently of the changing remainder.

4. **Medium — Harden cut validation.** `Iteration::parse` checks `pc != 0`, while `check_paths` indexes `seen[pc]` before validating the second root. Reject `pc >= graph.len()` explicitly unless label construction already guarantees this. Test an unreferenced trailing label.

**What holds up:** Arbitrary high halves, physical cut-slot separation, restored capabilities, natural remainder induction, current-memory reloads and ordered effects are convincing within the model. Structural equality closes premature prefix returns that Rust reachability alone permits. The caller trial remains separate.

**Rust comparison:** Benchmark optimized iterator and indexed Rust, inspect linked instructions, and separately measure fused integrated Rust. Identify shipping Rust independently if available. Report paired uncertainty, memory and proof costs across lengths and densities. K’s best writer opportunity is a proved advancing pointer with post-indexed stores, eliminating index maintenance while preserving effect order. For the reader, investigate proved conditional selection and independent accumulators against vectorized Rust. Neither improvement establishes parity without measurements.
