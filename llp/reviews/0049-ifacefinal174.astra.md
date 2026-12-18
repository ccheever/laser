# LLP 0049.017.010, Composing verified programs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacefinal174.txt, SHA-256 deb98ea5b557eb83583f48e15387a07330ed7b8337bb278c7d282345bbee17f8

**Verdict — Keep the six research results at their revised scope.** I found no counterexample to the supplied positive execution theorems. Three evidence gaps remain worth repairing before closing the trials. This review is static, with no compilation or execution.

### Remaining blockers and smallest repairs

**000 — Twin binding.** `Twin.lean` proves distinct site metadata and definitionally identical provider bodies. Consequently, the closed equality could survive accidentally routing both occurrences to `client0`. The earlier abstract probes exercise the original two-site export. Repeat those probes against `open2` with distinguishable operations, or prove universal equality against the original open computation after reindexing. Mutate only the second hook and require rejection. Isolated elaboration and the restricted every-fuel claim otherwise look sound.

**001 — Publication.** `Reads` accepts an externally supplied grant and structural equality of returns. Two identical successes at the same site can therefore represent indistinguishable invocations. Require a fresh logical invocation identifier if claiming historical provenance across such retries. The existing failure theorem needs no such extension because success and failure already distinguish returns. In `retry::cases`, add `[0x70,0,1,255]` to exercise rewriting the saved word with identical bits before failure. The current `[0x70,0,255]` leaves that word untouched. Retain the conditional law and separate arithmetic theorem.

**005 — Replay isolation.** `second_return` reuses one `Trial` across images, leaving previous `.olean` files available. Recompiling the listed modules establishes successful ordinary replay, but clean-directory equivalence remains untested. Allocate a fresh fixture per image and repeat the dropped-import rejection there. Keep grouping withdrawn.

### Scope limits

**002.** `nextCall` genuinely factors repeated invocation. The status mutation refutes `returned` directly. It provides no execution witness for a failing leaf. `lastCall` delegates final status to the application proof.

**003.** The checked projection covers wide moves and immediate additions. Shifted OR remains leaf-only. Conditional selection remains unsupported. Neither warrants widening the caller vocabulary.

**004.** `combined` joins route, consumption and execution on the fixed manual image. `ignored` supplies a persuasive wrong execution. Neither establishes imported source selection or excludes observationally equivalent recomputation generally.

### Performance

Advancing K still loses all four limited-Rust comparisons. A surviving ABI call cannot establish equal status-check costs because Rust returns constant zero. Compile the comparator separately without cross-boundary optimization, inspect both linked call sites, and repeat paired batches with memory measurements.

Try replacing the width rejection with `(n-%1)>=left`, proving equivalence for u32 operands. Also test returning the current PC immediately after the final valid store, eliminating `saved`. Preserve scratch effects, bounds and sentinel behavior. **Rust stays.**
