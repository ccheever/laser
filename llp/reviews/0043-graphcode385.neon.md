# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode385.txt, SHA-256 8ee84ab12f0c8f3532ffbe2f7d77824f331d7d0eb695c9e6ca4473c7cbc7142e

**Correctness, CLI, and Accounting**
The implementation matches most of LLP 0043.026.002: `--arm` parsing, mutual-exclusion checks for `--pilot-fuel`/`--native-timeout-ms`, v2 preservation, v3 schema (`requested_arm`, `comparison:false`, empty `arms` on incomplete runs), and exit-code precedence (3 over 1 on fuel exhaustion). Concrete defects remain:
- **Portability (`native.rs`):** `rows()` rejects `\r\n`, breaking Windows `printf` output; `Scratch` paths omit `.exe` handling.
- **Text reporting (`run()`):** An exhausted Pilot entry prints only `passed/total` per entry without labeling the entry incomplete/exhausted before exiting 3.
- **Isolation & test gaps:** Tests verify Pilot needs no `PATH` tools, but never independently count Clang invocations (confirming `native-o3` doesn't also build `native-asan-ubsan`) or verify native arms skip Pilot; tests also depend on Node.js.
- **CLI edge case:** Duplicate `--std-dir` reports "unexpected test option" instead of a duplicate-flag error.

**Challenging Rust Comparisons & Speeding Up K**
Comparing K's single-arm or 3-arm harness against Rust min-times conflates per-entry Clang/front-end overhead and residual safety checks with language runtime speed, and risks apples-to-oranges sanitizer parity. To speed up K without weakening guarantees:
1. Reuse immutable Pilot program/module tables across cases while resetting only mutable state and fuel.
2. Cache compiled object files for unchanged imported/std modules keyed by IR and emit options.
3. Parallelize independent entries or arms while preserving deterministic report ordering.
