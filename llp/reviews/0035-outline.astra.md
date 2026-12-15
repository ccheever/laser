# LLP 0035 outlining dependency handling — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent second design review after screening and before confirmation results.
**Input:** Laser-Hot.oNVwfW/panel/outline.txt, SHA-256 7eb33061a83dca1d955418fafd12ab7a2498b7bfdc60ab40900d4b1f6aaf0e69

## Observations

- The frameless diagnostic improves insertion by 4.40% and all four hold patterns by 5.5–6.8%. Burst and integrated layouts remain unresolved. Neither A nor B independently clears its screen.
- The diagnostic still trails matched Rust by 2.10% on insertion, 14.46% on burst and 109.81% on dense holds. Disabling Rust inlining costs 16.78% on dense holds, explaining only part of that gap.
- Burst reverses the comparison against shipping Rust, where K wins by 16.87%. Shipping Rust also beats K by 5.35% across layouts. The baselines answer materially different questions.
- The diagnostic changes both the calling convention and code placement. Its insertion advantage over B remains unresolved.

## Judgment

**Defer compiler implementation.** The evidence justifies confirmation and a narrowly scoped prototype if confirmation succeeds. It does not establish that frame elimination alone produces the gain. Require an unrelated caller and reproducible integrated benefit before adoption.

The simplest prototype would emit a specialized packed owner entry directly from existing IR, with a compact private helper for the terminal call. Avoid introducing a continuation record or general tail-call transformation. Preserve checked argument evaluation, receiver exclusivity, dependency validation, cleanup and poisoning. Reject cases where reconstructing receiver fields could change their observed values.

**Prioritize burst with cleanup.** Its 65,536 retains all take the short path, yet improving that path barely moves the workload. Profile release, destruction and session-boundary costs separately. Add a Rust diagnostic with equivalent session checks to distinguish mandatory safety costs from avoidable implementation overhead.

K’s strongest demonstrated opportunity is keeping uncommon dependency processing off the common path while retaining every check. The next opportunity is reducing repeated boundary work where exclusive ownership proves it redundant. Keep shipping Rust until both comparisons establish workload-level parity.
