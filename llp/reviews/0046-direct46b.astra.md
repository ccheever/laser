# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46b.txt, SHA-256 7b7125cf83a6009a2f66af25ab2a1b2de7da80009d994ceaace277b2598a9d95

**Remaining blockers are narrow enough to separate the storage experiments from the Arm64 milestone.** Neither requires resolving the existing decoder slowdown first.

### Storage and full rows

- **.000** No remaining design blocker. Check both records independently in K, emitted C and Rust, including array stride and tail padding.
- **.001** Specify sizing-pass failure separately from filling-pass failure. A failed sizing pass performs no writes, whereas a failed fill preserves its decoded prefix. Define count and PC overflow behavior and test native span limits without allocating enormous buffers.
- **.008** Establish that opcode width alone reproduces every applicable decoder error. Include malformed operands if the full decoder validates them. Require direct row writes to initialize every named field, including absent operands, before advancing the committed prefix.
- **.004** Prevent benchmark elimination by making every materialized field observable outside the timed producer. Measure integrated consumption separately. Compare optimized safe Rust with equivalent specialization, direct writes, initialization, checks and allocation reuse. Retain shipping Rust with its actual consumer and allocation policy as a separate baseline. Predeclare primary workloads and the interval estimator.

K’s strongest opportunity is private batch specialization that eliminates the per-row call, temporary and copy while retaining checked decoding. Inspect linked code to establish which costs disappeared. Then test whether one proven remaining-length check can cover all operand reads. Give optimized Rust the same opportunity. Fusion and PC columns can beat shipping costs for eligible consumers without establishing full-row superiority.

### Independent Arm64 milestone

- **.002/.005** Specify an admissible portable population-count implementation under the restricted totality grammar. Test it through the actual validator.
- **.003** Source-only reporting is sufficient for this stage.
- **.006/.007** Explicitly invalidate pointer provenance on every overlapping register write, including `w0`. Require target support for displaced 16-byte loads. Test both short-read failures independently.
- **.009** Verify that the timed bridge actually calls the inspected linked entry. A retained, byte-perfect unused leaf could otherwise pass. Add a deliberately misdirected bridge test.

Precise instruction control remains a valid milestone regardless of speed. Keep trusted execution outside equivalent-guarantee performance claims.
