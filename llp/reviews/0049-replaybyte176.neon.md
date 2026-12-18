# LLP 0049.017.010.001, Byte inputs and register schedules — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/replaybyte176.txt, SHA-256 6cef0d6d8b2b37d0a2bb4d014bfa3061134e4ca653afa3df97aed08565c99b89

**Source & byte-view boundaries:** Cleanly isolated. `decode.rs` admits only unshifted `ldrb Wt,[Xn,Xm]` on registers `< 18`. `flow.rs` splits `Root::{Bytes, Words, Edit}`, enforcing 1-byte width agreement, read-only access, no byte reads after result publication, and rejecting `Root::Bytes` in `check_source_abi` so portable quotation remains word-only. `ByteAccess.lean` and `Controls.lean` keep byte reads out of ordinary word proofs while verifying bounds and non-aliasing.

**Per-symbol link & certificate:** Solid. `verify()` checks all nine symbols against `--require-linked-entries`, verifies raw bytes at `file_offset`, confirms a negative mismatch fails (`refusal.txt`), and proves `Certificate` for each linked word sequence in `Plans.lean` using only standard axioms (`propext`, `Classical.choice`, `Quot.sound`).

**Measurement fairness:** Well-controlled. `matched_walk` is an opaque `extern "C"` Rust control with identical ABI and guards. Four relinks randomize symbol order and alternate 32-byte alignment mod 64, verified via `llvm-objdump` (`positions.csv`). `compare.rs` uses paired sampling with `black_box`, and `summarize()` reports within-image ratios without pooling placements.

**Verdict:** No blocker to keeping this experiment offline.
