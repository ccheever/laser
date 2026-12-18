# LLP 0049.017.010, Composing verified programs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ifacelast174.txt, SHA-256 7e0c2a0d9351c9d31c4bc21f5e0a2a7a78b36474e8cee47be01b7f354feec405

**Verdict:** No blocking errors found in the round-two changes. Evidence is consistent with the narrow claims. One minor cleanup: `measure.py` retains a dead `"finishing"` branch in `summarize` from the removed variant.

**Changes verified:**
- **000:** Isolated elaboration (`Consumer.lean` depends only on `Prefix`/`Quoted`), two-site `twin` probes, and `hook2` rejection close the open-consumer binding checks.
- **001:** `Publish.lean` (`Current`/`Reads`) properly scopes the law to an external grant and latest return without claiming unique invocation; `stale` and `retry.rs` cover same-bits partial retries with two writes. Separate `via.o` compilation and the `objdump` excerpt confirm matched non-LTO `bl` calls and status branches for `trial_limited` and `advancing_last`.
- **002–004:** `Through.lean` transfers `nextCall`/`lastCall` to the wide producer; `CarryControls.transfer` ties the carry route to `checked`; `cascade.rs` isolates per-image directories and verifies dropped-import refusal.
- **005:** Withdrawing grouping is justified with 20/22 modules depending on `Image` and a 0.456s local median.

**Comparison challenge:**
Even with the C ABI boundary, non-LTO linkage, and `pc >= len` matched, `advancing_last` is still **12.1–14.6% slower than `limit_abi`** and **13.0–16.6% slower than `limited`** across all four batches. The gap is no longer ABI overhead; it is inside the K loop body (likely residual bounds checks on `code[pc]`, `WIDTHS`, or `pcs[i]`, fuel checks, or 32-bit index widening).

**Remaining performance opportunity (no compiler changes):**
Drop `saved` from the hot loop in `advancing_last`: on `pc >= code.len`, return `if i == 0: 4294967296 else as_u64(pcs[i - 1])` (and `pcs[stop - 1]` on loop exit when `stop > 0`). This preserves exact scratch writes and semantics while removing a per-instruction update, though it is unlikely to erase a 12–15% gap.

**Decision:** Keep Rust in production.
