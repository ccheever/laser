# LLP 0040, Flex line packing and placement — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/placement141.txt, SHA-256 cb18a3d1ac5c0cd8eb3daf92d7934f10061d793c1550c18e772289807699bebd

## Verdict

**Experiment — REVISE and retain.** Continue the experimental port after addressing the correctness and ownership gaps. Keep shipping Rust. Placement141 establishes substantial differential coverage and a clear isolated regression. Neither integrated comparison establishes parity.

**Language change — WITHDRAW for now.** The evidence supports compiler and binding experiments. It does not yet justify new syntax or weaker contracts.

## Correctness and ownership

1. **Make nested preconditions explicit.** `flex_pack` and `flex_flow` accept `count == u64::MAX`, but evenly spaced placement can call `axis_before` with that forbidden count. Test both exported callers, including branches that bypass spacing, under Lean and forced checks. Specify which error wins when overflow and malformed inputs coexist.

2. **Test the checked arithmetic independently.** The matched Rust implementation reproduces K’s prefix algorithm. The randomized generator limits counts to 119 and narrows `extras` and `used` to i32. Add an independent wide-arithmetic oracle covering large counts, rounding boundaries, intermediate overflow and cancellation. Distinguish intentional rejection from shipping release behavior.

3. **Complete the ownership matrix.** The second-sibling probe is valuable. Add synchronous `.ok()?` failures after prebuilt children and partial assembly, packing failure after an earlier line, and cancellation immediately before and after child-answer consumption. Verify exact reference balance, unchanged publication and successful retry. The frame commits both cursors before fallible relative positioning. Demonstrate that refusal makes this state permanently unreachable or defer commitment.

4. **Preserve diagnostic distinctions.** Mapping every K error to `Saturated` conceals contract violations. Retain the underlying category in test diagnostics at minimum.

## Performance and ergonomics

The optimized checked Rust control legitimately benefits from inlining. Add a separately linked, ABI-matched Rust arm to quantify boundary costs while retaining inlined Rust as the competitive target.

Challenge shipping Rust independently with actual synchronous placement and negative-free-space workloads. The reversed fixture combines both flex reversals with RTL and vertical-rl, cancelling both physical reversals. Add cases that exercise each independently. Separate distribution effects and rerun paired integrated measurements on a quieter host.

To beat both controls, hoist invariant axes, packing tags and free-space calculations per line. Generate specialized synchronous and resumable kernels, inline internal helpers, and carry quotient/remainder state across sequential positive-space shares with proved rounding equivalence. Preserve one-credit progress, checked arithmetic and call-scoped loans.

Prototype generated immutable field projections and typed CSS-tag constructors to eliminate repetitive record assembly. Measure stack traffic and code size alongside time and heap usage before proposing a language RFC.
