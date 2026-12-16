# Paragraph preparation

Run `./check.sh` from this directory with the compiler, Lean checker,
pins, cache, target directory and RUST_TREE from the port environment.
The lead's section runner stages copies of exact-text and exact-text-balance.
It records Rust vectors in a scratch copy. After the unchanged Cargo
suites, a separate trace checks each native binding and restores the
staged files. Use `./check.sh bench` for paired release measurements.

## Interface and ownership plan

The frozen descriptors live in ../shared.lsrk. IDs are relative to one
paragraph session. This table gives the target interface. See coverage.csv
for the smaller set of operations already substituted in the Rust tests.

| Rust surface | K counterpart | State and lifetime |
|---|---|---|
| BreakPoint { byte, kind }, new, byte() | TeBreakPoint, te_prepare_byte, byte field | Value, checked narrowing at construction |
| BreakFilter, default, Layout, MaxContent, MinContent | TeBreakFilter tags 0 (default), 1, 2, te_filter_break | View selects breaks without editing the core |
| LineOffer { width, indent, filter }, width(), default() | TeLineOffer, te_prepare_offer | Value in raw layout units |
| EditState { checkpoints, break_states, cluster_starts } | TeEditState with spans in the corresponding tables | Detached when editable, owned by the core |
| PreparedCore { flow, styles, bidi, breaks, itemization, runs, shape_failure } | Same fields of TePreparedCore | Core holds published producers and final failure |
| default_base, direction, joining, shaper_caps, all_breaks_prefix_exact, tab_size, edit | TePreparedCore fields, tab_size_bits, edit_state | Immutable after publication |
| PreparedCore::estimated_bytes, word_segmentations | te_retained, TePreparedCore.estimated_heap_bytes, rare segmentation span | Core owns estimate and optional tables |
| Prepared { core, settings, filter }, from_core, Deref | TePrepared, te_core_acquire, borrowed TePreparedCore | Each owning view takes one hold. PreparedRef borrows it |
| Prepared::resolve_settings | selection's te_settings_admit | Caller owns admitted settings |
| Prepared::offer, set_filter, switch_to_min_intrinsic_step | te_prepare_offer, te_prepare_width with filter 2 for minimum | Update view only, leave budget and cursors alone |
| Preparation::collect_items | flow item builder with release handle | Builder transfers to job |
| Preparation::new, step | TePreparation, te_preparation_step | Job owns inputs and unpublished results until ready, refused or cancelled |
| Prepared::prepare, prepare_editable, prepare_steps | te_part_end, te_prepare_span, te_prepare_glyph, te_prepare_forward, te_prepare_backward, te_measure_cell, te_trim_first, te_trim_last, te_prepare_exact_* | One charge before a scheduled poll. The final owner releases child tables |

Rust currently retains the typed job, style validation, shared Rc and table
storage. Borrowed K rows expire on return. The K poll state persists by value. Publication
requires a successful return. A trap discards unpublished results.

## What the checks establish

The portable manifest in join.txt supplies 27 adapter entries. The
adapter loans validated Flow text and initialized numeric buffers. Run
and glyph projection use one cursor per immutable flow. Raw public text
enters through Items and the producer APIs. A rejected projection leaves
both cursor and advances untouched. Cell widths, tab stops, edge sums and
prefixes preserve the operation order in the pin. K stores the running
widths, trim identity and pending BreakSpaces range in TePrepareScan.
Each call borrows a batch of TePrepareMeasure rows and writes the
corresponding TePrepareOutput rows. The adapter copies them to the
published Vecs. The reverse pass writes directly to the leading table.
Batch size limits scratch, independent of paragraph length.

TePrepareBound requests one end key per binary-search step. Its lower
bound locates a spaced hyphen and its upper bound locates a cached run.
K checks the paragraph-end exception. te_prepare_select scans batches
of up to 16 TeBreakPoint rows with the preceding style flags for minimum
width. Empty and exhausted slices keep their original index. The
generated numeric test also calls te_measure_cell directly. This explains
the additional diagnostic witness outside the 27 adapter entries.

The native owner builds add 22 calls to the portable adapter. The
preparation future holds TePrepareIndex for ordered rows, shape
tickets, safety and width projection. TePrepareView compares current
levels and projected columns and requests joining cluster keys. It
searches shared discretionary rows when more than one is present.
TePrepareSchedule owns the charge and resume state and the per-iterator
page queue. The adapter keeps the async driver, typed producer calls,
public Rust tables, settings, shaper and layout callbacks and Rc views.
The existing lease and table fixture still lives in a separate session.

* `./check.sh` refreshes comparisons with the pinned Rust source,
  verifies stored vector bytes, runs the K suites, verifies both
  targets with Lean, runs Wasm and compares both Cargo suites by test
  name. The Rust harness appends probes in scratch, including expressions
  lifted from private functions. No test file is patched. The extra
  trace restores each entry's original enclosing method in turn.
  Multiple entries can share a method. Each bypass must preserve the
  stock digest and fail the native return audit for that entry.
  A second control perturbs the successful value or output buffer of
  each binding independently. The trace must change or the test must
  fail. The generated floating inputs include both zeros, infinities,
  a quiet NaN and the smallest positive subnormal. These single-special
  cases compare all bits, including the quiet NaN used as input.
* `./check.sh k` rebuilds and replays stored vectors with RUST_TREE
  pointing to a nonexistent directory. Both manifests use the frozen
  files in the parent engine directory.
* `./check.sh sweep` checks the seven original files against the
  archived inputs at 15b28bdc85. Their per-file hashes were extracted
  after verifying the original aggregate digest. The session sample
  has its own pin and input digest. The full check validates both.
  `./check.sh widths test` replays just the new scan cases.
  `./check.sh widths sweep` samples only that module with two jobs
  and at most 40 edits. It uses fixed-vector Wasm replay first.
  Substitute `readers` for `widths` for the independent search suite.
  The width sample keeps the original script digest and a separate
  verifier digest after the dispatch change. Every command, vector,
  dependency and test digest is checked. The 34 targeted mutations
  retain their original joined input order, with the reader module
  tested independently. See mutation-survivors.tsv for equivalent edits.
* `./check.sh bench` compares release examples using the same 271
  paragraphs, counting allocator, offers, checksums and live-byte
  measurements. The reader workload runs eight passes over all stored
  breaks for filtering, joining and discretionary queries. Columns in
  bench.json are Rust, adapted K and Rust repeat. Each live-byte triple
  gives corpus retention and the changes after switching and reading.

* `./check.sh owner index`, `./check.sh owner view` and
  `./check.sh owner schedule` replay each native session from stored
  vectors. Add `--sample` to generate a new sample for a changed file.
  The fixed Rust driver links against generated C after checking that
  only implementation hashes changed in the binding. The index sample
  preserves one timeout, retried with the missing-tail test. The
  validator requires a passing control and a trap at that test.
* The benchmark also runs a separate peak-memory pass. The generated
  owner C uses a counting allocator there. Its bookkeeping header is
  excluded from requested bytes. The timed builds are uninstrumented
  apart from the original Rust allocator counters.

## Size

The thirteen K implementation files have 789 lines. Coverage counts the
physical Rust lines. Shared modules and generated bindings are excluded.
