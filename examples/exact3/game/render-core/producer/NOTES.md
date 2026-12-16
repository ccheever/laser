## For the lead

Add `contracts/declarations.lsrk` and `contracts/passes.lsrk` once to
shared/sources.order after epoch.lsrk. The producer needs RcPipelineBook,
rc_pipeline_book, rc_pipeline_new, rc_pipeline_bias, rc_pipeline_faces,
rc_pipeline_sample, rc_pipeline_register and the RcPassHooks operations.
Use a scratch staging directory for this addition until the lead merges it.
The group uses the 3,010 lines in inventory.csv. BRIEF.md lists 2,998
physical lines without the twelve terminal empty rows.

The upstream join.manifest() currently raises
`AssertionError: game/render-core/src/faults.rs` because values lists
237 vs inventory 238. Reconcile line conventions in the root.
The producer driver uses the GROUPS.tsv order and checks its own inventory.
