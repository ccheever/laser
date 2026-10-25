# S3 Machine package carries redundant poolBaseAligned and frameNoWrap fields

**Status:** Open
**Systems:** Validator, Showcase
**Author:** Charlie Cheever
**Date:** 2026-10-25

[observed] Fable's review of the S3 machine package (2026-10-25) found two
fields of the entry predicate in
`validator/Validator/Showcase/FragmentV1Machine.lean` that follow from facts
every consumer already holds:

- `poolBaseAligned` (line 219): follows from InputContract's pool-region
  alignment, the `pools` field (`imageBase + offset`), `pool_noWrap`, and
  `PoolBytes` (`offset % alignment = 0`).
- `frameNoWrap` (line 226): is `privateFrameRegion_noWrap` of InputContract.

Neither weakens soundness; each is an extra obligation on `Coverage`,
`StateRel.artifactEntry` and the raw-run corollary, all of which S3 already
discharges for the lexer image. The same review asked for a
`completion_unique` lemma or comment: `ExternalReturnOnlyAtCompletion`
admits at most one fuel, so the ABI conjunct's `∀ fuel final` is about the
completed run.

[inferred] Deferred past S3's merge by the orchestrating agent: removing the
fields edits a three-family-reviewed public statement and rebuilds the
largest proof chain, for no gain in trust. Fix: delete both fields, state
them as theorems beside `pool_noWrap`, add `completion_unique`, and rerun
the S3 audit.
