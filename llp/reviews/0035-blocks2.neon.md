# LLP 0035 layout graph review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only review. This fresh packet includes revised sources, test drivers, measurements, limitations, research and proposals. No reviewer saw another response in this round.
**Input:** Laser-Blocks.qIlPzO/panel/blocks2.txt, SHA-256 77eea89b079a44cb8b5321e1aa16603820e323a1180b4d1dd05324a9ca44ad34
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Recommendation:** Keep the narrow `--paged` admission changes (`numeric_row` plus synchronous scalar slices on closed paged owners) and `LayoutGraph` as a **memory experiment only**. Do **not** adopt `--paged` or this port in Exact3, and do **not** pursue all-paged owners as the path to Rust parity.

**Correctness, Ergonomics & Performance:**
The packed ring's cursor arithmetic, rollback on partial run growth, and 62-cell trim invariant (guaranteeing `hole` never holds `head`, `tail`, or live jobs) are sound, and refusal preserves ownership. However, ergonomics regress sharply: authors hand-maintain doubly linked 32-word runs, manual 9-word codecs, unverified status tags (`0..7`), and `RefCell` wrappers—far more fragile than `chunks.rs` or shipping `Pending`. Performance evidence clearly rejects adoption: `kb` loses to shipping Rust on `mixed` (+10.9%) and `burst` (+26.4%), and to matched contiguous Rust (`mc`) on `edges` (+37.6%), `mixed` (+33.5%), `burst` (+25.8%), and `direct` (+156.6%). The only K win (`kc` −23% on `edges`) is algorithmic, not a language advantage (`mc` beats `kc` by 21%).

**Challenging Rust & How K Can Beat It (Without Weakening Guarantees):**
`mc`/`ms` win by inlining, avoiding `RefCell`, and keeping lookup tables contiguous; shipping Rust pays for 32-byte `Release` enums and `LinkedList` nodes. K can beat optimized Rust by: (1) combining Lean-certified check elision with cross-boundary inlining/ThinLTO; (2) coalescing a fragment's full release fanout (space, edges, children) into one boundary call; and (3) splitting hot metadata (`refs`/`id`) from cold 72-byte `Space` payloads while paging *only* the queue.

**High-Priority Issues:**

1. **All-paged penalizes static arenas and disables check elision** *(Adoption blocker; Confidence: High)*
   `--paged` forces all 10 `LayoutGraph` arenas through 2-level indirection and `force_all_checks = true` (200 emitted checks, 0 elided vs. 131/69 in `kc`), even though 9 arenas never `pop()` or shrink (`probe.log`: 114 KiB retained).
   *Decisive test:* Benchmark `kb` with Lean check elision restored against an `extern "C"` no-inline matched Rust control on `edges` and `direct` to isolate boundary, check, and indirection costs.

2. **Unbounded directory copy violates Exact3's spill bound** *(Adoption blocker; Confidence: High)*
   `pages.c.in` doubles a contiguous `LaserPageTable` (16 KiB copy at 1M jobs, O(N)) and retains all `smaller` tables until shrink. Opaque payloads still live in Rust's `Pending`, leaving split ownership and unwind poisoning outside K.
   *Decisive test:* Push 16M jobs in `spike.c` and verify `max_pointer_copy` exceeds Exact3's 4,096-entry bound while retained directory metadata approaches 2× active table size.

3. **Admission and `read_only` inconsistencies in `paged.rs`** *(Experiment blocker; Confidence: High)*
   `paged.rs::check` admits direct nested-record fields (later rejected by `owner.rs::constructor`) and unchecked helper slice element types. `read_only` rejects `SliceLoad`/`SliceReadLe`, forcing `&mut self`/`RefCell`, yet grants `&self` to `lookup` only because it delegates to a helper without checking callee bodies.
   *Decisive test:* Compile a paged owner with (a) a direct nested `Entry` field and (b) `find` inlined into `lookup`; assert inconsistent admission in (a) and loss of `&self` in (b).

4. **Packed-ring complexity belongs in a checked library container** *(Adoption blocker; Confidence: Medium-High)*
   Encoding link words inside `Arena[Cell]` forces manual proofs of wrap, split, and trim invariants.
   *Decisive test:* Compare a fixed-chunk library deque (`chunks.rs` semantics) against `kb` and `mc` on code size, Lean-proven sites, and `direct`/`burst` latency.
