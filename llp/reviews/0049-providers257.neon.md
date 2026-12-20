# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/providers257.txt, SHA-256 84768a9d1e13132acb9705ca6708c50f7c4aefd578931404eff0e33f65e49bb6

### Blockers & Semantic Gaps
1. **Unbridged Memory Models**: `ByteLeaf` reads from an immutable `Bytes := Word → UInt8`, while `Journal`/`VMStamp` uses 4-byte-cell `Memory := Word → Word`. `Mount.invoke` ignores `m : Memory` (`fun dest s _ => ...`), and `Loan` never proves `bytes` agrees with `m` or that `ByteLeaf`'s write channel aliases `Journal`'s memory. Disjointness (`Loan.away`) is asserted on addresses, not unified semantics.
2. **Zero Controls on the New Proof Stack**: All 39 `CONTROLS` in `handoff.py` still test `VMStamp` against the mock `provider`. None exercise `ByteLeaf`, `LoopBody`, `ScanLaw`, `RunScan`, or `Mount.Through` (e.g., mutated leaf instructions, `Loan` violations, or `edits` ordering).
3. **Brittle Per-Shape Laws**: `LoopBody` hardcodes two exact instruction schedules (`.laser` period 14, `.matched` period 12) and register assignments. Any compiler scheduling or register-allocation change breaks `Launch`/`Lap` by `rfl`.

### More General Solution & Concrete Tests
- **Generalize**: Unify `Bytes` and `Memory` into a single byte-addressed memory model (with 4-byte little-endian `load`/`store` derived from bytes) so `Mount` needs no unverified `edits` bridge. Replace `LoopBody.Shape` with a symbolic/CFG-level loop invariant over `Route.execute`.
- **Concrete Tests**: Add negative controls in `handoff.py` for: (a) flipping a stop-byte immediate (`34`/`92`) in `leaf_k_a` failing `Lap`; (b) `Loan` with `xs.length = 2^31` or overlapping input/stack slot; (c) an end-to-end `Mount.Through` evaluation test on empty, ASCII, non-ASCII, and stop-at-0 inputs.

### Challenging Rust Comparisons & How K Can Beat Rust
Comparing scalar K (~3.9x shipping) against vectorized shipping/tuned Rust (~0.94–0.96x) only measures scalar vs. SIMD, not K vs. Rust. Both scalar K and matched Rust pay the same FFI/stack-spill tax (`out` slot + status check) and byte-at-a-time loop.

To beat Rust with the same guarantees:
1. **Use `Prefix.contract`'s proved 16-byte chunking**: Lower K's `scan` to verified NEON/SWAR 16-byte loads with a page-safe or scalar tail.
2. **Drop the stack ABI**: Return the packed `u32` in `w0` (no `out` pointer or status spill).
3. **Site-specialize**: Site 1 never uses the ASCII bit; K can specialize out the ASCII tracking entirely at Site 1 while keeping the same certified `Prefix` contract.
