# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostcode419.txt, SHA-256 c50e46f96d8a30c8e3ae3fe6ae27b28a1b0e210533c770f9d319332cf13117fd

### Blockers & Minimal Repairs

1. **`compact::format` couples equivalence to line numbers (`crates/laser-syntax/src/compact/mod.rs:625`)** — `native_host` returns `Vec<(usize, HostOperation)>`, and `format`'s `checked` closure compares the raw tuples. Any formatting edit that shifts an `extern fn` line (e.g., collapsing blank lines before `extern`) spuriously fails `laser fmt`, violating `.041.000` ("keep the line number separately from its signature").
   - *Repair:* Strip line numbers in `format`: `ops.into_iter().map(|(_, op)| op).collect()`.

2. **Test gaps against `.041.000` and `.041.002` (`host_records.rs`)** — Missing tests for `std:fmt_bytes` and `owner` directly in the host *entry* (only tested in providers), comments/blank lines between `from`/`extern`/`fn` phases under `fmt` (would catch Blocker 1), and moving the project directory while preserving the binding prefix (`.041.002#equivalence`).
   - *Repair:* Add these cases to `host_records.rs`.

3. **Target & naming edge cases** — `binding.rs:183` keys `abi` using host `usize::BITS` rather than `target.width()`; `check.rs:107` uses `name` on the standalone branch while `load_k_host` recomputes `stem(path)`.
   - *Repair:* Derive `abi` from `target.width()` and thread one validated module name.

### Observed Behavior
Header validation, sibling public-record-only loading, disjoint host/record binding, `$host`-free unused diagnostics, and indirect `no_gc`/`fuel` effect propagation align with `.041.000`–`.041.002`.

### Rust Comparison & K Speedups
Benchmarking against Rust here risks conflating host-ABI overhead (trait dispatch, tagged `Result` packing) with K codegen. K can beat Rust while preserving guarantees via closed-world SROA on non-escaping internal records (`Leaf`/`Left`/`Right`) and devirtualizing or batching host callbacks to amortize boundary checks.
