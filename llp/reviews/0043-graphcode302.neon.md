# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode302.txt, SHA-256 795c528d0ebd600a4af6cdf314c0c684986864dfdf129fbc48c9c04bd6e3371f

**Blocker**
1. **`native::rows` panics on represented scalar types**: `result_type`, `driver`, and `compare` all dispatch on `test.ty.representation()`, but `native::rows` matches `test.ty` directly and hits `unreachable!("validated test result")` for any non-`Scalar` type whose representation is a scalar bool or integer (e.g., refined or wrapped scalar returns). Fix by matching `test.ty.representation()` in `native::rows` and adding a regression test for a represented scalar return type.

**Verified (no other blockers found)**
- **Flags**: `--target`, `--std-dir`, `--pilot-fuel`, `--native-timeout-ms`, and `--json` reject invalid, duplicate, or missing values with exit 2; non-`test` subcommands reject test-only flags.
- **Timeouts**: `native::execute` avoids pipe blocking via temp files, kills and reaps the child on expiry, invalidates the batch, and cleans up via `Scratch::drop`.
- **CLI accounting & negative controls**: `entry_errors`, `passed`/`failed`/`invalidated`/`not_run`, `fuel_exhausted`, symlink deduplication, distinct unresolved paths, and `imported_tests` match the contract.
