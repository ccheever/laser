# LLP 0038, Borrowed script cells — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-CellLoans.rTuQET/panel/cellloans.txt, SHA-256 a833ac600cab4eb750a912a10253d9a02102621422dc72717d3074d74b8de5e9

**Recommendation: Revise.** Keep the direct-output protocol as an experiment, but do not adopt the LLP 0038 borrowed-cell byte view as written. Separate final benchmarking and adoption from this preliminary review.

### Correctness, Safety, and Ownership
- **Scalar/tag convention:** `Cell` (`#[repr(C)]`, 8 bytes, `ch_and_tag` at offset 4) mixes native-endian `byte` with little-endian `ch_and_tag`; K reads `read_u32_le((i<<3)|4) & 0x1fffff`, ignoring tags. This is sound on Arm64, but mixed endianness penalizes big-endian hosts and hand-couples Rust bitfields to K magic offsets.
- **Prefix closure and retry inheritance:** The protocol holds. At most one pre-window run closes per call (`job.start < base` sets `result.prefix` once, then advances `job.start >= base`). `State::scan` fills `old[start..base]` before advancing `base = next`, so `published = job.start` and `out[..settled]` remain coherent across `SCR_GROW`, `SCR_PREVIOUS`, and `SCR_HISTORY` retries, while local openers (`>= base`) read already-settled `output` bytes.
- **Cancellation and safety:** Safe under `#![forbid(unsafe_code)]`. `out.split_at_mut(base)` enforces disjoint history/output loans, `zerocopy::IntoBytes` guarantees zero padding, and dropping the async future at any `charge!` frees owned `State` buffers cleanly (note: cancellation drops `full` pages synchronously rather than per-charge).
- **Observable failure order:** Weakened. Unlike `prior`’s scratch buffer, late `SCR_BAD` leaves partial writes in `out` and mutated `job`/`page` state, requiring callers to discard the entire job.

### Methodology and Performance
The pilot is too noisy for decisions: five pairs overlapped with compiler workspace tests, producing up to `-19.1%` / `+12.8%` duplicate-K (`repeat`) swings. `packed` confounds scratch size and code layout, and the proposed final protocol lacks multiple-testing correction across 72 `(op, label)` cells. `host_cost.py` uses only four overlapped pairs and omits K compilation, yet still exposes a **+4.52 s (+137%)** clean-build penalty and **+264 MiB** RSS from `zerocopy-derive`—directly undermining faster compilation than Rust.

Even in preliminary timings, K beats `ship` and `prior` on `section`, but trails safe `fused` Rust by **15–43%** on non-ASCII `section`/`paid` workloads, winning only on bulk-ASCII (`overflow`, `early`) where `fused` lacks a bulk fast path. End-to-end (`prepare`/`full`), script selection largely washes out, and K’s itemization future remains larger than `ship` (1464 vs. 1240 B).

### Friction, Verification, and Better Input Options
`script_window` carries heavy guard boilerplate and workarounds like `script_head` solely to satisfy Lean’s `no_trap` proof; Lean certifies only `no_alloc`/`no_trap` (817 sites), not algorithmic equivalence, tables, or native codegen. Useful language improvements include native-endian word reads and stronger range propagation in the verifier to eliminate redundant bounds checks.

To keep a real borrowed input without `zerocopy-derive`, `unsafe_code`, or public `Cell` fields:
1. **SoA in `Flow` (preferred):** Store `cell_bytes: Vec<u32>` and `cell_words: Vec<u32>` privately behind `Flow` accessors, borrowing `&[u32]` directly—zero dependencies, native endianness, and half the cache footprint.
2. **Private `Vec<[u32; 2]>`:** Expose `&[u32]` via `core::slice::as_flattened()` (zero `unsafe`, zero proc-macros).
