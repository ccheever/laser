# LLP 0049.016, Value calls and inner loops — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/edgestudy146.txt, SHA-256 c0ff7f78407bbbdc261d0a12ed1e951691dc0637ca3feef7387fe296a0f22e12

**Verdict:** the section names the right two obstacles, but its evidence cannot yet rank the options it lists.

**Comparisons**
- **Shared backend:** Rust and K both end in LLVM, and the matched control was written after K's results. Parity shows the lowering is neutral, not that the code is good. Add a hand-written or non-LLVM reference.
- **No Rust counterpart:** tuned Rust crosses no checked, status-returning boundary, so Wrapper / tuned is unmatched. Add a two-crate Rust control, with and without LTO.
- **32-byte floor:** exact 1.000 ratios between 616- and 396-byte functions suggest a harness floor or cycle quantization. If so, 1.67 is a few cycles over an unknown denominator. Report absolute differences after subtracting an empty call.
- **Assembly:** identical loop words place the 512-byte deficit outside the loop; they do not show equal speed. The untimed 153-versus-154 instruction count shows nothing.

**Direction**
- **Calls:** give each function one private body, with every public entry a shim, instead of today's duplicated value copy. An edge then names the body, and that call site is marked always-inline within the linked group. Convention ambiguity disappears, duplicate `requires` checks fold, and existing leaf demands verify the result.
- **Loops:** add a separate demand whose unit is the innermost back edge enclosing the packets, not the component. Apply `straight` to it unchanged. Report the enclosing component's size and its words outside the loop, so outer costs stay visible.

**Trials**
- **Client:** a non-forwarding client in another module, built three ways: call, inlined edge, hand-merged source. Sweep 32–2,048 bytes over all remainders.
- **Fixtures:** flush path entering mid-loop, exit before the last packet, backend-duplicated inner loop. Add one that flushes every iteration; it should pass yet run slowly, showing words are not speed.

**Speed**
- Diff non-loop instructions against matched Rust at 512 bytes.
- Use vector cleanup instead of per-four-word `odd`.

**Withdraw if**
- the floor-subtracted wrapper cost vanishes once a client does surrounding work;
- inlined differs from hand-merged, or unrelated clients mostly refuse;
- the 512-byte deficit persists after inlining, so the boundary was not the cost;
- any interior-entry fixture passes.
