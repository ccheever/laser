# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostcode420.txt, SHA-256 7332663042f1ae17f7da3570cce0551a70e9b8ce5294983150a63cc8360ab84a

**Code recheck**
- **Graph-only operation diagnostics:** `resolve` prefixes invalid-signature and duplicate/reserved operation errors with `{name}.lsrk:{line}:` only when `graph` is true; `read_source` maps offending provider lines for `host` dependencies; `elaborate_one` reports unused operations without `$host` spans. Minor gap: `check_bindings` still emits unprefixed `shadowed host operation` in graph mode (unlike imported-name shadowing).
- **Public header handling:** `compact::format` strips line numbers before comparing `HostOperation` lists; `host_records.rs` covers shifted comments, `std:fmt_bytes`, `owner`, and `17-ops.lsrk`.
- **Nominal identity:** `binding.rs` keys `abi` by target width; `host_records.rs` adds a well-typed record-ABI rejection plus directory-move and stale-binding checks.
- **Unchanged standalone cases:** Non-graph host units remain on the file-free `elaborate_k` path with unchanged diagnostics; `lower_host` rejects imports; ordinary and owner dispatch is unchanged.

**Remaining release blockers**
No evidence in this packet for `.041.001#regression-gate` (ordinary IR-hash parity, 512-helper graph, owner artifact/proof parity) or `.041.002#equivalence` (instruction/code-section parity under relocation).

**Rust comparison & K speedups**
Relocation parity is not a Rust benchmark; measure idiomatic Rust with matching callback/error semantics. K can outpace Rust while preserving guarantees via closed-world SROA on non-escaping records and inlining local wrappers around host calls.
