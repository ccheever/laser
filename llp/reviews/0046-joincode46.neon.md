# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joincode46.txt, SHA-256 1f07c70ef25d558ae0ce7563a9ef96c40b7604cc84f2e31a03ca1f44fa594416

**Material Issues**

1. **Missing execution tests for LLP 0046.021 (`direct.rs`):** `record_hint_preserves_both_native_modes_and_rejects_conflicts` checks only C text and CLI JSON; it never compiles, links, or executes the combined `--inline-record` + `--asm`/`--check-asm` binary. It leaves untested: (a) a differential mismatch on an unused field while inlined (e.g., `only_width` ignoring a corrupted `shape` under `-O2` DCE), (b) linked machine-word presence in both caller and exported entry, and (c) call-boundary retention for a non-inline asm callee.
   *Actionable:* Add an `aarch64` compile-and-run `--check-asm` test with a bad `shape` word called through an inlined `decode` (unused field), asserting the differential trap fires, plus an `objdump` word check.

2. **Caller count ignores `asm_bodies` (`inline_records.rs`):** `apply_named` uses `incoming(m)` over K IR even when a caller is in `emitter.asm_bodies`. In `--asm` mode, that caller's K body is replaced by raw assembly, so a record function called only by an asm function's K body passes the `1..=8` call check and reports `trusted_inline_record_hints` with zero emitted call sites (silent no-op).
   *Actionable:* Exclude `emitter.asm_bodies` callers from `incoming` counts in trusted `--asm` mode.

3. **Minor diagnostic/test gaps (`k_program.rs`, `tests.rs`):** `predicates.rs` safely bounds `receiver` and `copied <= start`, and `k_program.rs` fixes private record *results*, but private record *parameters* still emit the generic scalar-result hint. Also, no test checks Lean proof or native codegen parity between `r.op in (...)` and `let op = r.op` (LLP 0045.001.000).

**Challenging Rust Comparisons & How K Can Beat Rust**

Comparing fused `cache_use` to shipping `decode_all` + `distinct_inline_caches` overstates savings if `initializer.rs` still needs the decoded vector. Against an optimized zero-alloc single-pass Rust loop, LLVM already SROAs `Instruction` and lowers `in (...)` to a bitmask, while K's `--asm` path sets `force_all_checks = true` and drops certification.

To beat safe Rust with equal guarantees:
- **Proof-elided checks:** Pair certifiable record inlining with Lean proofs (`pc - 1 < code.len`, `index < 256`) to remove bounds checks LLVM retains across decode boundaries without `unsafe`.
- **Smaller state:** Use a 32-byte `[u64; 4]` bitset for `seen` (8× less stack zeroing than 256 bytes) with dead-field specialization.
