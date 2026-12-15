# LLP 0035 break-token ownership — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Breaks.sdJLX4/panel/breaks.txt, SHA-256 `1a8c8ce07ba07c27e85ae1e90fb23cedbe0dab935886541656cf92c22e3af12e`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

### Reassessment
The break-token port shows K can own variable-length byte storage without nested owners or GC, and rollback-before-publication is sound. Yet ergonomics, ownership, and performance regress against Exact3’s Rust interner: K loses by **+16.9%** (8B) and **+301.2%** (257B) directly, and **+87.1%** integrated at 257B, while retaining 54/88 runtime checks and capping buffers at `i32::MAX`. Syntax sufficed except for arena load-modify-store-reload boilerplate in `link` and the `let count = tokens.len` workaround.

### Challenging the Comparison & Path to Beat Rust
The comparison conflates layout, hashing, and boundary costs. Original Rust takes ownership of contiguous `Vec<u8>` (zero-copy insert, word hash), while K copies into 8-byte linked nodes, hashes byte-by-byte, and crosses FFI twice per read. Even against `matched.rs`, K loses 8.1% at 8B from double lookups, `RefCell`, no inlining, and 48B `Token` copies (its 4.1% win at 257B likely reflects `matched.rs` calling `try_reserve(1)` per word).

K can beat `Interner<Vec<u8>>` with all guarantees by eliminating per-token heap allocations: store bytes in a contiguous `Arena[u8]` with `(offset, len)` handles, use word hashing and bitmasking (`& (size - 1)`), expose read-only owner methods, support single-call copy-out, and eliminate the 54 remaining checks in Lean.

### Fundamental Problems & Concrete Tests (Most Serious First)
1. **Linked-word layout and byte hashing (+301% at 257B):** 16B `Word` nodes for 8B payloads double storage and cause pointer chasing alongside serial byte FNV-1a.
   *Test:* Benchmark contiguous `Arena[u8]` + word hash + bitmasking at 8B, 257B, and 4KB against original Rust and a matched contiguous-pool Rust control.
2. **Owner-boundary and mutation overhead (+16.9% / +8.1% at 8B):** Plain owner bindings require `&mut` for reads (forcing `RefCell`), `read` performs two FFI calls and two `by_id` lookups, and arena writes copy whole structs.
   *Test:* Add immutable owner methods and a single-call `copy_or_len`; verify shared reads compile without `RefCell` and re-time 8B direct.
3. **Test-only target and lifetime/domain gaps:** `intern_break` has no production callers in Exact3; K caps buffers at `i32::MAX` and never shrinks retained backing after drain.
   *Test:* Run a high-churn workload (10k × 1KB tokens drained to 10 live) comparing resident memory to Rust, plus a re-entrant read test on `adapter.rs`.
4. **Counted-loop proof friction (`0034.007`):** Because `for i in 0..<tokens.len` already evaluates its bound once at entry, failing Lean cutpoints when `link` takes `edit tokens` is a verifier modeling gap.
   *Test:* Snapshot once-evaluated `for` bounds in lowering/verification; confirm `grow` verifies without `let count` while a shrinking-arena control still rejects `tokens.at(i)`.

### Second Pass, Compiler Changes & Decision
- **Second pass:** Not worth doing as proposed; isolating word hashing on a linked-word list cannot close a 4× gap on a test-only API.
- **Language/compiler:** Add immutable owner methods and `for`-bound snapshotting; keep paged borrows, owner value results, and ThinLTO defaults deferred.
- **Decision:** Keep Rust in Exact3; skip the hash-only retry; test contiguous-arena storage with immutable owner methods on a production workload. **Confidence:** High (0.85).
