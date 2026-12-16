# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode326.txt, SHA-256 8ad040a5f2cca0aa05a3456173e7294d23a98e0508c7d220baeed36b04706916

**Correctness & Compiler Review Findings**
No soundness, wrong-code, argument-capture, trap-order, failure-to-reject, or `lower-k` bugs found in the patch. `field_overlap` rejects cross-argument root aliasing (including nested calls) before `capture_field` introduces `__kWriteback` locals; `runtime_args` + `sequence_before` preserve left-to-right trap order; `indexed_write` binds `index: u32` and bounds-checks `at` before `rhs` guards; `checked_view` and `check_arg`'s `FieldGet` guard close the `lower-k` bypass.

**Overhead Findings (Ranked)**
1. **Full-row copy-out/copy-in + double bounds check (`statements.rs:248–251`):** `rows[i].field = v` emits `at` + `set`, copying 2× row size (192B on 96B rows) and checking bounds twice.
   - *Counterexample:* `rows[c.slot].key = c.slot + 1` on 96B `Cell` rows copies the entire row twice for a 4B write.
   - *Fix:* Since `rhs` is call-free and non-mutating, evaluate `index`, bounds-check once, evaluate `rhs`, then emit an in-place field store. Trap atomicity is unchanged because no write occurs until `rhs` succeeds.
2. **Unconditional writeback staging (`field_edits.rs:202–212`):** `capture_field` always copies into `__kWriteback` and stores back, even for large Copy-record fields passed to `no_trap` callees.
   - *Counterexample:* `reset(edit p: d.pair)` on a large Copy record stages two full copies even when `reset` cannot trap.
   - *Fix:* For internal `no_trap` callees (or callees without post-write traps), lower to a direct field pointer.

**Challenging the Rust Comparisons & Speedups**
- Rust evaluates `rows[i].f = rhs` RHS-first and uses `&mut` (`noalias`) without trap-rollback staging; comparing against idiomatic Rust conflates semantics with codegen, while comparing only against manually staged Rust hides K's actual overhead. Separate internal K calls from `@export_abi` boundaries.
- **Faster K with identical guarantees:** (1) single-check in-place indexed field stores after `rhs` evaluation; (2) direct pointer lowering with `noalias` on internal calls where `field_overlap` + `no_trap` already prove exclusivity and trap-freedom; (3) eliding redundant `set` bounds checks using existing verifier facts.
