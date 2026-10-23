# Diary — Rust arm, rung 0

Append entries as you work, each starting with a UTC timestamp from `date -u +%H:%M:%S`
and one of these kinds:

- **friction**: what you tried, what happened, what you expected, what you did instead,
  and roughly how long it cost. Every diagnostic you hit is a friction entry; quote it.
- **lookup**: something you had to find out, where you looked, whether you found it.
- **surprise**: behavior that differed from what the code appeared to say, for good or ill.
- **pleasure**: something that was easier than you expected.
- **checkpoint**: `green` (all tests pass and the benchmark prints) or `done` (after the
  idiomatic/fast pass), with the exact commands that proved it.

Specificity is the only thing that matters here. The people who build this language
read every entry. Do not propose language changes; describe what happened.

---
09:58:57 **lookup**: Read SPEC.md and DIARY.md in this directory. Found the exact Rust API, all wire examples and rejection rules, the 8000-row benchmark recipe, and the required green-then-done workflow. No outside sources needed.
09:59:40 **pleasure**: The first implementation passed all nine tests without compiler diagnostics. Slice-based decoding let missing payloads and invalid UTF-8 return None directly; the tests cover every worked example, append behavior, tuple ordering and strict prefixes, malformed input after valid prefixes, and longer round trips.
09:59:40 **checkpoint**: green. Exact commands: cargo test --manifest-path key_encoder/Cargo.toml (9 passed); cargo run --release --manifest-path key_encoder/Cargo.toml (printed 329973 and its round-trip assertion passed). Formatting command: cargo fmt --manifest-path key_encoder/Cargo.toml.
09:59:40 **lookup**: Reviewed the local string encode/decode loops for the single bounded idiomatic/fast pass. Both currently push ordinary UTF-8 bytes individually. Will copy runs of ordinary bytes with extend_from_slice and reserve the unescaped string size plus tag/terminator during encoding; retain safe slices and UTF-8 validation. No outside lookup or timing claim.
09:59:53 **checkpoint**: done. Completed one bounded pass: string encoding reserves its minimum required space and copies UTF-8 chunks including escaped zero bytes; string decoding scans for zero delimiters and copies intervening bytes in bulk. Public API and malformed-input behavior are unchanged. Exact verification commands: cargo fmt --manifest-path key_encoder/Cargo.toml; cargo test --manifest-path key_encoder/Cargo.toml (9 passed); cargo build --release --manifest-path key_encoder/Cargo.toml (passed); cargo run --release --manifest-path key_encoder/Cargo.toml (printed 329973 and its round-trip assertion passed). No external dependencies or sources used. Stopping after this checkpoint.
