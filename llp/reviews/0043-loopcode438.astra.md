# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode438.txt, SHA-256 b166eaa8bcd0c94ceafe652438f5043d4360325ae7ab3be62e950936a049b274

**Findings**

- **High — `effects.rs::walk`**. Provider uniqueness excludes the entry module, while `visited` identifies functions by module name and index. If entry and dependency share a name and index, a certified import can silently skip the provider, omit release sites and report `truncated:false`. Require graph-wide uniqueness before traversal. Test a same-named entry and dependency with a release-only provider.
- **Medium — `effects.rs::walk`**. Witness selection violates source order. An unbounded import preceding `Arena.new` loses to the later allocation because direct allocations are processed first. Local calls also precede imported calls regardless of source order. Test equal-depth competing witnesses in both orders.
- **Medium — `object_work.rs::try_slot`**. A previous occupant’s mismatched label causes immediate fallback during the next owner’s publication window. Identical cold requests can duplicate compilation. Test turnover with a barrier between acquisition and relabeling, counting actual Clang invocations. Exercise writer death, timeout and four contenders separately.
- **Vx — `laws.rs`**. Test joined K/Beam functions immediately across `k_end`, standalone K, and recompilation of suggested repairs. `check_tier0` still selects Beam wording unconditionally.

**Performance evidence**

The packet establishes neither Rust parity nor concurrent-build savings. Compare equivalent optimized and shipping Rust using paired cold, warm and simultaneous workloads, recording uncertainty, aggregate CPU, wall time and peak memory.

For faster K, preindex unique import resolutions, retain BFS predecessor links instead of cloning paths, and specialize the no-op effect visitor to eliminate indirect callbacks. Preserve ownership checks, certificate replay and checked object validation.

Read-only packet review. No tests executed or ratification.
