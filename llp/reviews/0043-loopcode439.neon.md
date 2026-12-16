# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode439.txt, SHA-256 3751acc2979ef3e5504e65846222d4e6b557da0de68fc2e094fc16f9856d26da

**Remaining blockers**
- `effects.rs`: `walk` and `provider` now enforce unique resolution, dual `no_alloc` declarations, and event order. Minor issue: `walk` clones `path` on every call/import edge; parent-index reconstruction avoids that overhead.
- `object_work.rs`: If a slot owner fails pre-publication, woken waiters drop the lock and stampede Clang without re-coordinating. Calling `create_dir_all` per miss (instead of `open_at`) and 1–8 ms polling add unnecessary latency.

**Measurement challenges**
- Eleven trials cannot clear the RFC’s latency gate: `rank 4 cold` hits an +82.5% wall-time tail, 2-client cold/body runs slow down in median wall time, and `rank 2 warm` regresses +10.5% despite zero Clang calls.
- CPU wins (-35% to -54%) omit proof-replay share, contention-timeout rates, and attribution for warm-path variance.

**Rust comparison & K speedups**
- Deduping per-module Clang spawns is not comparable to `rustc`/`cargo` crate pipelining; K still pays per-client proof replay plus C11 emission and fresh Clang startups.
- Preserving guarantees, K could be faster by:
  1. Skipping redundant full-blob BLAKE3 re-hashing on repeated warm hits within a process (verify once per blob/process).
  2. Eliminating per-module `clang` spawns via direct object/IR emission or a persistent backend.
  3. Replacing 1–8 ms polling with bounded OS waits and pre-creating `object-work` once.
