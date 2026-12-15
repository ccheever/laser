# LLP 0044, Performance control with evidence — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/controls206.txt, SHA-256 0038d66b1eb71fbe3af40ef0c04c009d9d3c1eb50a19800e8cea8b3fa7c49cbc

**Cross-cutting: Rust comparisons and K speedups**

Comparing K’s Clang-compiled C against Rust conflates language semantics with compiler metadata. Rust feeds LLVM `noalias`, `nonnull`, and `noundef` on `&mut` and slices, and inlines across crates; K’s emitted C hides its own aliasing and bounds guarantees behind opaque pointers and call boundaries. Forcing call boundaries in Rust only masks this asymmetry.

K can close the gap without weakening guarantees or adding unsafe hints by lowering facts it *already* proves:
1. Emit C `restrict` strictly where K’s lexical edit-loan rules already guarantee disjointness.
2. Provide checked bulk-slice operations (one `min(cap - len, n)` check plus `memcpy`) instead of per-element checked loops.
3. Enable cross-module inlining (e.g., single-TU C emission) to eliminate ABI overhead while preserving strict FP and trap semantics.

**Per-experiment evaluation**

- **0044.000 (Trust layout and resource queries) — Proceed.**
  The revision fixes invalid-entry leakage, drops speculative padding, and properly labels output as source IR. *Counterexample:* Binding to “selected width” is insufficient—two 32-bit targets (e.g., `wasm32` vs. x86-32) can disagree on `u64` alignment. Bind to the full target ABI instead.

- **0044.001 (Caller-owned byte cursor) — Revise.**
  The revision fixes partial-prefix refusal semantics, but benchmarking a per-byte checked cursor against a bulk Rust prefix copy tests whether Clang can recover `memcpy` from bytewise bounds checks. *Counterexample:* Checking capacity on every byte leaves branch and count overhead unless Clang completely elides it. Add a single-check bulk-prefix primitive to K so both languages execute the same algorithm.

- **0044.002 (Show optimized compiler product) — Proceed.**
  Including symbols, relocations, and the unchanged-bytes/changed-relocation control closes the main soundness hole. *Objection:* Since the revision rightly strips Lean of authority over the listing, restricting the only supported flag to the Lean release path needlessly inflates edit-to-answer latency. Support inspecting standard non-Lean release builds as well.

- **0044.003 (Check a local optimization independently) — Revise.**
  The borrowed scan, strict-FP rounding test, and boundary inspection are strong controls. *Objection:* Testing a hand-written register-only scalar assembly alternative is premature and brittle while emitter-level losses (missing `restrict`, unhoisted checks, ABI boundaries) remain unmeasured. Drop the scalar assembly test and use this slot to test safe C-emitter lowering of K’s existing loan and bounds guarantees.
