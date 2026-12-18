# LLP 0049.016, Value calls and inner loops — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/edgecode146.txt, SHA-256 c5bb11c541468a2acc5ffe2ccc7fc3dd31c0c3243161eed8ce3a4f889015d188

### Concrete Defects & Revision Gaps

1. **Missing Second-Review controls (`value:` edges)**: The diff omits the per-client retained-text cap (one copy of the original worker), the two-call `split` test, a private-worker test, and a negative control where an out-of-line private hop fails `--require-object-leaf`. `value_edges.rs` only tests public chains (`score`/`value_measure`) and single-call `different`.
2. **Diagnostic & test gap (`@inner`)**: `cycles::packets` accepts 1–32 packets when `inner` is true, yet still reports `"expected 2–32 nonempty loop packets"` on failure. No test covers a *passing* 1-packet `@inner` query (only `"extra at byte"`).
3. **Emission assumptions (`value_result.rs`)**: `[[clang::always_inline]] _pair_N = laser_value_...(...);` applies to *all* calls in that C statement; correctness assumes ANF never places helper calls in `args`. Also, `--symbol-prefix` is untested with `value:` edges.

### Correctness Check Against Claims

Core mechanics match both revisions: `value:` enforces explicit markers at both ends plus `--value-calls`/`--value-result`, never strips `value_`, leaves pointer entries and `cold` unmarked, and keeps the 256-site recursive limit. In `cycles.rs`, `immediate()` + `interval()` + `cycle()` soundly enforce single-entry straight-line intervals, reachability, no retry on outer-header exits, `B.AL`/`B.NV` as unconditional, and separate enclosing-component reporting.

### Challenging Rust & Assembly Comparisons

- **Handicapped Rust baseline**: Placing `dual_rs` in a separate TU behind `extern "C"` forces out-of-line calls, duplicate precondition checks, extra `normalize()`, and blocks `len == 4` constant-folding in `split`—while Laser merges `tile,entry` via `--codegen-group` and force-inlines `scan`. Compare against same-crate or LTO Rust.
- **Assembly ≠ speed**: `@inner:41` is a local static count, not hotness or throughput (the `cbnz xzr` test shows a never-taken back-edge passes), and timing is unmeasured.

### One Safe Speed Idea

Use `__builtin_expect(_st == LASER_OK, 1)` in `value_result.rs` so Clang keeps trap paths cold without changing ABI, semantics, or proven packets.
