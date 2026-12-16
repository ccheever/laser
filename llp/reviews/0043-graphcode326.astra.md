# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode326.txt, SHA-256 8ad040a5f2cca0aa05a3456173e7294d23a98e0508c7d220baeed36b04706916

1. **High — Aliased exported arguments can change results.** In `a.total + bump(edit n:b.total)`, let both exported edit parameters point to the same record initially containing 4. `must_sequence` compares local IDs, so the earlier read can remain deferred past the commit to `b`. That yields 10 instead of 9. Conservatively capture earlier reads across potentially aliasing parameter writes unless disjointness is established.

2. **High — Nested guards can lose short-circuit protection.** `flags[i].valid=(d!=0 and buf[1/d]==0)==true` bypasses `value`’s guard expansion because the outer operation is comparison. `expr` emits a guarded expression containing `.at`, risking an unconditional load during ANF lowering. Recursively lower guarded subexpressions at their evaluation positions. Test `d=0` across execution backends and verify that an invalid destination still traps first.

3. **Medium — `lower-k` validates source equality against the wrong scope.** `checked_view` accepts matching text from *any* graph module. If the entry changes between reads and a dependency contains its previous text, validation can succeed for a different entry. Match the canonical entry identity and source, or emit directly from the validated snapshot.

4. **Medium — Repeated overlap scans add quadratic compiler work.** A chain such as `f(x,f(y,f(z,...)))` recursively revisits each subtree at every multiargument call, even without edits. Compute binding-use summaries once during elaboration.

**Rust comparison:** Match checked arithmetic, trap precedence, aliasing and staged commits. Measure idiomatic Rust separately. K could scalarize row snapshots and emit only changed-field stores after successful evaluation, retaining both logical bounds checks and ownership guarantees. The packet establishes no performance advantage.
