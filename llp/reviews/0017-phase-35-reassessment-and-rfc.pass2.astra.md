# Panel Review — LLP 0017 / LLP 0017.000 (Pass 2): Astra (`gpt-6-astra`, `max`)

- **Family:** OpenAI Codex (Astra)
- **Provider / Runtime:** `codex exec -m gpt-6-astra -c model_reasoning_effort="max" --sandbox read-only`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 2 panel review over frozen [pass2.panel-input](0017-phase-35-reassessment-and-rfc.pass2.panel-input.md); zero visibility into other panel seats.

---

1. **The export guard does not establish its claimed aliasing guarantee (§1.1.4).** It covers only `MutPtr`/`ConstPtr` parameters of compatible type. Yet by-value `Slice`/`MutSlice` descriptors also reference memory, and differently typed parameters can overlap through a record and its fields. This is fundamental because verification relies on Law-1 assumptions; omitting `restrict` does not protect checks deleted under invalid aliasing assumptions. Define the boundary contract over accessed memory regions, including descriptor pointees and subobjects. Check conflicting overlaps or restrict supported export signatures. Copying read-only inputs cannot resolve mutable/mutable overlap.

2. **Step 0 re-bundles the immediate hotfix with a substantial infrastructure project.** The first commit requires the full lowering matrix and a generator producing 200+ well-typed programs. That contradicts the central sequencing correction: repair the live miscompilation immediately, then unblock Phase 4 through splits. Both now depend on completing broad new testing infrastructure. Keep the hotfix’s necessary ownership and ABI corrections, focused regressions across affected parameter modes/types, and existing integration checks. Make the comprehensive matrix and generator a separate deliverable that does not block the repair or Edge-2 work.

**Verdict: Needs revision. Confidence: 90/100.**
