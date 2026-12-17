# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowcode92.txt, SHA-256 20b45d5c5e69047a42821f42b3c0188499926ef492a67546274e076f6019f01e

### Ranked Fixes

1. **Reconstruct plans and validate every member in `emit_writer_family` (`trial.rs`)** — *Correctness / Ownership*: `emit_writer_family` trusts caller-supplied `&columns::Plan` instead of reconstructing plans from `m` (violating `LLP 0046.044.010#revision` and `columns.rs`), and drops per-member validators (`_`) instead of asserting `v.id == validator.id`. `held()` also indexes `validated[0]` directly—panicking if a region lacks `validated` and ignoring extra facts. Reconstruct plans from `m`, check `v.id == validator.id`, and compare full `validated` sets safely.

2. **Fix `packed` ABI checks and symbol rewriting (`construction.py`)** — *Pairing*: `check()` asserts `abi.count(tag+"_checked(") == 2` and `"pub fn quick(" not in abi`, checking the `wide` entry instead of `packed`'s `checked_low`/`compact` (never verifying `compact` is private). `compile_arm()` rewrites `packed_checked(` to `stem+"_rescan("` (bound to `checked_low`) in `packed_raw.rs`, pairing `checked`'s wrapper with `checked_low`'s C symbol while leaving `checked_low` unrewritten. Parameterize both by `entry`/`method`.

3. **Cover `rescan_compact` and `enter_compact` probes (`packed_pairs.rs`, `authored.py`)** — *Measurement / Ownership*: The Ibex3 `packed` benchmark never calls or times `v.rescan_compact`, and `authored.py`'s borrow-checker `probe.rs` only tests `v.enter_quick`, skipping `v.enter_compact` and dual-method loan checks.

4. **Tighten width/root checks (`claims.rs`, `rows.rs`)** — *Correctness*: `claims::check` only rejects `Width::W` instead of allowlisting whole widths (`X`/`Q`), and `check_rows` extracts base registers from `Op::Add` operands rather than tracking resolved `rowaddr` roots.

### Rust Comparison Challenge & Path to Beat Rust

Comparing hand-authored Arm64 (`packed.lsrm`) plus `CheckedWriter` against safe-indexed or rebuilt Rust conflates hand-scheduled assembly and layout packing with language speed, and ignores shipping Ibex3's end-to-end costs. Optimized Rust using a validated newtype plus `unsafe` `get_unchecked` can match this loop.

K can beat optimized, shipping Rust *with the same guarantees* by lowering safe K directly—without `unsafe` or manual `.lsrm`—using cross-slice `validated` proofs, `rows` stride invariants, and shared `CheckedWriter` loans to eliminate bounds checks, re-validation, and copies that safe Rust cannot prove to LLVM.
