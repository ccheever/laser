# LLP 0047.010.001, Read origin — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observations103.txt, SHA-256 1d6660bf994bdc3a04f79f46d3c4806677907adcad36cbfafb428510a6208923

**Disposition — revise the witness requirements before implementation.** Destination binding closes the fixed-label swap between `after` and `incoming`. Two proof obligations remain underspecified.

- **Entry initialization.** A nonempty, successor-closed table can start with a fabricated live snapshot and address. Consider an entry branch directly to `old`, bypassing `row` and `commit`, with another path reaching both normally. Require inclusion of the canonical initial state at entry for every request, including the outside state for the sequence. Test a forged table that omits only that state.
- **Reachability.** Closure permits extra states at unreachable instructions. Redirect every incoming edge around a claimed load and supply a locally consistent table for the disconnected block. Require independently computed reachability or a checked entry walk for each required site.

The `121 → 73` mutation must fail at `latch` with zero stores. Returning to the forward load through 7 must fail even if the comparison moves out of x9. A same-destination payload swap remains admissible under the stated theorem. Keep these as distinct regression expectations.

**Performance.** The prepared dense win obscures a 32–34% deficit against tuned capped Rust. Full-call K trails specialized Rust by 12–14%. Identify the shipping implementation explicitly. Repeat paired, isolated measurements against shipping and equally specialized Rust, including preparation, retained memory and verification costs.

Try replacing the handler’s lane-selection branch chain with vector lane comparisons and masking, preserving the zero mask for out-of-range lanes. Compare against Rust with the same optimization, retain all checks, and measure handler-heavy and handler-free workloads separately. Keep production unchanged.
