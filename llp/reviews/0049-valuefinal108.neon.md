# LLP 0049.002, Linked values — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuefinal108.txt, SHA-256 584f2b4196eb1e3b86d7ed24b711b0e5c4f16d8065d02428d0c9297ba648c3e8

**Disposition:** **Accept as an isolated verification experiment only (no ratification, no selection, codegen, or runtime use).**

**False-Positive / Blocker Audit:**
No soundness false-positive was found in the closed scalar model (`ValueModel.lean`), quotation (`value_input.rs`), or Lean proofs. Instruction masks (`decodeAt`), `Z`-flag semantics, `x17`/`x30` link separation, `U32` upper-bit poisoning (`load`/`narrow`), fail-closed traps and budgets, and `#print axioms` checks are consistent; `Claim` even holds under arbitrary slice aliasing.

No blocker prevents keeping this standalone trial, but **three blockers prevent productionization**:
1. **Unbound caller premise (`EqualLengths`):** `Short.partition` is hand-written rather than quoted from `clipped.lsrk`. A buggy caller passing unequal lengths to `clipped`'s direct body would satisfy `Claim trial .equal` while reading out of bounds.
2. **Brittle proof coupling:** `Pairs.action` and `Braid.action` hardcode raw IR local indices (`K.var 5`, etc.) and fixed PC offsets (`14`, `17`, `21`), making proofs fragile under minor IR or scheduling changes and expensive for fresh authors.
3. **Extra read (`extraRead`):** Safe only while external ownership, initialization, and single-threaded assumptions hold; unsafe if any weaken.

**Challenge to Rust Comparisons & How K Can Beat Rust:**
The reported 15.6–18.6% gap behind *matched optimized* Rust—with *shipping* Rust untested—is an incomplete comparison. Matched microbenchmarks omit shipping Rust's real-world overhead (bounds checks, error/dispatch paths, conservative alias guards), while this trial's scalar, 1x-unrolled direct bodies (including a 4-instruction `save`/`bl`/`restore`/`ret` tax per iteration in `pair_edit`) forfeit the exact optimizations (inlining, unrolling, `ldp`/`stp`, NEON) that let LLVM win.

K can beat Rust with the same guarantees by turning its explicit contracts (`no_gc`, `fuel`, `no_alloc`, exclusive `edit` slices, and verified domain preconditions) into **verified direct codegen** that LLVM cannot synthesize without runtime guards:
- Eliminate `bl`/link-save overhead via verified inlining into the hot loop.
- Use caller-proved `EqualLengths`/extent facts to drop per-iteration length checks and dual counters.
- Emit `ldp`/`stp`, 2x–4x unrolled, and NEON/SVE schedules without LLVM's alias-check prologues or panic/unwind tables.

**Highest-Return Remaining Test:**
Quote `clipped.lsrk`'s caller into Lean to prove `EqualLengths` directly from IR (with a negative test where a mutated caller breaks `EqualLengths`), and separately benchmark an inlined, `ldp`/`stp`-unrolled verified direct body against *both* matched optimized and shipping Rust.
