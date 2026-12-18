# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrycode173.txt, SHA-256 36e87befd92123e8f9194df5b197d3e40bf1085bb88d90c8e76b2081c192ee22

**Overall:** Sound experimental design; compiler, frame rules, and leaf proofs remain frozen.

**Explicit checks:**
- **Correctness & width:** `fit-carry` safely delays `fmov x1, d17` and reuses `x1`/`w4`, leaving `x16`/`x17` untouched. `place-carry` moves full 64-bit `x3`/`x7` through `x17`/`x16`; `wordX` and `_dirty` properly cover arbitrary upper halves.
- **Alignment & data authority:** 16-byte SP, 8-byte result slot (`s.r 6 % 8 = 0`), and 4-byte cells are enforced; `Supplies` bounds only result-slot arithmetic while `Run`/`Separated`/`Access` enforce full data/stack authority.
- **Static clobbers:** `Frame.bank` + `Frame.kept.bank_eq` cleanly derive preserved state from `writer.frame` rather than ABI assumptions; `connects` + `stable` enforce callee-saved preservation.
- **Same witnesses & negative proof vs diagnosis:** `Mismatch.witnessed` extracts real linked execution witnesses on the old producer, cleanly separated from `Probe.diagnose` (one-way refutation of `Supplies`, no converse).

**Substantive issues & fixes:**
1. **`paired.c` measurement caveats:** `prepare` always passes `used = 0` and never dirties upper 32 bits of `w` arguments; `measure` reuses `rows` without `reset` (safe for `used = 0`, but omits `used > 0` and error-path behavior). All six arms share one binary, risking icache/BTB cross-talk despite `early`/`late` reversal. *Fix:* Add a `used > 0` workload, document the shared-binary/L2-resident (`N = 64`) scope, and keep timing observations strictly scoped.
2. **`carry_refuses_an_error_path_clobber` (`registers.rs`):** Uses `example` without `#print axioms` verification, unlike `CarryControls`/`Mismatch`. *Fix:* Name the theorem and assert its axiom log for parity.
3. **Private-call fragility:** `x16`/`x17` are IP0/IP1 linker scratch registers; any veneer/PLT breaks preservation. The stub test catches direct indirection—ensure linker-generated range-extension veneers remain impossible or rejected by `caller.checked`.
