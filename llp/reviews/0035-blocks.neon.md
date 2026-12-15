# LLP 0035 layout graph review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent design review of the proposal and the prior implementation before the new experiment. No reviewer saw a peer answer.
**Input:** Laser-Blocks.qIlPzO/panel/blocks.txt, SHA-256 24affba09360583ea8254875dff30c1add95b207d438fd43677aeeb2c8541cb6
**Redacted:** No substantive redactions. Trailing whitespace normalized.

### Recommendation
**Do not pursue `--paged-row` with a 4-level radix tree and doubly-linked swap-remove.** Keep Exact3 on Rust. The proposal solves idle memory retention with the wrong data structure and an invasive, unverified C backend that will worsen K’s existing 20–30% throughput deficit against matched Rust.

### Private Backend & Alternatives
A FIFO only touches its ends; it does not need a 4-level random-access radix tree or a CLI flag (`--paged-row Cell`) that silently rewrites every arena of a named type across helpers. This adds a third arena backend alongside contiguous arenas and `LaserPageView`, expanding the unverified C TCB.

Better alternatives:
1. **Chunked ring/deque** (matching Exact3’s `Pending`, 256–4,096 entries/chunk): O(1) sequential access, zero per-element links, immediate chunk reclamation, and no element relocation.
2. **Explicit storage type or caller-supplied blocks (LLP 0034.000)**: Make block storage visible in K source rather than type-scoped CLI magic.

### Ergonomics, Correctness & Performance
- **Ergonomics:** Type-name CLI selection cannot distinguish two arenas of the same row type and forces error-prone doubly-linked swap-remove (multi-reload load/modify/store sequences) in K.
- **Correctness:** Dense-prefix swap-remove has subtle aliasing edges (`last == head`, `tail`, or `head.next`). Worse, `room()` pre-pushes spare cells onto the tail; on refusal, leftover spares pin newly allocated leaves, breaking reclamation unless rolled back. Crossing the 1,024-byte inline or 256-row leaf boundary on every push/pop will thrash `malloc`/`free`.
- **Performance:** Adding `prev: u32` bloats `Cell` and every pop requires 4–6 radix-tree lookups plus neighbor rewrites, destroying spatial locality.

### Challenging Baselines & How K Could Beat Rust
Matched Rust currently uses a singly-linked `Vec<Cell>` and inlines freely; shipping Rust uses a 32-byte `enum Release` in 4,096-entry `VecDeque` chunks. K’s scalar `work` is 8 bytes (4× denser than shipping Rust’s `Release`), yet K loses by 20–30% due to per-step FFI crossings, `RefCell` borrows, linked-list pointer chasing, and 106 runtime checks.

K can beat optimized Rust without weakening guarantees by: (1) storing 8-byte entries in a power-of-2 chunked ring whose mask bounds Lean certifies to elide checks; (2) batching a fragment’s dependent releases in one call; and (3) eliminating crossing overhead via compatible ThinLTO/inlining.

### Blockers
- **Experiment blockers:** Wrong FIFO representation (radix + swap-remove), `room()` spare-tail conflict on refusal, and boundary-thrashing policy.
- **Adoption blockers:** 20–30% throughput loss vs. matched Rust, unverified C radix TCB, and manual tag/ABI synchronization across K and Rust.

### High-Priority Issues
1. **Locality and throughput regression from radix + swap-remove** *(Confidence: High)*
   *Decisive test:* Benchmark K against a matched Rust chunked ring (`VecDeque` chunks) on burst and mixed workloads; require K ≤ matched Rust before expanding backend support.
2. **Allocation thrashing at inline (1,024B) and leaf (256-row) boundaries** *(Confidence: High)*
   *Decisive test:* Oscillate 10,000 push/pop pairs across depths 64↔65 and 256↔257; count allocator calls and verify bounded churn (e.g., hysteresis retaining one spare leaf).
3. **Swap-remove aliasing and refusal-pinned tail leaves** *(Confidence: High)*
   *Decisive test:* Exhaustively check `len ∈ {1,2,3}` and `last ∈ {head, tail, head.next}` under ASan; inject allocation failure on child 2 of a boundary-crossing parent and assert exact queue preservation with no pinned empty leaf.
4. **Spooky CLI type-selection and unverified 4-level C TCB** *(Confidence: Medium-High)*
   *Decisive test:* Fault-inject every allocation depth across all four radix levels under ASan/UBSan and verify teardown/poisoning; confirm whether a single-level chunked ring eliminates the need for a radix tree entirely.
