# LLP 0047.010.000, Window permissions — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/permission102.txt, SHA-256 e5480df501b2d2abb60ccbb1c06ca89587790970e20906f3e914c34cc748ea42

## Independent review

**Keep step 1 as a bounded diagnostic experiment.** The predicted acceptance of the original listing and rejection of `99 → 58` follow from the stated permission semantics. Neither establishes machine correctness.

### Correctness and experimental fairness

- The oracle explores the right product state. Freeze the expected corpus size independently. By inspection, the generator should produce 23,421 cases, including 5,181 solver cases.
- The generator emits verdicts alongside checker inputs. Separate them before distribution. Freeze the complete accepted instruction grammar, including ordinary instructions, before either implementation starts.
- The oracle checks branch displacement consistency but does not independently establish every opcode and operand in the supplied binary. Record that correspondence as a trust assumption or independently verify it.
- The generator alone does not exercise stale witnesses, malformed roles, unknown words or out-of-range targets. Require a separate negative suite and independently replay rejecting paths. Include unreachable malformed words and a legal retargeting with an outstanding permission.
- Charge inherited trusted machinery alongside new lines. Give both approaches identical evidence obligations and distinguish witness rejection from rejection of the underlying program.

### First diagnostic

For the original listing, report a concrete existing restriction, for example:

> Branch 125 → 56 enters the interval after row debit 47 through handler initialization 58. The current checker requires fallthrough here. The separate row-permission check found no missing debit.

For the mutation, identify `99 → 58`, the earlier consumption at 58 and the absence of an intervening debit. Never describe permission success as authorization. Preserve independent lifetime failures and existing acceptance behavior.

### Performance

The prepared dense win cannot establish parity with optimized Rust. The adapted skip result and 99.6% budget consumption weaken the skipping hypothesis. Shipping rebuild timing answers a separate integration question.

Try specializing the first sweep using the existing zero-state scan to eliminate redundant old-output loads, then suppress unchanged stores and retain packed storage through the consumer. Preserve self-edge reads, convergence, failure order, partial states and ownership. Give tuned Rust every optimization. Measure paired full-call timings, uncertainty and memory against both optimized and shipping Rust.

Retain portable K, explicit edits, independent oracles, all existing checks and production Rust. No ratification.
