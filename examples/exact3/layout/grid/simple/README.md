# Simple inline solver

The lead reserved simple in 319e54eca. The question belongs to the
job. Each run takes its own observation mark, prebuilt guard and
provisional child list. A nested repair has its own mark. A declined
repair can continue into sparse placement. A declined or refused
outer run restores the original mark. Only the accepted layout
transfers the root and publishes its observation serial.

| Rust operation | K interface | State |
|---|---|---|
| try_answer_cold_grid | gd_try_answer_cold_grid | K selects rollback or transfer from the terminal result. |
| try_answer_cold_grid_inner | gd_simple_begin, gd_simple_step | K owns phase, admission, patch fallback, transient decline, child requests and credit. |
| Column and row initialization | gd_simple_track, gd_simple_bound | K checks track kinds and contributions. The sizing group finalizes each axis. |
| Sparse scan | gd_simple_child, gd_simple_place | K orders visible children and assigns cells in one pass. |
| Measurement and final layout | gd_simple_probe, gd_simple_final | K selects reuse, previous, cache or solve. The API keeps typed spaces, fragments and leaf memos. |
| Publication | gd_simple_place_child, gd_simple_finish | K reduces proof, baselines, scroll span and observations. Each successful transfer consumes a hold. |

The first standalone replay checks admission and the sparse cursor.
It calls the four unmodified repair cases in a disposable Rust copy.
Those cases reached the admission gate 16 times. The supplemental
transaction and sparse fixtures supply the placement rows. Together
they give 264 distinct comparisons and six fixed mutations. The root
frame still runs the pinned cold solver.
