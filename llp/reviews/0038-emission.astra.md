# LLP 0038, General glyph emission — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the draft general glyph port, RFC 0038.004 and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Emission.2x3evF/panel/emission.txt, SHA-256 dfbaf64175a1069a1ead6cf9c5b43edf699758db0d92026337f579e6ff181066

## LLP 0038 extension — Revise

Retain the isolated experiment and continue porting after resolving the correctness questions below. Keep shipping Rust in production.

**Experiment blockers**

- Establish that `Phase::EmitGlyphs` cannot begin empty. Previously exhaustion read the last placed glyph. Now it copies an initially zero `gap_after`. Test an empty shaped cell between two text ranges following a nonzero correction, including a poll boundary. Document the exclusion invariant if unreachable.
- Check floating-point contraction in `snap_edges`. With `leading_width = -1`, `share = 0.1`, and `count = 10`, separate operations produce zero while fused multiply-add produces a positive residual that ceilings to one fixed unit. Disabling fast-math alone need not prohibit contraction. Verify generated instructions or enforce separate rounding.
- Clarify failure semantics. A final NaN advance can return `valid = 1` with NaN pen and gap. Test propagation through the next range and publication against shipping Rust. Define validity specifically around required coordinate conversions.

Ownership looks sound. The immutable iterator prefix and disjoint initialized scratch expire before consumption. Preserve that boundary. Test cancellation after glyph 16 of 17 and immediately before exhaustion, checking drops, budget and retained allocations. Lean’s site coverage establishes no new numerical postconditions.

Replace adjacent flags and positional doubles with named correction parameters and distinguish continuation from final results. Centralize fixed-unit conversion. Neither change requires longer mutable loans.

**Adoption blockers**

All twelve sections lose to inline and noninline matched Rust. Direct Rust wins by 53–222% measured as K’s additional time, albeit under one link. Section `ship` is reconstructed Rust. Integrated shipping comparisons show ten layout regressions, nine one-credit regressions and four full regressions. Neither walk nor supplemental full measures emission. Open aligned comparisons establish no parity.

Benchmark actual general-painter traffic under both links, including realistic window cuts, clipping, record construction and cancellation. Measure stack alongside the eight-byte shipping heap premium. Require isolated confirmation of the stated per-workload upper-bound criterion.

Profile a specialized single-glyph path, fuse placement with bounded output construction, and lower proven clamped truncation directly to target instructions. Compare equally optimized Rust variants. Preserve sequential pen additions, final rounding, disjoint loans and exact charging.

## RFC 0038.004 — Keep

The explicit spelling, registry signature, Pilot rounding and C overflow midpoint are appropriate. The 16,777,217-unit example justifies the operation independently of port performance.

No apparent experiment blocker under the specified IEEE assumptions. Before language adoption, record successful compiler-test execution, add signaling-NaN classification and independently specified expected bit patterns, and exercise runtime-supplied operands under both check modes at `-O3`. Document binary32 bit-layout assumptions and distinguish conversion guarantees from Pilot’s intermediate arithmetic behavior.
