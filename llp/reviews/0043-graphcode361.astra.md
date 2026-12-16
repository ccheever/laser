# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode361.txt, SHA-256 552694bd612d88b55c76a4fb4145746d90900f59181f8295afee45277d836df1

**Remaining blocker — witness replay evidence.** The width test establishes different execution semantics, but never supplies a stale, wrong-width or mismatched zero-site witness. `replay_sized` is absent from the packet. Require negative replay tests before relying on certification.

- **Exposure:** The test loader trusts the module’s own prefix and signatures. Test a consumer with independently pinned expectations against a changed module.
- **Bounds:** Span arithmetic and disjointness look sound. The loader’s `DataView` extends beyond the reserved exchange span. Bound it explicitly.
- **Lifecycle:** The poison test destroys the spilled slot before restart. Exercise restart directly with poisoned, live spilled storage and verify repeated page stability.

**Performance:** K trails Rust by 6.54% per row and 11.54% batched. Rust’s fixed slot, omitted poisoning and different allocator confound attribution. Report paired intervals and peak pages alongside matched controls.

Try compiler-proven single-slot specialization, hoisting invariant checks across checked batches, and probing reusable holes before page growth. Preserve poison precedence, exclusive edits and success-only publication. Keep shipping Rust.
