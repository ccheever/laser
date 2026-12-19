# LLP 0049.017.011, Composition by contract, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions.
**Input:** Laser-Ibex3.M7rKdG/panel/proof195.txt, SHA-256 8a8ccd5b7e373e95a0738a0240e888088c3b6bc61022465b2d1906e008ae8e4e

### Blockers (Proof-Library Experiment)

1. **Vacuous guard model (`Guards.lean`).** `permits`, `arms`, `cleared`, and `unknown` are pure arithmetic predicates disconnected from `writer.words`, `Epilogue`, `Supplies`, and `bridge`. `zeroIsAmbiguous` and `One.lean` check single concrete traces (`decide +kernel`), not universal writer exit properties.
   - *Fix:* Derive `arms` from `agrees`/`Epilogue` over `writer.words` (e.g., proving `cleared (W x) (W (u.r 6))` at all `clear-reg` exits), or explicitly demote `Guards.lean` to a model-only sanity check.

2. **Fragile rejection oracle (`replay.sh`).** Refusals rely on `grep` finding `sorryAx` for `$reject` in `Forward.log` after `lean` fails, which depends on Lean error recovery rather than a kernel-checked impossibility proof.
   - *Fix:* Prove explicit `¬ ∃ e : Epilogue, e.test = selected.test` or `¬ Supplies selected caller.ops` theorems for rejected cases, matching `noSlot` in `Lost.lean`.

3. **Evidence and reproducibility gaps.**
   - `constantFails` (`Ground.lean`) only checks one trace (`firstVisit`), not that `seven` cannot inhabit `Handoff`.
   - `Upper.lean` (`changedHigh`) checks `u.r 6 == 4294967295` without asserting that the published 64-bit cell has a differing high half.
   - Required per-transport file/line counts and full replay logs are omitted; `Image.lean`, `words.py`, and `upper.S` are absent from this packet.
   - *Fix:* Prove `¬ ∃ e : Epilogue, e.test = seven.test`, assert the published high word in `Upper.lean`, and include per-transport LOC tables and full `replay.sh` outputs.

### RFC Compliance (No Ratification)
The core library refactor (`Transport.lean`, `BridgeCalls.lean`, `Forward.lean`, `routes/next.lean`) meets the zero-edit x7 budget, keeps `Supplies` free of `pack`/`publishedEnv` and carrier-supplied hypotheses, and replaces `badPC=28` with label lookup (`FeedEntry.lean`). The blockers above prevent claiming full evidence compliance.

### Rust Comparison Challenge & How K Can Beat Rust
The RFC rightly notes K trails Rust (1.05–1.15× on Ibex3; 4.85× on Trail), but `compare.c` compares against un-inlined C-ABI calls rather than LTO-inlined safe Rust returning `&[u32]`. To beat optimized, shipping Rust with the same safety guarantees:
- **Verified uninitialized buffers:** Use `Ready` to skip zero-initializing `trail`/PC storage, where safe Rust must zero-fill or use `unsafe`.
- **Private multi-exit ABI:** Jump directly from `invalid` to the reject continuation and keep `(ptr, count, end)` in registers on `ok`, eliminating `Result` tag checks across separately compiled providers.
- **Verified register caching:** Use machine-checked `Loans` disjointness to cache the top ID in a register across loop iterations without `unsafe` or alias-analysis stalls.
