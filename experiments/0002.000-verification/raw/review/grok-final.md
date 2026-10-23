READY

No material defect in the frozen packet. The G01–G04 positive results are real solver proofs of the numeric payload claims, and the lifecycle induction is an internal proof of the abstract protocol only.

The arithmetic arm’s lowering is the one the goals actually use. Signed `>>` is floor division by a concrete power of two, `& 255` is `% 256`, and `^ 128` is the `0..255` flip. G01 is not a tautology of that lowering: it is equality with the big-endian digits of `n+2^63`, including the high-byte bias. G02 is the signed prefix range `[-2^(8k-1), 2^(8k-1)-1]` plus separate multiply-before-add guards. G03/G04 take those proved implications as assumptions and block on `dependency-unproved`, which is why `i*8` stops at G01 instead of producing a later positive result. Stale IR is rejected in `load_ir` by source SHA-256, and the current `run.py` records that from `stale.json` (`binding-rejected`, hash mismatch, no arms), not from the process exit code.

Bitvector G04 being `proved` in `raw/codec-final/original-17.json` is the signed order law. Unsigned `n < m` is false for `n=0`, `m=-1` while the biased bytes are `[128,0,…]` vs `[127,255,…]`. The same run also proved the signed-range guards, which an unsigned reading of those negative bounds cannot do. Checked `+`/`-`/`*` go through a 128-bit operation before the 64-bit result is used. For this codec, logical `>>` then `& 255` at shifts `0,8,…,56` matches arithmetic shift on the emitted byte; G01 is pinned to `Extract` of `n ^ 2^63`.

Lifecycle base, step, and publication queries are the same `step` as the concrete search. The strengthened invariant is 11 checks × (1 base + 7 events) + one G11 edge = 89. Finite bounds are not used as an unbounded lemma. Runtime refinement is not claimed.

No current-file fix beyond the packet was verified. The packet already has the report-status stale check.

Evidence limits: Z3 was not re-run and the SMT2 bodies were not opened; the `proved` statuses are from `raw/codec-final/original-17.json`. The bridge, sema types, and primitive correspondence stay inside the stated trust boundary. Allocation, cursor, heap, and truncation are outside G01–G04. `reuse.synthetic-min` does not replay codec terms. Lifecycle source hashes are not a simulation proof. Arithmetic per-goal `wall_seconds` omit the decomposition lemmas; arm totals include them.
