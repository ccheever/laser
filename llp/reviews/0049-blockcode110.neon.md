# LLP 0049.003, Machine block transfer — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockcode110.txt, SHA-256 1ec84c05cb84366e2b03e81d7095b0e0f82214e3405e5be15c38ce759fc88f94

**Verdict & Blockers**
No soundness blocker prevents keeping `BlockTransfer.lean` as an opt-in proof-reuse experiment. `simulate` soundly handles fuel (`0 < b.after ≤ b.before`), early exits (`run` rejects overshooting `.outside`), universal `Access`, `lr = .outside`, arbitrary `z`/`saved`, and general `ClaimWhere`/`Connected` domains; `dead` hints cannot compromise soundness because `checks` still verifies every span. `transfer/tests.rs` transfers to the actual emitted `Replacement.Direct.trial` and replays `unit`.

**Defects (Prioritized)**
1. **Medium — Over-strict permission equality (`BlockTransfer.lean`: `agree`, `next`)**: Requiring `s.ok = t.ok` instead of `s.ok → t.ok` under universal `acc` unnecessarily rejects dropping speculative or dead reads, even though `meets` is monotone in `ok`.
2. **Medium — Negative-test gaps (`Refusals.lean`, `transfer/tests.rs`)**: All program refusals reduce to `¬ Claim q .all` via `impossible`; none test `assigns`/entry-binding mismatches, `q.layout = false`, `lr ≠ .outside` or `z`/`saved` leakage across cutpoints, or `Connected` (`modes`/`source`) mismatches.
3. **Low — Hint-generator brittleness (`BlockTransfer.lean`: `starts`, `distance`, `bindings`)**:
   - `starts` + `zipWith` pairs PCs by listing order; block reordering or branch removal misaligns/truncates spans.
   - `distance` caps fuel at `code.length`, undercounting spans with repeated helper calls, and stops at branches inside helpers (failing `lr = .outside`).
   - `bindings` only collects `reads`, dropping passthrough or written-only output registers across cutpoints.
4. **Low — Missing RFC assumptions (`llp/0049.003-block-transfer.rfc.md`)**: Undocumented that `s.h = t.h` forbids reordering independent stores to disjoint windows (despite `Caller.separate`), `s.ok = t.ok` forbids dropping speculative reads, `connected` requires definitionally identical caller dispatch (`Direct.caller`), and the frozen model excludes SIMD, byte ops, stack, and ABI registers (`≥16`).

**Challenging Rust Comparisons & Beating Rust**
Comparing against `-O` Rust on 18–25-word scalar loops is unconvincing: LLVM auto-vectorizes, unrolls, and schedules `&mut` slices using no-alias metadata, while shipping Rust guarantees whole-program memory safety rather than a 16-register scalar subset with rigid write-log order.

To beat Rust with the same guarantees, K must exploit proof-carrying optimizations LLVM cannot safely infer: (1) relax `agree` to `s.ok → t.ok` and permit commuting stores across `Caller.separate` windows; (2) extend the decoded model to SIMD/`ldp`-`stp`/unrolled spans so block transfer certifies vectorized schedules; (3) specialize machine code on caller-proved invariants (`EqualLengths`, alignment, disjointness) to eliminate checks and branches while preserving end-to-end `Connected` proofs.
