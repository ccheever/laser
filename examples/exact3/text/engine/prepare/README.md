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
| Prepared::prepare, prepare_editable, prepare_steps | te_part_end, te_prepare_span, te_prepare_glyph, te_measure_cell, te_trim_first, te_trim_last, te_prepare_exact_* | One charge before a scheduled poll. The final owner releases child tables |

Rust currently retains the typed job, style validation, shared Rc and table
storage. Borrowed K rows expire on return. The K poll state persists by value. Publication
requires a successful return. A trap discards unpublished results.

## What the checks establish

The portable manifest in join.txt supplies 24 runtime entries. The
adapter loans validated Flow text and initialized numeric buffers. Run
and glyph projection use one cursor per immutable flow. Raw public text
enters through Items and the producer APIs. A rejected projection leaves
both cursor and advances untouched. Cell widths, tab stops, edge sums and
prefixes preserve the operation order in the pin.

The adapter keeps the async body, style and calc admission, typed
producer calls, run and metrics storage, shaper and layout callbacks,
allocation of public Rust tables and Rc views. K charges the outer
poll, accepts its response once and chooses cancellation. Rust drops
the pin and moves Items into the layout release queue. The K-only
session in native.txt owns its arena rows, paired restart IDs, filtered
search, core publication, holds, shape tickets and page retirement.
The Rust adapters do not yet consume those session arrays.

* `./check.sh` refreshes comparisons with the pinned Rust source,
  verifies stored vector bytes, runs the K suites, verifies both
  targets with Lean, runs Wasm and compares both Cargo suites by test
  name. The Rust harness appends probes in scratch, including expressions
  lifted from private functions. No test file is patched. The extra
  trace restores each entry's original enclosing method in turn.
  Multiple entries can share a method. Each bypass must preserve the
  stock digest and fail the native return audit for that entry.
* `./check.sh k` rebuilds and replays stored vectors with RUST_TREE
  pointing to a nonexistent directory. Both manifests use the frozen
  files in the parent engine directory.
* `./check.sh sweep` and `./check.sh tables sweep` refresh the two
  kmutate samples. Each uses two jobs and at most 40 faults per file.
  The normal check verifies their input hashes. See mutation-survivors.tsv
  for equivalent edits. The saved seeded failures in seeds.json are
  keyed by joined mutant, vectors, test runner and compiler.
* `./check.sh bench` compares release examples using the same 271
  paragraphs, counting allocator, offers, checksums and live-byte
  measurements. Columns in bench.json are Rust, adapted K and Rust repeat.

## Size

The eight K implementation files have 372 lines. Scaffolding under
oracle comprises 69 lines of Rust adapter fragments, 321 lines of
Rust probes and benchmarking, 768 lines of Python including the adapter
stagers, 398 lines of K replay and 17 lines of JS. The parent harness,
shared declarations, generated bindings and binary fixtures are excluded.
Coverage uses the lead inventory's newline-split convention, which
counts one terminal empty entry per Rust file.
