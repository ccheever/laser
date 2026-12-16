# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/families323.txt, SHA-256 fc5467c1aae58ed359944abda207e568e98432a0a67ad5fece29c6e9288a4d16

Prioritize **indexed field assignment**, then **call-scoped field edits**. Share a typed representation of writable locations across both experiments.

```text
items[group.last].next=index
rows[c.slot].next=c.slot+1
clear(edit n: c.total)
```

Extend the existing assignment lowering to accept field projections as indices and pure arithmetic on the right. Capture the index once, check bounds, evaluate the right side once, then commit. Preserve this trap order even when arithmetic overflows. Keep explicit locals for calls such as `gd_track_max`.

For field arguments, compare copy-in/successful-writeback against a direct exclusive loan. Prefer writeback initially. Evaluate arguments in source order, reserve the writable root at its argument, check contracts against captured values, and commit only on normal return, including `false`. A callee that writes then traps distinguishes the designs. Reject overlapping arguments, intervening resize and `ln_step(edit c:, by: c.pos)` initially.

Track proof identity by resolved root, captured index, field declaration and storage version. Invalidate bounds and location facts across relevant mutations or detach. Require Pilot, native and Lean to agree on observable results and failure paths.

**Falsifying controls:** equal versus distinct bucket indices, stale whole-row replacement, immutable roots, failed preconditions, write-then-trap, and successful increment from 4 to 5. Check retained snapshots after page edits.

Compare optimized Rust direct stores and explicit copies against both K forms. Inspect 12- and 96-byte rows for one check and a field-width store. K could win by reusing proven bounds across stable accesses. Measure paired grid and page workloads, allocations and copied bytes separately. Rust’s typed columns and detach costs confound scalar comparisons.

Defer escaping references, split loans, generic records and adoption.
