# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/procedures237.txt, SHA-256 1e8b5413794c36c5ca20422efeab58ff48722eee174b33abd603a3f512b503f2

**Blockers**

- `lift` never rereads an edited cell. The second `combine` consumes `w11` directly. Add a workload that reloads `right[i]` after the store. Reject substitution of the original sample even when test values coincide.
- The existing register comparison discards the operands needed for unsigned borrow. Preserve both original extents through `cmp` and prove `index + remaining = original_left ≤ original_right` over naturals on successful header arrivals. Test reversed operands, signed comparison, and symbolic lengths straddling `2³¹`.
- Specify how helper summaries preserve undeclared registers, install the result after clobber invalidation, and bind opaque LR to each call’s successor. Reject a helper writing `w11` during the first `combine`, a return to the other continuation, and a mismatched frame restore on the short-view exit.
- Existing exploration gives both arms the same remaining fuel. Require aggregate accounting if 1,024 steps is a total bound. Test a diamond whose paths individually fit but jointly exceed it.

**Advice**

Compare against optimized Rust free to inline, vectorize and reduce wrapping sums. Inspect generated code. Keep matched out-of-line Rust as a diagnostic and state whether call observations constrain either implementation. Constructed examples establish no shipping comparison or adoption case.

For K, try a pretested loop ending in `subs` and `b.ne` after the last call, then measure register schedules minimizing argument moves. Preserve ordered effects and prove flag provenance.
