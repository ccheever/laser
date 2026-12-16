# LLP 0038, Explicit embedding levels — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.007 and first paired comparison. LLP 0038 records the subsequent revisions and rerun.
**Input:** Laser-Embedding.HcGIHW/panel/embedding.txt, SHA-256 d35686d24c3e27fb72f4258e61d6bb26870587dd26853c7d8c2bbd58797a6ef8

**Dispositions**
- **Exact3 port:** **Keep** experimental; **defer** adoption until per-workload parity against `ship`, bounded poll latency, and future-size growth are resolved.
- **Research & benchmarks:** **Revise** to measure worst-case poll time, cover `requested=None`/`emit=false`, add an idiomatic Rust control, and diagnose the `publish_rect` proof coupling.
- **RFC 0038.007:** **Revise** before trial; **withdraw** the clause reusing `SourceMap::origin` in JSON.

**Defects**
- **Exact3 parity:** No reachable X1–X8, PDI, or bracket mismatch was found; `pack` gates brackets on `c == ON`, which holds for standard Unicode classes.
- **Charge/latency:** Cumulative credits match `pipeline.rs`, but `pack` and `scatter` charge 1 credit per 256 scalars (`PART`), allowing a single 256-credit poll to run `bidi_bracket`, UTF-8 length, and checkpoint work over up to 65,536 scalars.
- **Control-flow/lifetime:** `@export_abi` routines report invalid inputs via `LASER_OK` and `at=0` even after mutating a prefix (`invalid.rs`), relying on caller panic/drop to discard scratch. Holding `[u32; 189]` across `.await` inflates the future from 1,432 to 1,816 bytes (+72% over `ship`).
- **Tests/mapping:** `alias.c` never tests `out` overlapping `state`, `words`, or `stack`. Benchmarks hardcode `requested=Some(base)` and `emit=true` and omit peak poll latency.

**Benchmark Challenge & Speeding Up K**
`section` beats `ship` (11/12 faster, up to -56%) mainly by reducing allocations (4 vs 6–18), yet `public` (8/12 slower, up to +50%), `scheduled` (6/12), and `prepare` (5/12) regress against `ship`. Meanwhile `aligned` and `abi` replicate K’s `pack`/`scatter`, redundant `levels` pre-fill, and guards rather than idiomatic Rust, and `aligned` still trends faster in `section` (masked as `open` by noise floors).

K can run faster while retaining `no_gc`, `no_alloc`, `no_trap`, and Lean certification by: passing `budget=n` when `!can_wait_for_shaping` to avoid 255-scalar FFI chunking; removing the overwritten `levels = work::filled` pass; writing `levels`/`types` directly in K to eliminate `scatter`; moving `[u32; 189]` out of the future; and strengthening Lean loop invariants to drop redundant bounds and sentinel checks.

**Authoring Friction & RFC 0038.007**
Sharing `[u32; 189]` and packed `u64` words across passes, writing proof-only helpers (`embed_count`, `embed_slot`, `embed_restore`), and unexplained coupling where `LSR0108` broke `publish_rect` show high friction. RFC 0038.007 addresses silent JSON failures (`ok:false` with empty error lists), but reusing `locations.rs::location` contradicts avoiding synthetic misattribution: `SourceMap::origin` omits an upper-bound check (`start < end`), inheriting the preceding origin across generated gaps. Use a checked row extent for `entry_diagnostics` JSON, mark unmapped gaps explicitly as `generated-beam`, and retain legacy `location()` for text compatibility.

**High-Value Tests**
1. Peak single-poll latency on 65k-scalar bracket and UTF-8 paragraphs.
2. `alias.c` cases where `out` overlaps `state`, `words`, or `stack`.
3. Benchmarks with `requested=None`, `emit=false`, and an idiomatic allocation-matched Rust baseline.
4. `entry_diagnostics` JSON tests for generated-gap spans (`generated-beam`), multi-message spans, UTF-8/escaping, and proof isolation under `LSR0108`.
