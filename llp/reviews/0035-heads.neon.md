# LLP 0035 interleaved chunk heads — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the replay and proposed prefix trial before comparative timing. Dispositions are in LLP 0035.
**Input:** Laser-Heads.IHbXdn/panel/heads.txt, SHA-256 2b3dbc6341332e1b3d6ecdc3af1f3265a111073f2929cca11efa04cd8274ed87

**Fundamental Concerns**

1. **Unfair comparison: architecture, not call overhead, causes the 2x gap.**
   [observed] Both the K and ticketed Rust ports trail original unticketed Rust by 80–100% in isolated drains; the prior 23% isolated win was 1.65% (`[-7.04, +1.24]`) in full layouts.
   [inferred] Comparing a dual-queue, ticketed, snapshot-validated port against single-queue, unticketed Rust conflates algorithm cost with language speed. Width-4 batching amortizes only K's call boundary—not per-step directory lookups, count updates, or payload moves—so isolated wins will likely stay noise end-to-end.

2. **Split ownership hurts K ergonomics and compounds ABI fragility.**
   [observed] K owns the ring and ticket rules while Rust owns `Directory`, `ClaimSlot` counts, and `payloads`. Each fast path (`complete`, `retire_prefix`, now batch-chunk) passes untyped `Slice[u32]` triples, magic tags, and status codes; Rust mirrors K's guards while K re-validates snapshots.
   [inferred] A third specialized ABI widens the poison/refusal surface and reduces K to a brittle validator.

3. **Correctness traps in lookahead and payload rotation.**
   [observed] `payloads` holds only tags 6 and 10 across `first` and `spilled` deques, while K's ring interleaves scalar tags.
   [inferred] Lookahead past scalar barriers relies on K checking every head, but rotating `first` in-place while `spilled` is non-empty breaks FIFO parity with K's ring (must pop from `first`, push to back of `payloads`). Lookahead must also cap at `first.len()` so one chunk isn't staged twice.

**Recommended Direction**

[inferred] Skip width-4 snapshot batching. First, isolate why the Rust port loses to original Rust by 80% (tickets, dual queues, or lookups) to set a fair baseline. To outperform Rust without weaker guarantees, move hot count/ticket storage and chunk-cursor progression into K's contiguous arena so K executes multi-step drains in-place without `Slice[u32]` marshaling, leaving Rust with cold payloads and callbacks.
