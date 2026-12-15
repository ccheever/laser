# Publication group

This is the publish part of the [engine plan](../PLAN.md). The table
describes the target interface. [Coverage](coverage.csv) records the
implemented subset. Only set_row_pairs is externally public in these
six files. Publisher and its public methods are crate-internal.

| Rust item | K counterpart | Owner and transfer |
| --- | --- | --- |
| Publisher, new, session, set_generation | CePublisher, ce_publish_new, ce_publish_session, ce_publish_generation | One publisher per session, nonzero identity. Keep the sequence across generation changes. |
| based, acknowledge, refused | ce_publish_based, ce_publish_ack, ce_publish_reset | Publisher holds the last acknowledgement and at most one flight. A duplicate receipt leaves a newer flight alone. Refusal invalidates the base. |
| mark_input_stamp, forget_input_stamp, canonical_stamp | ce_publish_mark, ce_publish_forget, ce_publish_stamp | Development stamp belongs to the publisher. |
| Change (items, rows, removals, replaces) | ce_publish_encode | Projection lends preorder items and transfers keyed side rows, removals and pair hints. The revision owns copied children and UTF-8. |
| make, compared, change, empty_delta | ce_publish_make, ce_publish_compare, ce_publish_change, ce_publish_empty | Publisher chooses whole, diff, staged or forced empty. A failed encode cannot advance sequence. |
| fold_behind, snapshot | ce_publish_fold, ce_publish_drain | Publisher retains shown nodes, child lists, navigation entries and up to 64 unapplied deltas. A read drains them. |
| CoreEngine::set_row_pairs, virtualized_list_node_ids_with, attach_row_pairs | ce_set_row_pairs, ce_publish_parents, ce_publish_attach | View owns optional callback handle. The engine group's collector borrows old numbering and the matching row index. |
| settle | ce_settle, ce_acknowledge, ce_refuse | Check caller identity before session receipt. Clear matching command and dialog flights on refusal. Session owns epochs. |
| take_whole_revision, walk_native, finish_native_delta, delta, freeze_revision | ce_take_revision, ce_publish_walk, ce_publish_effect, ce_publish_delta, ce_publish_freeze | Projection lends candidate state. Install numbers only on success. Session freezes reader. Input owns text and commands. |
| Seed, compare_publication | Rust oracle | Seeds instrument production code only in tests. The oracle compares revisions, tables and installed numbers. |
| kept_tests::{normal, seen, shown_agrees, settle, booted, first_difference, run, schedules, panic_text, Schedule} and generated, row_pairs | Rust oracle | Test schedules, fixtures and expected answers stay Rust. |

Use the pinned environment with RUST_TREE set to the Exact3 tree and
run ./check.sh here. Use ./check.sh bench for paired measurements.

## Receipt loan

Pass six u64 words in order. Session and generation identify the owner,
sequence is the last committed revision, then come the acknowledged
revision, optional flight, and development stamp. Revisions start at
one. A zero acknowledgement means the next revision must be whole.
ce_publish_ack returns 0 on acceptance, 1 for the wrong identity, 2
for bad ordering and 3 for the wrong loan size. A failure leaves every
word unchanged. A duplicate is accepted only for a nonzero base.

The small oracle compiles the exact acknowledge method from publisher.rs
against its live fields and replays the fixture's receipt sequence with
additional invalid and seeded inputs. This isolates the method and
excludes the engine. The larger Cargo oracle imports the unmodified
module and links the engine in a disposable checkout.

The differential harness uses 105 receipt rows (including a seeded
sequence) and 32 combinations for the opt-in setter and attachment
method. The two small harvesters compile the unchanged method bodies
with a reduced receiver. They cover exactly those methods. The Cargo
capture links the package at the pin, compiles its publisher module and
records eight delta headers and extents. The bridge must reproduce all
eight lines and pass the two original module tests. The other Rust
cases run through the native bridge. Test thread names and the set of
successful K calls for each selected case appear under observed in
evidence.json. This is call coverage. It does not imply that K alone
can run the engine.

## Candidate and row loans

A successful prepare writes five words in order (session, generation,
next revision, base, whole). An immediate apply must succeed or the
caller must retain the old state. Commit consumes only a matching
candidate. A late commit after refusal fails for a delta. The caller
holds one exclusive loan from prepare through commit. The development
stamp records even a failed publication attempt.

For encoding, list table ids in publication order, including removals.
Pass child counts first and UTF-8 byte lengths second. A successful
layout produces root count, mask, child and text lengths followed by
one offset per node or side row. The Rust bridge owns concrete
exact_scene values and transfers bytes at the offsets K supplied.
K validates the child and UTF-8 ranges during folding and copies
them to output loans. Rust converts these buffers to the concrete
Item and String representations. It rechecks UTF-8 on conversion. Rows remain unpublished on layout error.

For folding, supply one table at a time. Event keys use the generation
in the high word for nodes and the full visit for entries. Zero
payload denotes removal. The returned triples contain last key,
optional one-based payload, and optional one-based removal in the
held table. Hold the source revisions through assembly and apply.
The adapter currently holds the behind vector and drives Snapshot
application. It supplies typed equality on requested pairs.

The publish selectors request operations on the session, projection,
receiver and command queues. The adapter still runs the projection
and installation callbacks, native menu and dialogue resolution,
counter updates and payload cleanup. K reconciles covered headers
in slot order and returns indices into both loans. The engine applies
the resulting operations and retains the covered set.
The Rust application retains a row collector until K grants replacement.

The default check also stages the Cargo oracle in scratch. The pinned
tree must be present only for harvesting and integration. The k
argument uses committed observations alone. The unit argument runs
the cross-target and mutation checks without the Cargo suites.

## Reproduction and accounting

Source the lane environment and supply RUST_TREE if it differs from
the lane copy. All Cargo calls are offline and locked. The default
command builds both targets, verifies the recorded answers, checks
the mutations and runs the integrated suites. It records the failing
stock contract build and the full adapted build. When the latter
fails it runs the other targets separately. Exit status stays nonzero
on the fixture error. See [blockers](BLOCKERS.md).

* `./check.sh k` uses the checked-in vectors without a Rust checkout.
* `./check.sh unit` writes fresh evidence for the first two rungs only.
* `./check.sh bypass` runs the same publish tests with every bridge
  entry replaced by stock Rust. The answers still pass. The trace
  gate must reject this run for missing calls. The default command
  includes this negative control and the vendor snapshot check.
* `./check.sh native` repeats the native and typography configuration
  on the bridge already staged by the default command.
* `./check.sh bench` compares receipts and a whole plus four deltas
  against optimized Rust. It replaces baseline.txt and publication.txt.
* Run `kmutate publisher.lsrk --root . --run '/bin/bash check.sh k'`
  and repeat for publish.lsrk. The recorded trials use the default
  sample of 40 edits per file.

The two production files contain 421 K lines. The immutable vendor
copies provide base 007 text validation and scene table masks.
The Rust test harness and benchmarks use 254 lines, plus 449 Python
lines and 13 shell lines. The adapter uses 366 Rust lines and 133
Python lines. The private probes use 330 K lines. All counts use
wc -l. Exclude all of these supporting files, the Rust bodies left
in the scratch checkout and generated bindings from port totals.
