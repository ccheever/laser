# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hardware73.txt, SHA-256 acbddeab5d3c0882df40368b83a7254ee4d776b012a0db5fd7340f8b3d767aef

**Rust comparison & faster K route**
The 2.2–2.4% gap against "Rust with identical facts" understates the real headroom: "Original Rust rebuild" runs at 0.708–0.722× (nearly 30% faster), while K still emits 27–35 runtime checks and single-sweep specialization moved K by only −0.5% to +0.3%. Matching a constrained Rust control hides whole-region boundary, layout, and check overhead—and build-to-build variance exceeds within-build uncertainty. The faster K route preserving all guarantees is whole-region `machine arm64` lowering (like `solve`, absorbing validation, scan, both loops, and handler into one region without internal ABI splits) paired with checked symbolic summaries and independently replayed range, alignment, and nonwrapping certificates to elide the remaining 27–35 guards—not more specialized sweep forms.

**Bounded hardware trial: design**
A compiler example test emitting *only* a private, statically assembled differential harness from typed `Op` words after replay cleanly isolates production builds and selection while keeping user text away from any assembler.
- **Registers & NZCV:** Since `register()` restricts author code to `x0..x15` and `q0..q7, q16..q31`, reserving `x16`, `x17`, plus callee-saved scratch (`x19..x28`) for buffer bounds, allowance, and adapter state avoids collisions and preserves `x18`, `x29`, `x30`, and `sp`. Live NZCV preservation via `mrs`/`msr nzcv` driven by `inspect`'s liveness is sound only if liveness is exact; cross-check live-only mode against unconditional NZCV preservation in the trial.
- **Guards & relocation:** Check nonwrapping signed-delta arithmetic (including negative pre/post writeback as in `sweep`), both pair halves of `ldp`/`stp`, and write permissions *before* any state effect. Handle instrumentation growth overflowing `tbz`/`tbnz`'s signed 14-bit (±8192-word) span by either rejecting or emitting a verified inverted-branch trampoline.

**Tests**
Differentially compare Pilot K, the word interpreter, the instrumented harness, and Rust over `solve`, `sweep`, and independent algorithms. Explicitly test 1-byte out-of-bounds on both pair halves, negative-delta underflow and wrap, writeback leaving bounds, read-only stores, allowance exhaustion on branches and `ret`, live-NZCV across instrumented `cmp`/`cmn`/`subs`→`b.cc`, `tbz`/`tbnz` span limits, and mutated linked words.

**Independent linked checks & evidence**
Run an independent post-link decoder on final linked bytes verifying: verbatim authored non-branch words, exact relocated branch and return targets, complete pre-effect allowance and bounds guards, intact platform/stack/link registers, and NZCV restoration. Bind source, graph, deviations, and linked words into a hash-addressed record tagged **test-only, non-authorizing**.
