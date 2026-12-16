# LLP 0045, Ibex3 in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portlang01.txt, SHA-256 ea7e90be6758a877053cde985a7e2d73bd4ebabccf221294c613c2b86d7a33cb

**Design Panel Review (Read-Only, Non-Ratifying)**

### Verdicts
* **LLP 0045.000 (Research) — Sound.** Disciplined retrospective; correctly separates syntax ergonomics from performance and exposes the misleading Rust conversion benchmark. Corpus counts are Exact3-heavy, so treat them as leads rather than mandates.
* **LLP 0045.000.000 (`x in (A, B)`) — Trial with fix.** Bare scalar names preserve evaluation order, short-circuiting, and Lean/Beam verifiability. **Blocker:** in the current lowering code, `expr()` parses `name (` as a call and `has_reads()` flags any `name (` (except `not|and|or`) as a read/call, risking miscompilation or guard-slot displacement. Resolve without scope creep by excluding `in` in `has_reads` and lowering `in (...)` before call parsing.
* **LLP 0045.000.001 (`lo <= x < hi`) — Trial.** Simple, familiar, NaN-safe (reversing `lo <= x` to `x >= lo` is IEEE-754 equivalent), avoids `+1` overflow, and maintains exact `guarded_terms` slot parity with `x>=lo and x<hi`.
* **LLP 0045.000.002 (`code.window(start, n)`) — Reject.** Method-call syntax with non-eager, short-circuiting argument evaluation violates call-by-value uniformity, creating a correctness trap without eliminating the two-step check. Resolve cleanly by keeping `.tail(start).take(n)` (or, if revisited, requiring eager argument evaluation).
* **LLP 0045.000.003 (Multi-line `Slice[u8]` const) — Trial.** Purely lexical, zero IR/proof/runtime impact, retains per-line `byte_literal` validation, and fixes real 512-byte table readability. Guard indentation termination so following declarations cannot silently merge.

### Rust Comparisons & Beating Rust With Guarantees
The "Reuse, Rust converts" win (0.54x) was an artifact; the matched control shows K 1.46x slower than optimized Rust and 1.38x slower than shipping typed walk. Yet those losses still reflect **boundary and redundancy overhead**, not K's safety guarantees: `decode_inst` crosses `@export_abi` per instruction, zero-initializes all 12 `Instruction` fields, and re-checks bounds on `TABLE.read_u16_le(wire<<1)` and every `bytes[...]` read despite `n <= code.len - start`.

Options for K to beat Rust with identical guarantees:
1. **Verified check elision:** Discharge `wire<<1 + 2 <= TABLE.len` (static `u8` domain) and inner `bytes` reads from the proved `n <= code.len - start` guard during IR/C emission—removing runtime checks without `unsafe`.
2. **Batch decode inside K:** Move the decode loop inside K writing into a caller-supplied slice, eliminating per-instruction ABI overhead and dead field zeroing.
3. **Single-pass disassembly:** Format directly from decoded operands rather than allocating rows and rereading.
4. **C-emitter tuning:** Emit `restrict` pointers and dense switch/table hints so Clang/LLVM matches or exceeds `rustc` codegen.
