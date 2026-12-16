# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode301.txt, SHA-256 7ed466de8fbaf51a3c737e2d63af1590dadc56882dc289416dd2221fa5f17a5e

- **High — Duplicate detection.** `PathBuf` equality normalizes separators and interior `.` components. Distinct unresolved spellings such as `missing/a.lsrk` and `missing/./a.lsrk` incorrectly produce exit 2, suppressing later entries. Keep canonical identities and exact unresolved strings in separate sets.
- **High — Accidental success.** `compare` never checks diagnostics after `verify_module`. Reject verification errors before execution. The native driver also initializes integer results to zero, masking a successful return that omits the output write. Initialize results to a nonpassing sentinel.
- **High — Target propagation.** The import-loading branch never receives `opts.target`. Test native-width imported K and Beam roots and assert reported widths.
- **Medium — Native protocol.** `rows` accepts arbitrary `i128` results irrespective of declared type, and comparison uses raw strings. Validate typed ranges and compare parsed values. Exercise malformed batches and process failures through reporting.
- **Medium — Timeout.** Polling accepts successful completion after the deadline. Add independent expiry, cleanup, continuation and override tests. Cover missing option values, symlink aliases and non-UTF-8 arguments.

Harness savings cannot establish K/Rust parity. Benchmark equivalent checked workloads independently. Experiment with bounded concurrent native builds while preserving fresh objects, instrumentation and ordered reports.
