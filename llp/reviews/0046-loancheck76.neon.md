# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/loancheck76.txt, SHA-256 acf74f3ab9040a67e436363bfeb47e957f621417ee2d08abdba4536f62c0faac

**Field Rule, Assumption Boundary, Count/Stride & Exit Tests**

The Lean proof (`completedAt`) cleanly separates local ISA premises (`Run`) from storage identity (delegated to the Rust adapter and C guard). However, several premises survive only conditionally on omitted definitions (`clockOK`, `checkWord`, `reads`, and the elided `.complete` arm of `support`):

1. **Count/stride (`validImage` vs `loanOK`)**: For `c.stride != 1`, `validImage` only requires `ExitTest.odd` (`% 2 == 0`), yet `loanOK` allows `l.stride ≤ 128` (`c.stride ≤ 32`). For `c.stride > 2`, parity does not ensure `c.stride ∣ len`, risking underflow or unchecked tail elements unless `clockOK` caps `c.stride ≤ 2`.
2. **Re-entering `l.init` (`loanOK` vs `Run.start`)**: `loanOK` blocks moving `l.scan` at `pc ≤ l.init`, not a backward edge to `l.init` after `l.scan` advances; that would falsify `Run.start` (`pos = 0`) unless `clockOK`/CFG checks forbid re-entry.
3. **`flags` and `writesW`**: `flags` omits flag-setters like `SUBS W #imm`, `ADDS`, and `ANDS`/`TST`; `writesW` (`bits w 30 1 == 0`) structurally admits sign-extending `LDRSW`/`LDRSB`. Both depend on the streaming checker excluding those encodings.
4. **`emptyEdge` & `.complete`**: `0x7e000000 == 0x34000000` leaves bit 24 unmasked (matching `CBZ` and `CBNZ`), relying on `gain == l.clock` appearing strictly on the non-zero edge and on the elided `.complete` arm requiring `.scanned l`.
5. **Exit tests & guards**: `checkExit` prefix checks and `.odd`/`.bitSet`/`.unequal`/`.atLeast` are sound; `.maximum` checks 64-bit `UINT64_MAX` (`ADD Xd, Xa, #1; CBZ Xd`), not 32-bit wrap. The C guard safely rejects `arg[i]/bytes ≥ 2^32` via `uint64_t` comparison and `__int128` product.

**Challenging the Rust Comparison**

No Rust kernel or benchmark is supplied (and no equivalence/timing claim is made). Comparing `handlers` to Rust is structurally skewed: the two-pass layout doubles `edges` traffic solely to trigger `Loan`, while Pass 2's 4-way branch chain plus `umov`/`bic`/`ins` adds branch mispredictions and GPR↔SIMD stalls that LLVM/Rust lowers branchlessly.

**Faster K Route Preserving Guarantees**

Use a **single-pass loop with scratch accumulators (`q6, q7`)**: validate `w11` inline (`tbnz`/`cmp`/`b.hs done`), load `incoming[w11]`, clear bit `w12` branchlessly in NEON (lane-index `cmeq` mask + `bic`), accumulate into zeroed `q6, q7`, and `orr` into `q4, q5` only after normal exit. This halves `edges` reads, removes lane branches and `umov`/`ins` stalls, preserves exact early-exit `q4, q5`, and keeps the `Table`/`blockFits` proof without `Loan` (or, to keep `Loan`, apply only the branchless NEON mask in `handler`).
