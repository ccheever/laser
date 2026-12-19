# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/placecode183.txt, SHA-256 919b6f9d0e862ae928a0610a0fd0b93eb70a1951e410f0af23124b8d10f9cd9c

### Correctness & Boundary Issues

1. **Deliberate/blocking bug in `placements.py` (`images`)**: `replace(..., "@export_abi\n", "")` strips `@export_abi` from `walk.lsrk`, but `flow::State::initial` rejects any function with `!f.export_abi`. Entry inspection will fail before any proof or build runs. **Fix:** keep `@export_abi` in `walk.lsrk` and test missing `@export_abi` as a dedicated refusal.
2. **Dropped companion placements (`inspect.rs`)**: `report()` checks `peers` for placements when rejecting proof/bits, but only serializes `placements(&plan, json)` for `main`. A companion `.lsrm` with `place` is silently omitted from the JSON/text evidence. **Fix:** emit placements for `peers` too, or reject `place` in companions.
3. **Placement-to-proof coupling (`Physical.lean`)**: `PlacedCall` checks `p = expected source extra`, which hardcodes `(index=1, root=2, count=3, edit=true)` rather than threading `p.root`/`p.edit` into `Called`. That is acceptable for this single-contract pilot, but do not claim general placement-driven proof generation.
4. **Rust struct assertion scope (`placements.py`)**: `assertions()` checks `size_of`, `align_of`, array stride, and `offset_of!` for K's fields. Padding-free `u32` records prevent hidden Rust fields here, but for any future padded layout, Rust could hide uninspected fields inside K's padding.

### Decisive Tests

- Run `images()` against the real `laser query entry` binary to catch the `@export_abi` strip.
- Inspect a companion `.lsrm` containing `place` and assert it is either reported in JSON or rejected.
- Test `place` on a function with a non-ABI parameter preceding the slice to confirm `State::initial` rejects before any `root` register is reported.

### Rust Comparison & K Speedups

- **Confounded control**: `k` (`twice.lsrm`) is 2× unrolled with hoisted `min(cap, len)` and `ccmp`-fused checks, whereas `matched` (`record_control.rs`) is 1× `scan` behind the C ABI, and `twice` is 2× but inlined with per-step slice bounds checks. Add an ABI-matched 2× Rust control (`matched_twice`) to separate unrolling from ABI/codegen.
- **Faster K without weakening guarantees**: (1) return `u64` in `x0` instead of storing through `out: *mut u64` (avoids store-forwarding latency and drops the `out` disjointness obligation); (2) call the proved body directly instead of branching through `_shape_entry`; (3) software-pipeline the dependent `ldrb`→`ldrb` chain across unrolled iterations.
