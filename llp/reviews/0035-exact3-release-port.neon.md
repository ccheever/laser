# LLP 0035 and its sub-RFCs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter, google/gemini-4-neon, high reasoning effort
**Date:** 2026-12-12
**Redacted:** No substantive redactions. Formatting and trailing whitespace normalized.
**Method:** Text request without tools. All reviewers received the same text independently in each round. The first round covered the research and RFCs .000 and .001. The second covered the revision and all three RFCs, including .002. The target-matched application results and corrected intervals came after the second packet. See the [research](../0035-exact3-release-port.research.md) for dispositions. Packet hashes refer to the companion evidence bundle.

The initial first-round request exhausted its generation budget before a response. The same packet was retried with a larger budget.

## 2026-12-12 · Pass 1

Input SHA-256 `27f0c7535ecfc04623328ecc59143a918ba1af8cbf81cd0cf8f3c3960ed8ed7b`

**Verdicts**
- **LLP 0035 (Research):** Accept findings, **halt queue porting**. Keep `refs`; abandon `release_queue` and `release_windows`.
- **LLP 0035.000 (Paged borrows RFC):** **Reject/Defer.** Expands safety-critical interop surface for a design that remains 25.7% slower.
- **LLP 0035.001 (Named value results RFC):** **Accept in principle, defer implementation.** Sensible ABI alignment, but currently motivated by `transfer`, an artifact of the losing batched queue.

**Fundamental Issues**
1. **False division of ownership:** `release_windows` does not let K own release order. Rust still owns allocation, 4,096-entry spilling (`LinkedList`), destructors, and hot-path cursor mutation, calling K solely for slow-path ring arithmetic (`renew`) at a +3.0%–6.9% tax. Splitting mutable state across FFI degrades safety: Rust directly overwrites `bounds.capacity` in `spill()`, and `ChunkWindow::reserve` increments `live` before writing `Some(work)`—a safe caller dropping the `&mut` desynchronizes cursors and panics `take()`.
2. **RFCs chasing a losing prototype:** Both RFCs optimize `Pending` (`release_queue`), which loses by +34.6% on bursts and +25.7% even when batched. Designing language/compiler features to rescue an uncompetitive architecture risks permanent complexity debt.

**Confusing Convenience with Safety or Speed**
- **0035.000** mistakes fewer FFI crossings for speed and ergonomics for safety. Exposing borrowed slices introduces partial-write hazards on traps, owner poisoning, and host-managed prefetch tails across reentrant callbacks—all while losing on performance.
- **0035.001** legitimately prevents bit-packing bugs (`u64` shifts/masks), but cleaner return types do not make split host/K queues safe or fast.

**Measurement Design**
- **Mismatched baseline:** `refs` compares against an unbounded Rust deque rather than Exact3's bounded spill queue, weakening applicability to the real app.
- **Unreported variance:** Burst control IQR spans −9.2% to +7.4% (median −1.5%), swamping `refs` (−0.4%) and clouding `nospare` (+6.9%). Medians alone are insufficient; report IQRs/CIs for every variant and isolate burst jitter.
- **Partial memory accounting:** Counting only K native ID bytes omits `Vec<Option<Release>>` discriminant overhead (absent a niche) and `LinkedList` allocator metadata.

**Direction & Concrete Next Steps**
1. **Re-benchmark `refs` paired with Exact3's actual bounded Rust queue**, reporting full distributions and end-to-end heap/allocator bytes. If overhead stays within noise, adopt `refs` and leave queuing in Rust.
2. **Drop `release_windows` and `0035.000`**; revisit paged batch borrows only when a surviving K-owned subsystem proves per-call FFI overhead dominates runtime.
3. **Decouple `0035.001` from Exact3.** Implement plain value returns only for a retained owner (e.g., `refs`, directory, or cache), verifying ABI linkage hashing and opaque-ticket isolation without re-porting `Pending`.

**Confidence:** High (85%) on halting queue ports and rejecting 0035.000; medium (70%) on 0035.001 timing, since `fragment_refs.lsrk` and `owner.rs` are not in this packet.

## 2026-12-12 · Pass 2

Input SHA-256 `da5f5da70bfe977a830977892392b6c3f3d7e130ddac6b7fca4a45ecba24b6d3`

### Document Review (No Blanket Ratification)
- **LLP 0035:** Rightly keeps Exact3 on Rust after losses (packed queue +34.6%, planner +11.07%, combined K +9.72% burst). Label shorthand helped modestly, but ergonomics and correctness suffer from duplicated bare `u32` codes (`KEPT`/`LAST`), manual host staging (`let mut next = *refs`), unverified packed-queue trap recovery, fatal host OOM, and uncertified `no_alloc` (0/3).
- **0035.000 (Paged Borrows):** Correctly deferred. Mutable slice loans add trap-poisoning and partial-write hazards without rescuing a slower queue (+25.7% batched).
- **0035.001 (Named Owner Results):** Correctly deferred for paged owners, though ordinary `@export_abi` functions still need exported enums to eliminate bare numeric status codes.
- **0035.002 (Native Boundary):** Catching LLVM's `conflicting target features` missed-inlining remark helps, and keeping native archives default is prudent. Still, the corrected-flag benchmark is unrun, probe disassembly does not prove app-wide inlining, and mixing Clang 22 with rustc's LLVM 23 is brittle.

### Parity Rule, Baselines & Attribution
- **Broken parity rule:** Requiring `high <= 1.00` across 16 simultaneous intervals cannot certify parity (true ratio 1.00); under 1–2.3% Rust-vs-Rust process jitter, Rust itself fails. The gate silently demands a ~3–5% speedup.
- **Confounded baselines:** Shipping Rust uses an unchecked 4-byte `u32`, while K adds reservation checks and an 8-byte `#[repr(C)] Refs` struct. `checked` Rust copies K's padded struct and `Result` wrapper rather than idiomatic code. In `decision.csv`, `checked` explains ~2.3–2.8% of burst slowdown—blaming FFI alone misattributes layout and check costs.

### Diagnostics, Compiler & Speed Lever
- **`else if` diagnostic:** **Justified.** Zero grammar/semantic risk; removes real friction.
- **Broader compiler changes:** **Not justified now.** Neither `.000`/`.001` nor compiler-managed ThinLTO flags have a winning workload or completed evidence.
- **Best speed lever (preserving guarantees):** (1) **Port:** Bit-pack `queued` into bit 31 of `u32` so `Refs` stays 4 bytes in `Pages`. (2) **Codegen:** Emit total (no `Result`/trap wrapper) inlineable scalar functions for proven trap-free `no_gc`/`no_alloc` exports, avoiding fragile cross-compiler LTO.

### Fundamental Problem, Alternative & Gate
- **Fundamental problem:** Porting 5-line refcount arithmetic across FFI while Rust owns containers and destructors mismatches granularity: call/ABI overhead and split invariants outweigh K's value.
- **Simpler alternative:** Keep `fragment_refs` in Rust; port coarser, compute-heavier modules. Reduce jitter via in-process multi-iteration timing, benchmark against idiomatic bit-packed checked Rust, and replace `high <= 1.00` with a pre-registered equivalence bound (or explicitly require beating Rust).
- **Evidence to reconsider:** Verified app-wide inlining plus bit-packed `Refs` achieving low-jitter (`<0.5%` self-noise) `median <= 1.00` on isolated and integrated workloads against shipping and idiomatic checked Rust, with certified `no_alloc`.

**Confidence:** High (0.85) — code, timings, and stats script are inspectable; only the pending ThinLTO rerun is unobserved.
