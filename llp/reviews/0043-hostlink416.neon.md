# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink416.txt, SHA-256 0abd885bd43777dfe7bacbd4ace2b1893bdc62625590eeaec79f022816fc710c

**0043.041.000 (Header):** Implementable via single-pass `lower_host` accepting leading `from` imports before `extern fn`. *Counterexample:* `has_host` uses `trim_start()` line scanning, misrouting indented/body-local `extern fn` or multiline literals to host paths. *Criteria:* Set a parse/format regression budget (e.g., ≤5% compile time) and test import/extern name collisions.

**0043.041.001 (Resolution):** Mostly implementable by generalizing `load_k_owner`, but two code-level gaps appear. *Counterexamples:* (1) `elaborate_sources` must thread `target.width()` into all siblings, not just the root, or `usize` fields in imported records miscompute Wasm32 offsets. (2) Injecting `$host` into `elaborate_one`'s `imported_ifaces` emits bogus `LSR0202` hints ("import of `$host.lsrk`"); `read_source` also hardcodes "owner" errors. *Criteria:* Require Wasm32/native `usize`-field parity tests and exact diagnostic checks.

**0043.041.002 (Pairing):** Implementable via `ir_hash.rs`'s origin-tagged record hashing. *Counterexample:* `HostUnit::new` passes `&[]` for `exposed`, skipping `shared` sorting; reordering independent `from` imports shifts record slots and invalidates prefixes without semantic change. "Unchanged instructions" is ambiguous between IR IDs and lowered code. *Criteria:* Define equivalence on post-codegen Wasm/native output modulo prefix; require zero prefix churn on comment-only edits.

**0043.041.003 (Typesetter) & Rust Comparisons:** Implementable only by stripping `@export_abi` from `paragraph.lsrk`, altering its boundary. The Rust comparison is skewed: shipping Rust inlines persistent state, whereas K pays per-poll FFI overhead (heaviest on Wasm) with an artificial single-call cursor. *Faster K preserving guarantees:* (1) SROA/register-promote private `TypesetParagraph` fields inside the K poll loop, removing per-iteration struct copies; (2) pack `(pending, handle)` into one `u64` return to cut boundary crossings; (3) verify pure state transitions under `no_gc`, isolating `may_gc` to polling. *Criteria:* Set numeric gates (e.g., ≤5% vs. opaque Rust driver; 0% declaration-reuse overhead).

**Highest-Impact Revisions:**
1. Thread `target.width()` through full sibling elaboration and decouple `$host` from `LSR0202` checks.
2. Specify post-codegen instruction equivalence and import-order-independent hashing.
3. Add numeric go/no-go thresholds, persistent-cursor parity checks, and SROA/packed-return measurements to 0043.041.003.
