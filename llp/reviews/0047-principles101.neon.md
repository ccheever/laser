# LLP 0047.010, Laser K from first principles — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/principles101.txt, SHA-256 23465e546ea22f7695307601938e058a99abdca3edceb950363255ab456e96c4

### 1. Challenging the Rust Comparison & K Performance
Beating "original Rust" by 19–22% is a weak signal when K loses to compact tuned Rust by 8.3–9.2% and to the reusing cache consumer by 13–15%. Comparing `candidate.lsrm` against `expert` Rust exposes why: safe Rust wins through **algorithmic skipping** (`if !dirty { continue; }`), **packed fallthrough** (`a | (b<<32)`), and **caller-layout reuse**, whereas K's machine checker rejected packed loads, `ccmp`, parameterized gathers, and benign block reorderings (`windowOK`'s textual `pc` scan).

Yet K *can* beat optimized and shipping Rust with identical safety guarantees—not by micro-scheduling a handicapped leaf, but by exploiting what safe Rust cannot express without `unsafe`:
1. **Constructor-proven bounds/alignment elimination:** In `expert::other`, `inc[(a/4)]`, `inc[(h/4)]`, and `g.edges[..]` are data-dependent lookups that force safe Rust to retain bounds checks. K can carry immutable view invariants from the checked writer across the boundary to erase those checks soundly.
2. **Zero-copy native layout borrowing:** Eliminate the wide-scratch conversion tax causing the 13–15% consumer deficit.
3. **Unconstrained legal schedules:** Allow `dirty`-skip, packed comparisons, `ccmp`, and cross-call register conventions (`v0/v1` live across helpers) with exact machine control.

### 2. Comparing Approaches & Challenging the Small Typed Core
- **Evolution** (patching `index.rs`/`induction.rs`) fixes diagnostics cheaply but preserves listing-order fragility (`windowOK`) and solver-specific heuristics inside the trusted checker.
- **Incremental replacement (small typed core)** is a trap. Once a "small" IR tracks immutable-view identity, column versions, aliasing edits, failure ordering, flags, clobbers, and return continuations, the trusted core swells rather than shrinks. Worse, translating from K's current frontend risks importing Exact3-class silent-coercion bugs into a falsely trusted IR.
- **Clean sheet** avoids inherited lowering errors and enables radical layouts, but risks unbounded per-schedule proof effort unless checking is local and automated.
- **Parallelism:** Run **Evolution** strictly as a diagnostic control alongside **one clean-sheet relational validator**. Do not fund a mid-stack typed-core adapter in parallel.

### 3. Strongest Architecture: CFG-First Proof-Carrying Boundary
Keep K's source semantics and lexical ownership unchanged; split verification into three thin, auditable layers:
1. **Fail-closed source oracle:** Reject unresolved calls and dynamic-needle coercions (Exact3) before any lowering.
2. **Typed view-fact contracts:** Attach constructor-proven relational facts (e.g., `aligned4(h) ∧ h < len(inc)`) to immutable views, with versioned mutable loans invalidated on any aliasing edit.
3. **CFG-based post-schedule validator (CompCert/FunTAL-style):** Replace `windowOK`'s textual-order scan with domination + forward dataflow over arbitrary Arm64 CFGs (supporting `ccmp`, packed loads, `bl` continuations, and `dirty`-skip). Report pinpoint `(block, inst, missing_fact)` failures.

### 4. Workload, Holdout, Costs & Stop Criteria
- **Shared frozen workload:** Full integrated Ibex3 liveness borrowing the caller's native layout (no free marshaling), requiring packed fallthrough, `dirty`-skip, reordered handler blocks, and bounds-check-free indexed gathers—timed end-to-end against tuned safe Rust and shipping Rust.
- **Independent holdout:** Frozen until rules lock—an Exact3-style byte-window matcher plus a compressed-graph dominator/union-find sweep with dynamic needles, aliasing edits, and variable-stride jumps.
- **Costs:** 2 engineer-days for Phase 1 (1d Evolution control, 1d CFG-validator prototype), +1d independent review, +1d holdout transfer only after passing review. Reuse existing toolchain; zero production adoption.
- **Stop criteria:** Any wrong answer, Exact3-style silent coercion, untracked permission, or stale-view reuse; any rejection of a benign block reordering; >0 solver-specific rules needed on the holdout; or failure to beat tuned safe Rust (both link-order 95% CI upper bounds <0.99 after noise/spread margin) at the full integrated boundary.

### 5. Risks of This Framing
- Fixing the writer and wide layout hides K's real advantage (view-fact check elimination) and real cost (conversion).
- Isolating a 141-word leaf invites micro-tuning while algorithmic (`!dirty`) and consumer-layout gaps dominate.
- Keeping "original Rust" as a headline baseline risks false confidence; shipping Rust is the true performance bar.
