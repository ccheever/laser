# LLP 0049.017.008, Resuming an edit — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resumeplan151.txt, SHA-256 e746be02b88c155834c5c6be0bc8b38ee1f87ed19dfb7488614afbd3ff10ba92

**Verdict: Addresses the prior blockers; ready to implement with minor safeguards.**

**Resolved**
- **Generic traversal (`Laser.Edit.Prefix`):** `walk`, `bound`, `append`, `frame`, and `describes` are sound and decoupled from K and Arm64. `append` needs no disjointness; `describes` cleanly isolates `Separate`. Stateful/indexed operations (e.g., decoder scratch rows) will still need state threaded through `Action`.
- **Nested-client rule:** Restricting calls to acyclic earlier `u32`-returning clients with exact local/mode matching, fresh local state, threaded `heap`, unchanged caller `views`, and failure on absent or `.more` (unfinished) results is sound. Routing calls through `callee.start` and `callee.body hook fuel` reduces definitionally to `callee.apply` at `hook := svc.invoke`, preserving `Client.substitute` and enabling modular caller proofs.
- **Observer & failure semantics:** `last` exercises post-call heap visibility and disambiguates outcomes without polluting `split`. Treating `none` as lack of evidence and restricting theorems to final initialized heap equality honestly resolves failure-conflation and transient-write limits.

**Material blockers / gaps**
1. **Quantification:** The emitter still types `K.Client` against concrete `trial caller`; generalize to arbitrary `p`, `c` (or prove over `body`/`Hook`) before instantiating `Connected`.
2. **Arm64 W-store:** Still needed in the decoder, including AArch64 `Rt ≠ Rn` writeback rejection.
3. **Evidence plan:** Since `Option` still conflates traps with fuel exhaustion, negative tests (changed slot, wrong-end read, stale heap) must verify concrete wrong outputs rather than `none`, paired with linked trials for boundary cuts, stops, and dirty upper halves.
