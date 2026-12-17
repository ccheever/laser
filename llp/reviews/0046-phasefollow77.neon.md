# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/phasefollow77.txt, SHA-256 fe2a27e2a51eb207a443ecee53ba74a6fe2167bda3a93229cf405f1eb6d18607

**Blocking Flaw: Cross-View Transfer Remains Open**
No—this boundary does **not** prevent loan transfer to a different immutable view when `scan` and `reader` have distinct roots. Although the comment states *"Two bindings must each start at byte zero of the very same immutable argument,"* the emitted guard under `if scan != reader` checks only `frame.reg[{scan}][0] != frame.bounds[{i}][0]` and **omits any check on `frame.reg[{reader}][0]`**. Lean's `loanOK` only enforces `bs.contains (l.scan, false) && bs.contains (l.reader, false)` (both immutable, not same buffer or argument). Relying on the untrusted Rust `loans()` filter is insufficient because the verification boundary is `validImage` plus the emitted guard: a `reader` bound to a *different* immutable view `j != i` (or an offset view of `i`) passes both Lean and the guard, transferring `scan`'s validated indices to an unvalidated buffer. Emit the symmetric `frame.reg[{reader}][0] != frame.bounds[{i}][0]` guard (and ensure the adapter ties `c.input` to argument `i`'s length).

**Challenging the Rust Comparison**
The "K 2.2–2.4% slower" figure is not an apples-to-apples benchmark. It comes from a separate integrated-source experiment—not this revision—where Rust gets whole-program LLVM inlining and register allocation without per-entry C guard evaluation or `frame` ABI marshaling, while trusting an unverified compiler rather than certifying exact ARM64 words. Worse, no input-size regime is reported: the proposed two-pass `validate`+`handler` design streams `edges` twice, which masks overhead on L1-resident inputs but degrades sharply once `edges` spills from L1/L2.

**Faster K Route Preserving Guarantees**
Prefer the **single-pass handler** (retaining `q4, q5` accumulators) over the two-pass loan split: load each edge once, run the inline alignment and bounds checks (`tbnz`, `cmp w11, w7`, `b.hs`) directly on `w11`, and immediately index `incoming`. This halves `edges` memory reads and loop overhead, avoids cache double-streaming, and eliminates `Loan` and `CursorCopy` dependencies (including the cross-view guard bug) under the same exact-word `validImage` certificate. To recover further speed within existing Lean rules, unroll by 2x using `clockOK`'s already-supported `c.stride == 4` (16-byte/4-element step), halving loop-decrement branches and hiding `incoming` load latency with identical guarantees.
