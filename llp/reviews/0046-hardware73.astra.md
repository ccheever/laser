# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hardware73.txt, SHA-256 acbddeab5d3c0882df40368b83a7254ee4d776b012a0db5fd7340f8b3d767aef

**Approve the trial with a stronger independent acceptance gate.** A compiler example is an appropriate boundary. Its sole executable product should be a private, statically linked differential harness. Replay must confer no selection authority.

### General design

Expand each typed operation into a checked entry, its authored instruction and explicit successors. Target checked entries on every edge, including backedges. Recompute branch ranges after expansion and reject overflow. The source graph cap no longer establishes reachability.

Reserve x16/x17 and additional saved registers for immutable buffer descriptors, allowance and temporaries. Keep the body call-free. Use flag-neutral allowance accounting and preserve live NZCV across flag-writing checks. Include both outcomes of conditional branches in liveness.

Check address formation as well as access. A wrapped scaled addition can land inside the correct buffer. Check writeback independently of the accessed interval, permitting legitimate one-past cursors. Reject ambiguous origins.

### Independent linked acceptance

Have a separately implemented decoder consume final executable bytes and reconstruct the expanded control-flow graph. Compare against typed operations independently of the emitter’s encoding and offset tables. Verify:

- Exact authored opcode, operands and order, modulo declared relocation and return adaptation.
- Mandatory allowance and memory checks on every incoming path.
- Scratch isolation, flag restoration, adapter saves and restores, and all failure exits.
- Complete executable coverage, rejecting unexpected instructions, veneers and interior targets.

Bind evidence to the linked bytes, graph, checker version, target and test configuration. Mutate each obligation independently and require rejection before execution.

Freeze the compiler before adding a forward scan and an unrelated algorithm. Test live carry across accesses, partial vector definitions, scaled overflow, second-half pair failures, negative writeback, exhaustion immediately before stores and returns, and solver convergence boundaries. Compare complete buffers and outcomes.

### Faster K and fair evidence

Try dedicating x15 to a reverse definitions cursor, using pre-indexed vector loads and recycling x11 for handler lane edits. This removes one scaled address calculation per row using existing forms. Measure the resulting dependency chain.

Matched Rust remains 2.2–2.4% faster. Give Rust the same cursor optimization and validation facts. Measure guarded overhead separately, then compare equivalent verified implementations across paired independent builds, including integrated time, memory and code size. Retain Rust pending demonstrated parity.
