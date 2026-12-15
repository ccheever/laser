# LLP 0036 and 0036.006, revised scheduled port — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.006.
**Input:** Laser-Steps.5iDB7M/panel/resumed.txt, SHA-256 a20c10754c640c793c47f8bb7fde13d0688cf51df1438308913a02c5c0288911

**Verdict:** Approve withdrawing 0036.006’s thresholds; keep the 0036 scheduled port experimental and do not adopt.

**Correctness:** The revised trial fixes two real defects (transient boundary state breaking `Eq`, and short-hint panics) and adds strong UCD 18.0.0 and suspension-position checks. `resume`’s ASCII tail (`text[k-1]`) is safe because `text.len >= 8`. However, the host’s `prepaid`/`before_wrap` math tightly couples K’s batching to Exact3’s 8-bit `Work` counter; any scheduler change silently breaks parity. On 32-bit targets, `u64`-to-`usize` conversion also forces a second allocation.

**Ownership:** Keeping only `Copy` `History` and host-owned `Vec<u64>` across `.await` is clean and avoids suspended loans. Yet because `resume` takes an initialized `edit Slice[u64]` rather than spare capacity, the host must zero-fill (`out.resize(end, 0)`) and retry on short hints, shifting buffer-management complexity onto Rust.

**Ergonomics & Syntax:** `adapter.rs.in` is far noisier than shipping Rust’s 45-line `boundary_steps`, and `kernel.lsrk.in` duplicates the SWAR ASCII and general loops across `boundaries` and `resume`. 0036.006 exposes a genuine composition hazard: adding a third caller silently disabled `--inline-records` for existing functions, causing non-local slowdowns. Withdrawing the ad-hoc 3–4 caller threshold is right—both hints blew the 10% text-growth cap (+25%) with unresolved gains—but the underlying cliff remains.

**Rust Comparison:** Adding `trusted` and `matched` Rust controls plus link-order checks fixes earlier blind spots. Still, the headline blocker is clear in the exploratory data: on `job` (real paragraph preparation), grapheme scanning is ~3–6% of total time and all intervals span zero, while on non-ASCII `steps` K still trails tuned validating Rust by 39–75%.

**How K Can Win & Simpler Moves:**
1. **Cut redundant work without weakening safety:** Introduce a once-validated UTF-8/ASCII view at the boundary instead of re-checking every chunk, and use checked-append/range-fill primitives in `resume` to drop zero-fills and per-store bounds checks.
2. **Simplify before compiler heuristics:** Build `boundaries` over `resume` (or a shared loop) to eliminate duplicate hot sites, and profile `Preparation` before optimizing a non-bottleneck further.
