# LLP 0038, Isolating run sequences — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.006 and first paired comparison. LLP 0038 records the subsequent revisions and rerun.
**Input:** Laser-Sequence.hRdBA3/panel/sequence.txt, SHA-256 f6e4f9261bf2b85058a353fb375a21367265e0d3c6d80e81a256503185543c2c

### Recommendations
- **LLP 0038 addition**: **Revise** (keep experimental; clarify ownership and benchmark caveats).
- **Sequence resolver port**: **Revise** (keep experimental; do not replace Rust until parity across all 12 primary workloads).
- **Draft 0038.006 (`else if`)**: **Revise** (specify pre-synthesis validation, `SourceMap`, and pass ordering).
- **Candidate rewrite (`candidate.lsrk.in`)**: **Defer** (adopt only after 0038.006 yields byte-identical output).

### Correctness, Suspensions, Ownership & Ergonomics
- **Unicode & invalid inputs**: Standard UAX #9 matches `shipping.rs` (including W5/W6 head-marks and N0 high-word stack/closer links). However, `apply` only falls back for `!matches!(initial, L|R|AL)` or `seq.len() > u32::MAX`:
  1. Neutral `eos` leaves trailing neutral spans unresolved in `SEQ_SPAN`, making `sequence_output` return `seq_bad()` and panic in `advance`.
  2. Unfiltered classes (`BN`, `LRE..PDF`) panic in `sequence_output`, whereas `shipping.rs` keeps them with `delta=0`.
  3. `pack` tags brackets only if `types[i]==ON` pre-W1; overridden `ET/ES/CS` brackets becoming `ON` in W6 are missed in N0.
- **Suspensions & work**: `sequence_room` + `charge!` + `due_chunk` match `shipping.rs` checkpoints exactly, prepaying the 256th step before borrowing; no K loan survives suspension.
- **Ownership & safety**: `research.md` overstates that types/levels stay private until completion: `apply` mutates `types`/`implicit` incrementally across `SEQ_OUTPUT` batches, relying on callers to discard unfinished paragraph buffers on cancel/panic.
- **Ergonomics**: `else if` saves 6 lines/2 indent levels, leaving core K friction (`seq_push` proof helper, manual phase machines, bit-packing) intact.

### Challenging Benchmarks & Speedups
- **vs `ship`**: K fails parity on `short`, `isolates`, `chain` (+7–68%) and `prepare`/`terminators` (+9.7%), grows the future +376 B (+36%), and raises `section` peak heap up to 8× (+12,992 B). `prepare`/`full` vs `ship` also confound earlier K ports (`prior`).
- **vs `aligned`/`abi`**: Wins over `ship` stem from the packed algorithm, not K codegen: `aligned` beats K 12/12 in `section` (+24–43%) and `abi` 11/12 (+7–46%). Still, `matched.rs` omits K's forged-state/bounds checks, inflating the gap.
- **Faster K (same guarantees)**: Fuse the 4 exports (or add a short-sequence fast path) to cut 4× ABI overhead on `short`/`isolates`/`chain`; hoist phase dispatch outside the per-tick loop for tight bounded inner loops; reuse a paragraph scratch buffer with a `u8` no-bracket path.

### Draft 0038.006 & Adoption Gates
Desugaring `else if` to nested `else:`/`if` preserves scope, short-circuiting of guarded reads, and `format` spacing. Before adopting:
1. Validate physical attachment/indentation *before* synthesis (rejecting stray/duplicate `else if` and +2 jumps); enforce the 64-depth cap post-synthesis.
2. Desugar before `owners`/`fixed`; verify `SourceMap` handles two rows sharing one source line without breaking diagnostics.
3. Update `syntax/rejection.rs`, verify formatter round-trips, and require identical Beam, verified sites, forced checks, and native object bytes for `candidate.lsrk.in` vs `sequence.lsrk.in`.

### Actionable Tests
- `apply`: neutral `eos`, `BN`/explicit classes, `ET`-overridden bracket, mid-`SEQ_OUTPUT` cancellation.
- `0038.006`: comments/blanks before `else if`, inline+multiline mixes, guarded indexed `else if`, `match` arms, depth-64 limit, `SourceMap` diagnostics.
