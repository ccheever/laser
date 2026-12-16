# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode406.txt, SHA-256 619fe6bbdb7c669b4d1eda06da761ffa06764ca149dbeb99c74815caf1b57dbf

**Correctness.** `join::load` uses `entry |= f.is_pub`, so two public K functions satisfy the one-entry rule. Count public K functions and reject the second at its mapped declaration on both routes.

**Diagnostics.** `load` walks `parse(&k).ast.items` without checking parser errors. An `Item::Error` produces a generic path-only rejection, discarding the parser’s code and location. Map the first parse error before walking declarations.

**Ownership.** The overlapping-field test accepts any failure on line 6. Require the alias diagnostic and a passing control with `p.left` and `p.right`. Execute that control with distinct writes and verify both survive writeback.

**Verification.** The exported `valid` fixes both bounds. It cannot exercise reversed or out-of-range requests. Add a three-argument wrapper for native, Wasm and Pilot. Require the always-true mutant to fail replay despite passing safety checks.

**Performance.** Compare optimized Rust’s checked slice and `from_utf8(...).is_ok()` against the same K API. Match target features, separate ABI costs, disclose fuel accounting and report paired uncertainty. K consumes one ASCII byte before scanning, so test lengths 9, 17 and 65. On mixed blocks, reuse the four loaded vectors to locate the first non-ASCII lane, preserving range proofs and fuel semantics. Rerun certification and differential tests before claiming any speedup.
