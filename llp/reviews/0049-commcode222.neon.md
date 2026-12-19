# LLP 0049.017.010.003, Operand order in public entries — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/commcode222.txt, SHA-256 c91c9ce19681a01d49c1c2621b6ed5781cf0e9cacd7a7e2a97cb91f626844a5c

**Review (no ratification):**

**Obligations & Soundness:** The incremental proof in `check.lean.in` retains all original obligations except pure operand order on `+`, `^`, `&`, `|`. `E.arrange` excludes `.minus`, and `Trace.arrange` preserves effect and branch structure without reassociation or folding. `E.arrange_eval` and `Trace.arrange_run` prove semantic preservation for any comparator from commutativity alone. `equivalent` retains `replay words = some authored`, source `guarded`/`bounded`, full-register `statusZero`, and `runWide = run`, while adding independent `live.erase.guarded` and `live.erase.bounded` checks. ABI, `start`, `low`, `decode`, `machine`, and axiom checks are unchanged.

**Guards, Mixed Widths, Linked Identities:** Independent guards are enforced in `checked` before the disjunction. Erasing `.clip` before `canonical` handles mixed-width swaps cleanly (exercised by `merge`). `locate` still enforces exact word-for-word linked identity; `operand_swaps_preserve_the_guard_and_exact_link_demand` confirms an equivalent swapped instruction fails `--require-linked-entries` at `word 0`.

**Exact-First Performance:** Exact-first disjunction keeps overhead modest: +0.06–0.15s and +4–7 MB RSS on passing controls (`mix`, `deep128`, `double`, `join`), +0.14–0.46s on `mismatch` rejects, and 1.06–1.40s on `swapped`—all well under the 45s/2048 MB caps. One latent cost risk: `E.order` traverses expressions without sharing, so deeper `double`-style DAGs could degrade.

**Blockers vs. Fable's Section:** One gap: `tests.rs` covers mixed-width swaps, swapped subtraction, wrong values, reordered reads, different writes, swapped arms, and linked-word mismatch, but does not yet include the required test checking both Rust `mix` operand-order variants (`add w0,w8,w9` vs `add w0,w9,w8`) against one K body.

**Rust Comparison & How K Can Beat Rust:** The `rust_mix` baseline is a 12-word `unsafe` raw-pointer leaf rather than safe Rust, and matching hand-authored K assembly shows parity, not a compiler win. To beat shipping Rust with the same guarantees, K can exploit its proved disjoint-view, `no_alloc` ABI to emit branchless `csel` sequences, schedule loads across views where LLVM's C-ABI alias analysis must be conservative, and eliminate bounds/spill overhead across multi-block loops.

**Recommendation:** **Revise**—add the missing dual-Rust `mix` test against one K body; the Lean proof itself is sound.
