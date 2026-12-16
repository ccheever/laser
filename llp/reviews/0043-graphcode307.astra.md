# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode307.txt, SHA-256 52bf81723fe8f3ed31bf1df3ac245101a8ef62654db541fb7e0b2546f5e77239

**High priority**

- `loan_ends.rs` — `derived` checks only the immediate producer. A `SliceTake` over an unmodelled temporary qualifies, and `Ends::release` can then walk through that temporary and remove its lock. Reproduce at IR level with `root → untracked temporary → take → named view`. Verify the root stays locked after the name dies. The packet doesn’t establish whether this chain is source-reachable.
- `laws.rs` — `release_temp_view` still removes ancestor locks without checking surviving children or the scope floor. Exercise temporary argument and `.len` cleanup with a live sibling. The new release routine’s safeguards don’t cover these paths.
- `laws.rs` — public `check_tier0` supplies empty groups. Recheck the RFC’s accepted `read` function through that entry point. It will revert to lexical checking. Establish whether any production caller repeats ownership checking this way.

**Lifetime and writeback tests**

- `test_views` overwrites `read`’s `buf[0]=1` before observing it, then overwrites `root[0]=3` in the loop. Either write can disappear undetected. Assert each immediately through the owner after release. Likewise inspect the arena owner before `clear()`.
- Add a proof-only invariant using `v.len` with an owner write inside the loop, a nested alias surviving one branch, and terminating match arms with `break`, `continue`, and return. Check both rejection while live and acceptance immediately afterward.
- `Groups::schedule` scans past unconditional exits although `check_stmts` stops. An unreachable trailing `v.len` can prevent an otherwise valid earlier owner write. Test this if unreachable statements survive lowering.

**Records and shifts**

- Add `Pair(right:x,left:bump(edit x:x))` using a scalar edit helper to expose deferred capture of a plain local. Run the reordered trap and edit cases on optimized Wasm too.
- Shift tests only recheck syntax. Execute distinguishing values and cover comments, rewritten identifiers, already-grouped expressions and Beam diagnostics.

**Performance**

No Rust measurements are supplied. Compare equivalent checked Rust and shipping Rust against scoped and named K with identical state, trap order and memory accounting. Investigate eliminating redundant record temporary copies after sequencing and indexing active loans to avoid repeated linear scans. Neither requires weakening ownership guarantees.

Packet-only review. Tests remain unconfirmed.
