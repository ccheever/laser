# LLP 0049.015.000, Byte tables — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/tablefix139.txt, SHA-256 75371ab3717da0fc763f29524b502e1bb56293b5b5501fe8639d86ab53fbc992

**Verdict: No blocking bugs.**

### Proof model (`ADD`, high `INS`, `TBL`/`TBX`)
- `shiftedAdd` (`0xffe00000 == 0x8b000000`, `d,a,b < 16`, `bits w 10 6`) restricts to 64-bit LSL; `(x + (y <<< shift)) % 2^64` is exact.
- `RegionCredits` (`w < 2^32`, `0xbfe08c00 == 0x0e000000`, `vec` on `d`, index, and all wrapped table successors; `deps` reading `d` iff `keep`), `RegionBlocks` (`preservesVectorFlags`), and `EditOutcome`/`TableFacts` (snapshot reads, short-form upper-8 zeroing) match Arm64 semantics.
- **Non-blocking nit:** `EditOutcome.lean` decodes `.insert r x lane` with `lane == 1` without `guard (lane < 2)`. Guard `lane < 2` so any future wider `.insert` decoding cannot silently alias `.d[0]`.

### Roles, adjacency & nested tests
- `Program::witness` finds a distinct placement along `v16..v31,v0..v7` after nested substitution, rejecting conflicting/cyclic adjacency while preserving definition-time role checks and use-time physical adjacency/ABI checks.
- **Minor test gap:** Add a nested `use` test that aliases two `in` formals into adjacent table positions (e.g. `use gather dst, x, y, x`).

### Benchmark ABI, pinning & linked image check
- `lookup.lsrm`, `split.lsrm`, and `other.rs` obey the `Row` ABI and AAPCS64 caller-saved register set.
- `linked.py` fixes Mach-O `__TEXT,__text` offset resolution, verifies exact linked bytes/extents, and independently decodes `BL` targets for all four unrolled levels. `run.py` pins `.lean` digests and checks `Order.lean` against the exact linked `lookup.lean`.

### Unresolved claims & Rust challenge
- `Direct.lookupOrder` proves only mask construction, two `ldp`s, and four `tbl`s (caller, loop, averaging, stores, and tail remain outside the proof, as disclosed).
- `rsplit` reuses `tail` (`vqtbl1q_u8`), though `640x384` and `1920x1088` have zero tail.
- `lookup` beats `four`/`split`/`rsplit`/`expert` by 6–19%, confirming `tbl`+pairwise arithmetic—not split widening alone—drove the gain. However, `lookup` **fails** `upper <= 1` against both `paired` (matched ABI) and `tuned` on both large sizes (~1.3–2.9% slower; 3.4–8.8% at `48x32`). Per-row 12-instruction mask synthesis (versus Rust's constant-pool load) and LLVM scheduling explain the loss to `paired`, while `tuned` also eliminates per-row calls.

### Advice
1. Retain `tbl`/`tbx` in the compiler and verifier (sound, general, well-tested).
2. Per the RFC's pre-registered rule, **withdraw `lookup`**, stop instruction expansion for this workload, keep Rust in place, and move to caller/initialization/disjointness costs.
