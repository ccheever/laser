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

Each invocation lends K 160 signed words for its continuation and 65
for a reply. The cursor advances only on the expected operation. K
selects each measured or reused child, the observation serial, relative
offset, row contribution and final proof. The adapter holds typed API
values and releases the current fragment if an operation fails.

The four original repair cases reach admission 16 times. Extra sparse,
automatic and fractional tracks exercise the remaining decisions. The
native comparison checks the Rust decision and remaining budget on
154 calls and compares 110 published tree snapshots. Of those calls
92 return answers. The regression replay records 18 representative
request sequences after checking the results against Rust. Its 272
distinct Rust input rows and the sequences run on three builds and Wasm.
