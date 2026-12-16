# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode269.txt, SHA-256 81543904e9cf73aac6a7dab1dc794d3d576f72e5462ad90588e228f560092ff3

**Material regression risks**

- **Pilot edit representation** (`eval_builtins.rs`). The new `RowEdit` branch accepts only `Val::Slice`. A previously shared backing represented by `Val::View` would trap on a subsequent legal edit unless materialized first. Test a sequential read then edit of the same storage. The packet does not establish whether that path is reachable.
- **Pilot provenance** (`slice_views.rs`). `make_owned` discards `row_origin` without translating tags. If a forwarded read is materialized before indexing, reordered slots can produce incorrect identities. Prove that path unreachable or preserve provenance.

**Missing evidence**

- The malformed suffix test excludes eager validation, but cannot detect an eager clone. Measure allocations and copied elements across increasing unvisited lengths, excluding explicit entry copies.
- Cache tests cover same-size scalar changes and import ordering. Add origin-only replacement, read/edit/value transitions, and stale provider rejection. Compile combined headers in reverse order too.
- Exercise verification of imported length requirements, caller costs, and two edits where the second fails validation. The two-pass publication structure looks appropriate.

**Performance**

The 6,912 matching calls establish agreement for the one-file control only. Compare optimized sibling K against equivalent checked Rust and shipping Rust with paired timings and memory costs. Cache module indices and precompute validated tag translations while retaining per-load value checks and both boundary guards.

No unconditional wrong-code case is established by this packet.
