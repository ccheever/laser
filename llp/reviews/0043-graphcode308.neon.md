# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode308.txt, SHA-256 3a9dd02200faf4351a2f931b877cf5d6b78e6aef9af9bf2de2ad39a36d380252

### Correctness Review
No proven soundness blockers appear in this revised diff under the stated invariants (only prepending a `while` guard before `check_grouped`).

- **Unnamed ancestors & captures (`loan_ends.rs`, `laws.rs`):** `release_chain` enforces `floor`, stops if `locks.iter().any(|l| l.root == id)`, and halts at non-temp ancestors. Reusing it in `release_temp_view` prevents temp cleanup from dropping outer or parent locks. Backward propagation across `Let(Local)` and `SliceTail`/`SliceTake` extends parent loans through shared copies; stable `sort_by_key` + `reverse` + `pop` releases children before parents at equal endpoints.
- **Nested control (`elaborate_stmt.rs`, `laws_ctrl.rs`):** `collect_read_locals_stmts(..., true)` covers nested bodies, `While` decreases/invariants, and `ForCounted` invariants. Keying `Groups` by `first_binding` and verifying `ends.last() == Some(&suffix.len())` safely falls back to lexical locks on mismatch.
- **Evaluation order (`constructors.rs`) — Medium risk (unverified in packet, not a proven blocker):** `labelled_record` is bypassed when all labels are in declaration order. Reordered `Pair(right: x, left: increment(edit x:))` captures `x` via `capture_bound` before mutation (`right == 41`), while declaration-order `Pair(left: x, right: increment(edit x:))` uses the existing path. If that path does not capture `Local(x)` before later arguments, the two spellings disagree (`left == 42` vs `41`). **Minimal fix:** add a declaration-order `test_capture` reproducer; if it fails, capture locals before later mutating arguments on the identity-order path too.

### Challenging the Rust Comparison & Speed Opportunities
- **Benchmark critique:** Including scratch and result copies on Rust inflates Rust's time with harness overhead, flattering K; steady-state K is likely slower than the 1.25× median (0.96–1.58×). Formatting (`Display`) also emphasizes bounds checks and byte copies rather than general compute.
- **Making K faster while preserving guarantees:**
  1. **Emit `restrict`/`noalias` on proven-exclusive `edit` slices** (currently excluded in `param_passing.rs`): Tier-0 already guarantees exclusivity, enabling load hoisting and auto-vectorization.
  2. **Avoid unconditional `capture_bound`** for pure literals or unaliased locals when no later argument can mutate them.
  3. **Leverage Exact3 length/index proofs** to hoist or eliminate redundant per-byte bounds checks and lower formatting writes to verified bulk/SIMD copies.
