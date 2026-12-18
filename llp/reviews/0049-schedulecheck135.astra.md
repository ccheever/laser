# LLP 0049.014.002, Schedule proofs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedulecheck135.txt, SHA-256 6fa93c86675245508349e598ec01d4c406ffa84b211bda760aa790d32be0e785

**The frozen evidence supports the narrow reuse claim.** I found no soundness defect in the supplied revision. This is a read-only assessment, with revised replay results still pending.

- **Frozen experiment.** Both baselines passed in 2.860 and 12.117 seconds. The independent `delta` passed in 3.086 seconds with distinct body, caller-question and image hashes. Given the stated freeze chronology, this demonstrates unchanged application-proof reuse within the disclosed window interface. `early` and `placed` provide additional local evidence. `rebound` belongs to the subsequent revision.
- **Controls.** Five equivalent mutations passed. Twenty negative mutations failed at expected proof obligations, and `high` was refused during query. Both baseline drivers rejected stale hashes, missing direct-site evidence, altered image bytes and changed portable results. The reported axiom sets meet the stated restrictions.
- **Revision.** `cleared` proposes register roles using entry clears and loop writes. Entry and induction obligations still establish their values. Ambiguous choices can impair reuse without weakening the theorem. Deriving exit fuel from the decoded span retains explicit execution through return. The `target` and `opaque` probes usefully distinguish incorrect control flow from an undefined high-half read. `opaque` is a synthetic Lean-input mutation.
- **Remaining limitation.** The crossed-hash tests strengthen stale-evidence coverage, but their revised results remain outstanding. The frozen stale-source and stale-image harness checks diagnostic substrings without confirming the failing theorem. Applying the scoped diagnostic check already used by `controls.py` would improve attribution.

The packet supports schedule reuse within the tested interface. Reduced first-proof authoring effort remains unquantified. No broader schedule coverage, runtime improvement or production adoption follows.
