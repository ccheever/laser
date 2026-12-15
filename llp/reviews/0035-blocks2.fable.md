# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. This fresh packet includes revised sources, test drivers, measurements, limitations, research and proposals. No reviewer saw another response in this round.
**Input:** Laser-Blocks.qIlPzO/panel/blocks2.txt, SHA-256 77eea89b079a44cb8b5321e1aa16603820e323a1180b4d1dd05324a9ca44ad34
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation (not a ratification).** Keep the admission change on `--paged` and the ring as an opt-in memory experiment once issues 1–2 are closed. Keep Rust in Exact3. Pursue queue reclamation, not this ring as a throughput path. I found no defect reading the ring, allocator or admission code: 62 vacant slots do guarantee an empty run before the reader, and refusal precedes every hold change. The blockers are evidence gaps.

The solid result is memory: 2,096 idle bytes versus 524,288. On time, paged K loses to reclaiming Rust (`ms`) by 20–32% on edges, mixed and burst. The edges win over shipping Rust is the small-table algorithm, which `mc` also has. Layout jobs are unresolved, not at parity: intervals span ±10–20% and `large` is one iteration.

1. **Experiment blocker: the reject surface is unpinned** (high that tests are missing, low that a hole exists). `check` skips every slice parameter before element validation, which only exported methods get. `admitted` walks statements, so any slice-producing expression passed as an argument goes unexamined. Reworked negatives assert bare `is_err()` on IR mutations, hiding which rule fired.
   *Test:* source-level matrix (slice field, return, local, sub-slice argument, wrong mode, bad helper element; slice parameter on `emit_checked_pages`), each failing with a named diagnostic.

2. **Experiment blocker: timing cannot be attributed** (high). `kb` changes paging of all nine arenas, forced checks (200 versus 131) and the ring together. `mc` truncates a Vec and never frees, so it matches `kc`, not `kb`. Direct Rust arms are inlined bare u64 queues; K arms add `advance` dispatch, session checks, 18 receiver pointers and a session per repetition.
   *Test:* K paged/contiguous × forced/elided checks, against Rust `Backend` behind the same out-of-line C ABI with shrinking storage, in long predeclared samples.

3. **Adoption blocker: the motivating bound is not restored** (high). Directory copies scale with block count (16 KB at one million jobs). `no_alloc` drain steps now free a block and a table, unmeasured. Only `cells` shrinks: the probe keeps 114,032 of 130,640 bytes, so eight tables pay for paging (edges +14.5% over `kc`) and reclaim nothing.
   *Test:* 8M-job spike logging maximum bytes moved and freed per step against `Pending`, whole-process idle, and a build paging only `cells`.

4. **Adoption blocker: ergonomics, invariants live in comments** (medium-high). Tags and statuses are duplicated in `take`, link words share the job type, and cursor preconditions and "output invalid after trap" are unenforced.
   *Test:* exhaustive small-state model check (up to four runs, every cursor offset, operation and refusal point) against a VecDeque; rerun it on a checked library deque with head retirement. If that is no slower, drop the ring.

**Where K could beat Rust with guarantees intact:**
- Honor Lean approvals on the paged backend and prove cursor invariants, removing bounds checks safe Rust keeps.
- Add a checked `append_many(Slice[u64])` with one reservation, now expressible.
- Move fragment counts into K so internal runs exceed one.

Give Rust each change too.
