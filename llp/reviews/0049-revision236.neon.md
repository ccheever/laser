# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/revision236.txt, SHA-256 a5da47fd3532174b7c7ed98717708b57a3f4a9cb45d1bda572e15c51c6a15057

**Verdict: Satisfactory to experiment (no ratification).** The revision cleanly resolves prior blockers and enforces the boundary between inter-procedural caller composition (.000–.002) and ordinary checked loops (.003).

**Document Review (Blockers vs. Advice)**
- **013 (Research) — Ready.** Properly separates caller-graph trials from single-procedure capacity, freezes the toolchain before the second caller, and isolates cost components.
- **.000 (Regions) — Ready.** Region/callee-tagged per-call logs, reflexive exact equality, explicit unproved disjointness, and editing-only leaves resolve the framing and observation blockers.
- **.001 (Joins) — Ready.** Hand-authored plans, reachable-node bijections, predecessor-intersection checks, and edge-mutation refusals close the tautology gap. *Advice:* measure Lean kernel reduction time on 16-diamond graphs, not just graph-check time.
- **.002 (Reuse) — Ready.** Fresh in-run proof builds, axiom checks, dynamic Pilot tracing, and bridge-mutation tests resolve executable-correspondence and caching blockers.
- **.003 (Loop fragments) — One implementation blocker.** `check_paths` uses a single global `seen` array; counting shared suffixes against *every* reaching root requires per-root tracking, not the existing walk. *Advice:* explicitly verify W-register writes invalidate aliased X-register `.derived` facts in `apply`.

**Challenging Rust Comparisons**
Constructed callers lack a shipping Rust baseline. Comparing K's `@export_abi` leaf calls against inlined/LTO Rust is mismatched because inlining elides reads that `Together`/`Commute` require. Treat ABI-matched separate Rust as the like-for-like control, label inlined Rust out-of-contract, and benchmark beyond L2 cache where memory bandwidth dominates.

**Beating Rust with the Same Guarantees**
1. Use `.003` retained addresses to drop redundant address recalculations (e.g., `brighten`'s second `add x6`).
2. Leverage proven disjointness and exact lengths to eliminate LLVM's runtime alias checks and vector epilogues.
3. Fuse sequential passes inside one checked leaf under authorized `Commute` interleaving to cut memory traffic while preserving all observations.
