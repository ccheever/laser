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
| fold_behind, snapshot | CePublishQueue, CeShown, ce_shown_action, ce_shown_take | The K owner retains up to 64 unapplied deltas. A read drains them into the scene snapshot. |
| CoreEngine::set_row_pairs, virtualized_list_node_ids_with, attach_row_pairs | ce_register_pairs, ce_request_pairs, ce_publish_parents, ce_publish_attach, ce_publish_pair_source | View owns optional callback handle. The engine group's collector borrows old numbering and the matching row index. |
| settle | ce_settle, ce_publish_finish, CeReceiver, ce_command_ack | Check caller identity before session receipt. Clear matching command and dialog flights on refusal. Session owns epochs. |
| take_whole_revision, walk_native, finish_native_delta, delta, freeze_revision | ce_take_revision, ce_publish_walk, ce_publish_effect, ce_publish_delta, ce_publish_freeze, CeCoveredSlots, ce_headers_replace, ce_publish_work, CePublishView, ce_projection_offer, ce_projection_finish | Projection lends candidate state. Install numbers only on success. Session freezes reader. Input owns text and commands. |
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
eight lines and pass the two original module tests. Another capture
compares 96 raw geometry observations from Publisher::compared,
including both zero signs, infinities, NaN and subnormals on each
coordinate. The two outputs must match Rust byte for byte. The other Rust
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
K checks child ranges and UTF-8 when choosing a storage format.
A malformed named span keeps its original offsets and underlying
bytes until an ordered read or fold. A structural error in the loan
itself still fails at admission. Rows remain unpublished on layout
error.

For pending parts the native adapter owns a generated session. In K,
CePublishQueue retains a copy of each accepted packet. CePublishPart
and CePublishEvent live in rows.lsrk. The queue indexes nodes by id
and entries by visit. A folded read requests the corresponding held
keys and returns the merged packet. The bridge converts the packet
and applies it to Snapshot. The unfused path reads individual parts.
The original Rust debug comparison checks both results.

CeShown records the snapshot slot and orders the pending parts. K
detaches the batch before the adapter borrows a payload. Settlement
decides between deferring, applying parts in order, folding them or
applying directly. The host supplies typed scene reads and writes.
K computes child ranges and compares roots. The side table comparison
still borrows Rust values.

CePublishView owns the publication state and candidate descriptors.
A projection becomes active on encoder success, including a successful
empty update. A later presentation refusal updates receiver history,
leaving that base active. Each independent cache, receiver, command
store and dialog flight gets its own owner session. The bridge borrows
typed values only for the slot or span granted by K. Shared providers
are read from the checkout. No generated projection data is committed.

K selects the pair source, runs the default collector, computes
work charges and returns the settlement effects with the updated
hold. Rust retains the optional application callback, typed sides
and projection installation. These limits keep both production
rows partial. See BLOCKERS.md for reproduction steps.

One CePublishView session per header store holds the live
CeCoveredSlots record and ordered keys. The publication adapter
converts resolved slots to generation-high words. K traverses
monotone input in either direction and sorts mixed input with
base_sort64. It deduplicates the ordered keys and installs them
through ce_headers_replace. A changed result carries ordered
leaving and entering grants. Scroll tests membership through
ce_headers_contains and erases individual keys with ce_headers_edit.
Reset calls ce_headers_clear. The scratch buffers, including the
permutation and count workspace, are meaningful only on success.
A refused update preserves the live set and both difference grants.

The default check also stages the Cargo oracle in scratch. The pinned
tree must be present only for harvesting and integration. The k
argument uses committed observations alone. The unit argument runs
the cross-target and mutation checks without the Cargo suites.

## Reproduction and accounting

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
EXACT3_PIN and RUST_TREE for the pinned builds. The runner accepts
EXACT3_BASE as a fallback for RUST_TREE. Use a separate target directory
per concurrent full check. Results and logs stay in
`$CARGO_TARGET_DIR/ce-publish`. Reports here are reviewed snapshots.
Only the small K replay uses a temporary subdirectory for every run.
Cargo runs offline and locked.

Run `./check.sh` to build both targets, harvest Rust answers, test
the joined K, run the two million span comparisons and compare
the staged engine with stock. The regression check requires exact
agreement on a known contract compilation failure and runs each
other target. An unexpected failure anywhere fails the command.
The separate rung 3 result requires clean Rust suites. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the controls and their
limits.

* `./check.sh k` uses the checked-in vectors without a Rust checkout.
* `./check.sh unit` writes fresh evidence for the first two rungs only.
* `./check.sh bypass` runs the same publish tests with every bridge
  entry replaced by stock Rust. The answers still pass. The trace
  gate must reject this run for missing calls. The default command
  includes this negative control and the vendor snapshot check.
* `./check.sh native` repeats the native and typography configuration
  on the bridge already staged by the default command.
* `./check.sh bench` compares receipts and a whole plus four deltas
  against optimized Rust. It writes the timing files in run-bench.
* `./check.sh headers` follows bench. It measures set construction
  and differences after slot resolution. Both arms alternate two
  generations and retain the installed set. The meter separates
  initial allocation from replacement and includes K on Darwin.
* `./check.sh memory` follows bench on Darwin. It uses llvm-objcopy
  to meter malloc and realloc references in a separate scratch copy
  of the K archive. A large packet exercises the spill path.
* `./check.sh projection` links the sibling projection provider into
  a separate scratch bridge. It runs 17 scoped cases, checks the
  publication traces and records the projection calls in projection.json.
  The provider borrows visit rows and uses its own epoch and image
  owners. The projection manifests extend the original call list
  and pin the changed consumer bodies. The route provider supplies
  VisitRows to the engine and the tests.
* After the default build, `./check.sh commands` runs five delayed
  command histories in another scratch tree. It compares ordered payloads
  against stock and requires the K flight operations in the adapted run.
  It also compares malformed private revisions before and during folding.
* After the default build, `./check.sh edges` compares two million
  geometry decisions and two million covered-header updates with Rust.
* After commands, `./check.sh intmut` links the three K changes in
  the audit separately. The positive controls must pass. Each changed
  engine must fail the specified assertion.
* After projection, `./check.sh answers` substitutes an incorrect
  queue settlement, projection result and header replacement decision
  in the scratch binding.
  It requires the original Rust test to pass with the real result and
  fail with the substituted answer. The K call runs in both cases.

The mutation tool copies the group alone. From this directory, export
the sibling provider location for the copy, then run each sample.

```sh
export CE_ENGINE_ROOT="$(cd .. && pwd)"
kmutate publish.lsrk --root . --max 40 --jobs 2 --fast './check.sh controller' \
    --run './check.sh k' --out "$CARGO_TARGET_DIR/publish.tsv"
```

`python3 -B oracle/sweep.py` prints the sample input hashes. The
[mutation log](oracle/mutation/README.md) identifies each test version.

The local implementation totals 1102 K lines in rows.lsrk,
publisher.lsrk and publish.lsrk. Sibling providers and unchanged
vendor files are dependencies. The adapter directory totals 774 Rust
and 259 Python lines. Other oracle support including check.sh totals
765 Rust, 1567 Python, 1017 K, 28 shell and 14 JavaScript lines.
Reproductions add 27 K and 15 shell lines. Counts exclude generated
bindings, test inputs and stock Rust bodies.
