# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/regcode80.txt, SHA-256 60800ab0865d79a7c5fbd1e4b3860f3a37336cce8edabb2e06205fcac4e006f3

## Independent review

The tied operands, early-clobber constraints, register enumeration and observer offsets look consistent. The reported passes provide encouraging evidence. Three issues deserve attention before interpreting timings.

### Findings

1. **The timed path remains unverified.** The supplied benchmark still calls `laser_trial(&frame,0,NULL)`. Against the direct leaf, that supplies the wrong register convention. Confirm the revised benchmark uses `physical()` for both modes, checks the linked site and compares complete outputs with observation disabled. A shared instruction address alone does not establish identical argument preparation across modes.

2. **W-result handling needs an explicit contract.** `physical()` returns the entire X register regardless of declared width. The full-width observer comparison is reasonable for checking capture, but the caller must truncate W results before semantic consumption. The packet does not show that conversion. Test a W result aliasing a poisoned input with deliberately nonzero upper bits.

3. **The stress fixture has substantial blind spots.** Its 24 vector bindings repeat four pairs. Swapping identically populated registers would pass even with observation enabled. Generate distinct lane fingerprints for every register. Exercise a separate output register as well as tied outputs.

### Highest-value tests

- Corrupt one unused scalar, one upper vector lane and one poisoned W high half independently. Require entry failure before any storage mutation.
- Mutate each skip instruction, each branch destination and one leaf word independently.
- Alternate observed and unobserved calls on fresh equivalent storage, including invalid geometry, repeated loans and early returns. Keep unrelated integer and SIMD values live across the site to expose missing clobbers.
- Inspect optimized disassembly for duplicated sites, spills, stack alignment and observer-only work surviving the disabled path.

### Rust comparison and optimization

The earlier 8.8–10.4% gap cannot establish adapter cost. Pair frame, direct, optimized safe Rust, equally informed Rust and shipping Rust on identical prepared and end-to-end workloads. Report uncertainty, allocations, stack traffic and the nearly empty leaf control.

K’s strongest opportunity is to derive precise clobbers from the verified instruction stream, eliminate redundant frame materialization and reuse proved geometry facts across passes while retaining dynamic index checks, ownership and fuel guarantees. Measure each change independently. No parity conclusion follows from the current evidence.
