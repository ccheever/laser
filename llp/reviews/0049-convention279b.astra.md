# LLP 0049.017.014, Machine control across Laser languages — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/convention279b.txt, SHA-256 058181690e92a5f3bdcb6cdd4f27c5c4306e43f92efb07be7cf8b26d9c39adbc

**No blocking defect found in the standalone inspection path.** Production adoption remains blocked by unproved caller binding, veneer absence, memory permissions, termination and source equivalence. The supplied report has `linked:null`.

**Same-module enforcement.** Pointer identity plus `has_errors()` closes the demonstrated module-substitution problem at `Plan::obligations`. However, the supplied test output covers only two integration tests. It does not demonstrate execution of `no_module_substitution_for_a_private_call` or the decoder unit test. Run both. Add negative cases for an unbound plan and an erroneous bound module, plus a positive same-module control.

**Public separation.** `Body::parse_in` rejects private conventions, including graph procedures. Public slot allocation still reserves the eighth register for the result pointer. The CLI checks private peers before proof generation. Add end-to-end rejection tests for private `--also-entry`, graph providers, graph callers and record placements. Exercise successful public seven-slot inputs and rejected eight-slot inputs. Verify that newly admitted public `UMADDL` cannot receive unsupported semantic certification.

**Overlapping registers.** The revised transfer reads all three operands before writing and computes dirty reads before clearing destination bits. That correctly distinguishes W multiplicands from the X accumulator. Add `umaddl x16,w16,w16,x16` with dirty x16, which must fail, and the same instruction with xzr as accumulator, which must produce a clean X result. Test both across joins. Longer term, describe operand read widths and destination effects centrally to reduce instruction-specific exceptions.

**Rust comparison.** Keep Rust shipping. Compare equivalent optimized Rust and shipping Rust separately, including inlining, caller register preparation, spills and integrated memory costs. Use paired measurements with uncertainty across misses, early hits and late hits. K could retain the zero-based index until equality, increment only on mismatch and branch directly to miss on exhaustion, eliminating hit-path bookkeeping while preserving first-match semantics and bounds checks. Verify linked O2 behavior independently before timing.
