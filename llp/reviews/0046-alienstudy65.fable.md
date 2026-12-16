# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienstudy65.txt, SHA-256 c79241b6f928a28cd001b28e471d526e50f8cdbf4a45a1985b76a0ea632cd455

**Not ratified.** This review uses the packet only; I did not verify any Alien source.

**Challenges**
- **Wrong lead:** the recommendation leads with a private entry, but the packet's evidence points at the boundary. The indexed solver is 2,080 bytes and 99 branches against 1,212 and 48 unsplit, and the caller rebuilds five end addresses, reloads capacity and moves four lanes after the call. The LLP concedes this only in its last sentence.
- **Proxy metric:** Alien's trial counts instructions, which the LLP itself rejects in favour of total cost. It supports the diagnostic, not the speed claim.
- **Not independent:** Alien's post-allocation checker shares compiler machinery, so "independently recovered" is K's aspiration, not something Alien demonstrates.
- **Rust comparison:** "Rust calling the same instructions" isolates the leaf, so the 17–20% is probably caller codegen. Report target-matched and shipping-default Rust separately. The ratio table arrived without headers, so I cannot read its direction.

**Stronger experiment**
Replace the four sequential rows with a 2×2 of {checks kept, elided} × {boundary kept, fused}, since sequential changes hide the interaction. Run the report-only pass first, weighted by run length, because singleton runs pay the boundary most.

**Beating Rust at equal guarantees**
Safe Rust cannot carry "every row of this view was validated" into data-dependent indexing. It rechecks or uses `unsafe`. K's loan-bound quantified fact, consumed inside a fused scan-and-pass, removes per-access checks with no trust gap. Benchmark against safe Rust, with `get_unchecked` as the ceiling.

**Risk**
Fusion keeps scan state live alongside eight integer and four vector registers. The resulting spills could cost more than the boundary they remove.
