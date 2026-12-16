# LLP 0045, Ibex3 in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portlang01.txt, SHA-256 ea7e90be6758a877053cde985a7e2d73bd4ebabccf221294c613c2b86d7a33cb

## Independent panel review

**0045.000 — Research LLP · Keep, revise methodology.** The corpus establishes credible demand, especially for windows and table rows. Sample actual eligible expressions and report conversion rates, source savings and changed proof sites. Lexical frequency alone cannot justify grammar complexity. Require equivalent checked lowering before performance experiments.

**.000 — Membership · Revise.** Ordered equalities with stable scalar operands are sound. The immediate blocker is `has_reads`, which can mistake `in (` for a call and change guard selection. Recognize membership before call classification. Specify precedence through the existing parser order and test `not`, mixed connectives and guard-budget boundaries. Require ordinary scalar equality throughout. Explain the 16-item ceiling or remove it.

**.001 — Bounded comparisons · Conditional keep.** The strongest expression proposal. Ascending chains are readable, avoid arithmetic overflow and preserve short-circuit evaluation under the operand restrictions. Expand before guard analysis so both comparisons remain visible to verification. Test proof-budget exhaustion, reversed operand inference, NaN, signed zero and negation. Keep the existing rejection of other chains.

**.002 — Slice windows · Defer as proposed.** A method-shaped call that conditionally skips its second argument introduces a surprising evaluation rule. Restrict count to a stable scalar name or unsigned literal for the experiment. Preserve receiver evaluation, tail validation, loan creation and prefix validation through existing lowering. Test alias conflicts and failure locations. Retain explicit chaining for effectful counts. This resolves the central issue without introducing lazy arguments.

**.003 — Byte-table rows · Keep for trial.** High readability benefit with minimal semantic cost. Validate chunks separately, concatenate decoded bytes and emit one canonical constant. Check aggregate size limits, empty chunks, dedent termination, source mapping and identical checked hashes across row partitions. Verify ROM uniqueness across compilation units.

## Rust comparison

Keep shipping Rust. Equivalent Rust wins reuse by a K/Rust ratio of **1.457** on both workloads. The conversion comparison measures adapter cost. Collection also trades fewer allocations for approximately 31% higher peak requested memory.

Profile generated native code for redundant bounds checks, row initialization, copies and dispatch. Exploit the existing remaining-length proof to eliminate demonstrably redundant checks, specialize generated shape handlers and test direct typed consumption without intermediate rows. Give optimized Rust identical opportunities. Rerun paired section and integrated comparisons against both Rust baselines, reporting uncertainty, stack, scratch and allocation costs. Preserve ownership, differential and proof checks throughout.

**No ratification.**
