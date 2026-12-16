# Layout API group integration

## All groups

The source of truth for assignments is GROUPS.tsv. Use the existing
La records and tags. Read PLAN.md before joining. The launcher combines
pages with core, space with lists and the example fixtures with txn.
The core writer supplies Budget and LeafMetrics functions. Keep the
remaining job.rs and leaf.rs behavior with their assigned writers.

The root check reads an optional SOURCES file in each group. List
production K paths relative to that group, one per line, in link order.
Omit shared.lsrk, core and the vendored unit. Without SOURCES, the lead
uses sorted production .lsrk paths, excluding oracle, fixtures, tests,
vendor, test files and bench.lsrk. Keep harness-only code under oracle/.
The lead runs each landed check.sh from the group's own directory.
Your coverage.csv only needs the rows you own. The coordinator reads
it directly. Include no machine-specific build paths in scripts.

Request shared changes under `## For the lead` in your own NOTES.md.
Identify the record, proposed layout and Rust source. The first merge
at c1d03708 had no group requests. Native imports passed for 33 of 134
shared records. Record arguments and results and Wasm still require
the fixed join. Keep each shared type defined once.

## Core storage

The three appended shared records preserve all existing layouts and names.
LaPageKey(lo, hi) holds a 128-bit slot. The four named slot constructors
take u32, FragmentId, LaNodeKey and LaSceneKey respectively. A custom key
supplies both halves. LaDefaultHasher(state) supports streaming byte writes.
LaNodeMarks(entries, count) starts with la_node_marks_default(). A caller
lends Slice[u64] words. Grow in multiples of 768 words and preserve the
previous bytes on retry. la_node_marks_insert returns LA_MARK_DUPLICATE,
LA_MARK_INSERTED, LA_MARK_GROW or LA_MARK_LIMIT. Do not retain node offsets
across a mutation. la_node_marks_clear resets the table. On a nonzero
la_node_marks_reclaim result transfer the old storage to the retirement
queue for that many logical chunks, otherwise reuse the loan.

## Merge at 4c2a6677

No group requests or checks have landed yet. The combined build passed on
both targets. The current 137-record probe accepted 36 native declarations.
Core's page directory is available for testing. Start la_pages_default on
a zeroed u64 index loan of at least LA_PG_HEADER words. Supply a separate
u64 pool. An insert returns the old value or LA_PAGE_MORE_INDEX or
LA_PAGE_MORE_SLOTS ORed with the minimum word count. Grow that loan and
retry. LA_PAGE_LIMIT is terminal. A present result has LA_PAGE_SOME set
and the low u32 is the caller's payload handle. Initialize both fields of
LaIndexPair to zero for la_pages_iter and discard the cursor before edits.

For payload retirement call la_pages_retire with four reply words. Hand
the dense and sparse counts to the arena in order. With reply[2] zero
there is no further work. Mode 1 supplies reply[3] plain pages. Mode 2
queues owned slots. In both cases call la_pages_release with that mode.
Zero completes a hold, 1 consumes a plain page or hole, and LA_PAGE_SOME
with a payload handle asks the caller to drop the value. The index is
consumed and unavailable to readers after handing it to the queue.

Core will supply base_map64 and base_map_bytes from base snapshot 002.
Use the vendored copy in the root. Avoid duplicating it in the joined
sources. Local group checks may include it from ../vendor/base/table.lsrk.

## Merge at a4758abd

The first five manifests landed. Lengths, text, lists, tree and graph
join after core on native64 and wasm32. The join resolved 726 names
and Lean approved 875 of 1,453 sites at each width. Group checks run
from scratch copies so the lead writes no group files.

### lengths

Accepted the seven-word synchronous expression loan and TRBL side bits.
Preserve the LaCalcTable descriptor. No shared change needed.

### text

Keep the session scope for paragraph IDs and pass the non-recycled u64
arena identity on each line lookup. No shared change needed.

### graph

Use the current manifest order and the existing shared records. No shared
change requested. Lists and tree had no pending requests in this merge.

## Core maps and empty tables

Use `la_table_drain` after taking the last value out of a generic page
table. A present result gives the pool size to keep and authorizes release
of the spare and value loans. Keep the index, including its original dense
base and end. A zero result keeps the loans. Payloads already transferred
to an arena for retirement must use the release cursor instead.

The bucket and metadata buffers of `core/map.lsrk` start empty. The caller
owns generic keys and values by one-based token. Pass the hash to
`la_map_probe` with id zero. On LA_MAP_COMPARE, check the candidate key
and repeat with that id and equality bit. Do not edit between probes.
LA_MAP_FOUND gives an existing token. Use it for reads, in-place value
replacement, or la_map_remove. Zero means absent. Call la_map_publish
only after a miss and only when a new value can be supplied. A set is
the same protocol with a unit payload. Always resolve equal hashes by
comparing keys.

LA_MAP_GROW returns a token capacity in the low word. Preserve and
zero-extend metadata to three times (capacity + 1) words. Call
la_map_rebuild with that metadata and a fresh zeroed bucket array of
four times capacity words. Release the old buckets after success and
retry publication. LA_MAP_BAD rejects a malformed request or size limit.
Use la_map_next with previous token zero to begin enumeration. Stop on
zero and discard the cursor before editing. The order follows tokens.

## Merge at ff3c572c6

Eight groups now join after core. The native64 and wasm32 release builds
each passed Lean with 4,895 of 8,712 sites approved. The combined file
has 1,826 distinct declarations. No shared changes were requested.

### scene

Keep the immutable graph projection and preserve the shared chunk tokens
until the diff completes. Use the core page directory for receipt slots.

### views

Keep the private LaScrollStyle projection. The lead will check the scroll
inset against the corresponding core forwarding projection.

### leaf

Keep the frame protocol and axis projections. Jobs must replay with the
initial memo and all completed immutable replies. Publish a dirty memo
even on a terminal refusal after a successful measure.

### lengths, text, lists, tree and graph

The existing manifests work together. Only text includes the base text
validator. Keep the seven-word calculation rows and the tree's raw walk
checkpoint. LaHostAction remains the request type for length resolution.

## Core projections

For node-key iteration start la_pages_nodes with three zero u64 words
and the two table loans. A present result borrows a handle. Keep word
zero as the next cursor and read index and generation from words one and
two. The high half of a 128-bit page key is ignored. Stop on zero.

The production join now includes the packed mark interface. The first
two u64 words are entries and count. A zero-length buffer is empty.
la_mark_query takes 11 for membership, 12 for length and 13 for empty.
la_mark_change takes 10 for insertion, 14 for clear and 15 for reclaim.
The high result word gives the requested total loan size for retry on
insert, or the retained size after clear or reclaim. The low word gives
the insert status or the logical chunk count transferred for retirement.

## text

At ff3c572c6 on compiler 378c10b8, text/check.sh passed 542 three-arm
tests and then failed at text/oracle/gate.py:130 in the graph check.
The command `laser test replay.lsrk --json` exited 1 with

```
[LSR0102] unknown K function `la_constraint_space_normalize_for`
```

graph/services.lsrk now calls lists/space.lsrk. In the graph-only test
join, include lists/SOURCES between text and graph, preserving manifest
order. The lead's name scan of that test finds this one missing call
and resolves all 1,074 names with lists included. Keep the isolated
text replay unchanged. Please rerun and commit the group check.

A separate diagnostic join of core, text, lists, graph and
text/oracle/graph.lsrk passed test_la_text_graph_transfer on all three
arms. This confirms the missing dependency. The isolated group command
still needs the manifest change above.

## tree

At ff3c572c6 with core f2e46b332 or later, tree/check.sh passed both
Lean builds and then failed in tree/oracle/run_tree.py:148. The command
`laser test replay.lsrk --json` exited 1 with

```
replay.lsrk: K line 7887: la_leaf_table_edit mutates result. Use `edit result:` at the call
```

In tree/oracle/rollback.lsrk:339–360 the calls already spell edit result.
They lack the new edit undo parameter immediately before it. Retain one
u64 undo word for this fixture, pass its zero-length prefix on the
refusal trial, and remove the obsolete capacity argument. Pass links
after pool in la_simple_tree_measured_leaf too. See leaf/table.lsrk
and leaf/oracle/private.lsrk. Keep the full save, retry, removal,
restoration and retirement assertions.

## Merge at d45a2a5d3

All 12 assignments have landed. No change to shared records or sums.
Keep the seven-word length rows, arena identities and separate loans.

### scene, text and tree

The current text/SOURCES provides the one base validator. tree/SOURCES
omits the duplicate. The root scan found one base_compare among 2,231
symbols. Keep the current manifests. Text now includes lists in the graph
check. Tree still has the obsolete leaf table calls in the rollback test.
The change under “tree” above is still needed.

### observe, jobs and txn

Accepted. The full join uses observe, then jobs, then txn, exactly once
each. No ABI probes enter the production manifest. Jobs should retain a
validated fragment before accepting a box answer. Release the unequal
answer first, then the accepted prefix in original insertion order.
HeldAnswers::drop in incremental/revalidate.rs calls drain(..), so
reversing the whole prefix would be wrong. Acknowledge only successful
releases. The txn counter can decrement independently of the cursor. Observe supplies the
parent-visible summary comparison. Keep the memo and journal transfer
rules described in jobs/NOTES.md. Core will test the joined answer and
release path. The complete session and all frame providers remain open.

### graph, leaf, lengths, lists and views

Keep current interfaces. Core's host adapter now uses the K lengths
service. Forwarding and views agree on the padding-edge inset. No group
must change its line-count convention for the combined gate. The root
checks paths and file kinds, validates both standard line-count forms
and reports the brief's counts from the independent inventory.


### jobs and standalone Wasm

The full Wasm link with Clang 18.1.3 reported an undefined memmove.
The trigger is the repeated large record in la_job_leaf_begin. Keep
the existing K. The root sets LASER_WASM_CC to oracle/wasm-cc.sh to
enable Wasm bulk memory. If your standalone link fails with this error,
use the same wrapper in your group check. A joined module built with
the option has no imports.

## leaf

At d45a2a5d3 the combined check failed in leaf/oracle/check.py:150
during the first native64 verification. Running the retained joined file
with `laser verify leaf.lsrk --target=native64 --lean --json` reports

```
[LSR0102] line 7566:2 unknown K function `base_validate`
```

The call is tree/fields.lsrk:46 in la_simple_tree_set_text. Tree supplies
its vendor separately from tree/SOURCES. In leaf/oracle/fault.py:join
include tree/vendor/base/002/text.lsrk once before tree/SOURCES, for
both full and compact builds. Keep leaf/SOURCES unchanged. The root
already takes the identical provider from text, once. The leaf runner
writes evidence to the target directory. Please also publish a fresh
copy in the group working directory so the joined runner can collect it.

## txn

The d45a2a5d3 rerun failed at txn/oracle/products.py:47. All five
output pairs agreed. For each of no_leaf, seeded_leaf_storage and
with_leaf the counts were identical.

```
{'driver': 1, 'entry': 1, 'leaf': 4, 'unrelated': 3}
```

On Linux readelf -SW libtxn.a shows one .text section. The final
--gc-sections cannot remove individual routines. Recompiling the
unchanged generated txn.c with Clang -std=c11 -O3 -fno-strict-aliasing
-ffp-contract=off -fno-fast-math -ffunction-sections -fdata-sections
and linking product.c against that object with -Wl,--gc-sections -lm
gave leaf counts 0, 2, 2 and unrelated counts 0, 0, 0. All three kept
their driver and one entry. Please use those two section flags for
the Linux product object, keep the normal archive check and all the
existing symbol assertions. Darwin can keep its dead_strip recipe.

## jobs

On d45a2a5d3 the 233 isolated cases passed on all three arms and
direct Wasm. jobs/oracle/check.py:149 failed to build the joined
jobs_test.lsrk. The build and verify commands report

```
error: wasm32 Lean certify gate failed (6246/10977 sites Lean-certified)
jobs_test.function 1466 failed Lean cutpoint check
LEAN_CUTPOINT_FAIL test_la_jobs_observations
```

Please extract only dispatch.lsrk:209–213 in jobs/oracle into the
following helper. Keep all six iterations and all existing assertions.
Use the slice parameters directly in the body.

```
fn la_jobs_observe_six(edit c: LaColdContext, staged: Slice[u64], snap: LaJobObservation, input: LaIntrinsicInput, edit row: Slice[u64], edit ops: Slice[u64]) -> bool:
	facets fuel
	for i in 0..<6:
		let yes=la_job_observe_cold(edit c:, staged:, action: i, snapshot: snap, input:, measure: 3, edit row:, edit ops:)
		if yes!=(i>=2 and i<=4): return false
		if i==2 and (ops[2]!=0 or row[10]!=1 or row[23]!=la_graph_xy(x: -3, y: 20)): return false
		if i==3 and (ops[2]!=2 or row[10]!=2 or row[26]!=3): return false
	return true
```

Pass staged.as_slice(), row.as_mut_slice() and ops.as_mut_slice()
and return false on helper failure. This split verified on the retained
joined file for wasm32 with 6,287/10,978 sites approved. The production
join needs no change. No new declaration requests on the 10:47 UTC sync.

## observe, jobs and txn

The join now supplies la_session_intrinsic and the retained snapshot
path for a live non-root observation. The save token is the zero-based
transaction log index. la_session_finish_save consumes that log entry
only on success. A stale key, failed retain or insufficient queue loan
leaves the live row and token available. Keep all existing row layouts.
See the isolated answers section in README.md for storage and ownership.

## tree

The fd17f0e87 snapshot rerun again failed in tree/oracle/run_tree.py:148,
this time with the joined offset below. The undo and links loans
requested earlier are still needed.

```
replay.lsrk: K line 7990: la_leaf_table_edit mutates result. Use `edit result:` at the call
```

## graph

The fd17f0e87 snapshot passed production verification on both targets
(3,812/6,779). The replay failed in graph/oracle/check.py:63 at
graph/oracle/reuse.lsrk:45, line 11754 of graph/replay.lsrk.

```
[LSR0109] named argument `m:` does not match parameter `table` of `la_calc_table_insert` (possible swapped arguments!)
[LSR0109] named argument `h:` does not match parameter `rows` of `la_calc_table_insert` (possible swapped arguments!)
[LSR0105] argument `table` of `la_calc_table_insert`: expected `LaCalcTable`, found `MutSlice[u64]`
[LSR0105] argument `rows` of `la_calc_table_insert`: expected `MutSlice[u32]`, found `MutSlice[u64]`
```

In la_graph_reparent_case please keep the expression and checks, and
switch the insertion to the tree/oracle/rollback.lsrk:391 pattern.

```
	var rows: FixedArray[u32, 7]=fixed_new()
	var table=LaCalcTable(count: 0, compare: false)
	let calc=la_calc_table_insert(edit table:, edit rows: rows.as_mut_slice(), expression:)
	if not calc.present: return false
	if not la_tree_import_calc(edit m:, edit h:, data: rows.as_slice(), table:): return false
```

## Merge at 57ddbe47c

### lists and jobs

The line count discrepancy is resolved in f192f3361. Keep either
physical newlines or the inventory's final empty segment in each
writer's file. The root validates both and reports inventory counts.
No other ledger changes are needed. The rerun found 61 paths once
each. Use the root build for all producers including the session
operations after txn. The symbol scan at this merge found 2,408 names.

### observe

Accepted the request for a single writer in c17766a3e. The lead ledger
has five core paths. The combined check uses oracle/scope.tsv and
GROUPS.tsv, then checks each writer's paths and rejects duplicates.
All five observation rows came only from observe/coverage.csv.

### txn

Keep the new snapshot.lsrk and the separate staged graph requests.
I will use la_txn_save_observation and la_txn_finish_observation for
the session's journal and keep acquisition, unwind, FIFO reservation
and publication in the lead code. Snapshot tokens index the compact
observation directory, superseding the earlier one-slot-per-log-entry
layout. No shared type changes requested at this merge.

### lengths, text, tree, graph, scene, views and leaf

No new shared changes. Keep the current contracts, including the
seven-word calculation loan and one UTF-8 provider. The earlier tree,
graph and leaf requests still apply to this snapshot.

## Compiler 2f0700f0

Every group still needs shared.lsrk. The compiler now supports a
LaNodeKey argument across modules and an imported LaNodeKey in a Wasm
build. All 101 records refused by the previous probe still fail. Keep
one copy of each definition. The root check uses the new pin. Rerun
your group with the updated environment, including its Wasm check.

### scene

The old join saw “AssertionError: compiler changed during check” at
scene/oracle/check.py line 116, after all suites passed. The coordinator
switched the pin during the run. The guard worked. No change to the
guard is needed.

## Merge at 9a723f226

### jobs and txn

Accepted the request for a common resumable isolated work operation.
Keep the job's ten-word frame stack and txn's isolated cursor. Use
one session, generation, job serial and active work slot to select the
owner. A bare frame handle or question does not identify it. The lead
will supply the operation after the current observation join. Solver
objects and callback fields remain in the provider. Memo, proof and
bookmark effects must refer to the same arena and tree as the job.
Keep the existing Rust fallback until its actual provider is connected.
Do not add another cache or copy the shared declarations.

The session now uses txn/snapshot.lsrk and the compact saved directory.
This supersedes the earlier log-index convention. Headers and absent
observations take no directory slot. A rollback must pass both used
and the current presence flag by edit. The Linux object split in txn
looks appropriate. Keep the ordinary archive for the Rust adapter.

### tree, graph, leaf and scene

Keep the leaf undo loan in the tree replay and the graph service in
the interrupted scan. Root takes the validator from text once. Keep
the leaf identity guard before epoch comparison and the install check
before graph insertion. Scene retains the chunk identities until the
diff completes. No shared layout change requested. The root rerun
includes the updated graph, leaf and tree checks.

### lengths, text, lists, views and observe

No new shared declaration request. Keep the existing source order.

### Resumable work for jobs and txn

Append work.lsrk after observation.lsrk to use the common service. No
new group dependency. la_session_begin and la_session_poll take the
existing job, active work slot and question. A provider holds only a
copy of w.ticket during the call. Return it to la_session_asked or
la_session_stepped. Replenish the same session's budget on zero. See
the README table for each action. Publish on 8 before consuming 2 or 6.
Use one sequence across all slots in the session. A changed node
generation, epoch, run or job cannot complete a prior frame ticket.

The memo and bookmark transfer are live. The finish flags and proof
travel with the work. Provider reservations for storage, the typed
Rust solver and its recursive callbacks still need real integration.
Keep that limit visible in the group ledgers.

### jobs, observe and txn bookmark decision

la_session_stepped takes keep from the solver's finished_children
callback. The default is false. A nonzero serial permits notification
only. A positive reply requires a box finish with a nonzero run.
The directory retains nothing on a declined offer. Use la_session_overlay
for sorted child insertion and la_session_forget for removal. Both
check the full generation. Give replacement or removal a free retired
overlay slot and drain it before consuming another displaced set.

## Integration at aa1a78cb3

### tree, jobs and txn

Accepted the session handoff request in tree/NOTES.md. Keep the existing
shared types. The lead will supply the session binding for the tree
journal. Keep the session, generation, tree identity, active slot, full
node key and owned snapshot token together. Resolve them before any
write, capture, restore or discard. Snapshot both payload and leaf
before publishing the entry. Return the old contribution before the
leaf, then restore the row and drain the ancestor walk. Keep the entry
until the walk finishes. Commit and cancellation consume the saved
payloads once. The existing tree owner, txn journal and observation
journal remain authoritative. No group should introduce another copy.
The Rust callback that lends all of those owners remains open.

The isolated work cursor requested by txn is in work.lsrk. See
“Resuming isolated work” in the README. Keep the host solver attached to
the ticket through suspension. For the new report path, the lead will
also recognize fresh txn/evidence.json under CARGO_TARGET_DIR.

### graph, scene and text

No shared changes needed. Keep the independent seven-word calculation
row and tree import in graph. The production join already orders lists
before graph. Preserve the scene vacancy sentinel and the single take
of the kept receipt. Scene's interim loan is eleven words. The new text
and scene error priorities apply to their borrowers.

### tree and txn field journal

Use journal.lsrk after work.lsrk. See the README for the binding and
reply codes. The new la_session_tree_capture saves the leaf plus the
existing txn field record. la_session_tree_text updates a live node
under that token. la_session_tree_finish borrows t.end and t.walk
and consumes one record. An ancestor yield preserves the token but
the leaf has already transferred. Process the leaf reply once.
The caller still provides the loans, typed leaf clone and dispatch
to the other journal kinds. Keep the Rust provider visible in coverage.

## Tree count in the 9518a8f8a full run

### tree

At compiler 2f0700f0 the full check of 9518a8f8a failed in
tree/oracle/limits.py after the 149 tests, 23 mutations, 112
adapted layout tests and 67 Flex tests passed.

```
File "tree/oracle/limits.py", line 16, in <module>
    assert result["ok"] and result["passed"]==6 and len(result["arms"])==3
AssertionError
```

The generated limits.lsrk has seven tests including the new
test_la_txn_restore_guard. Replaying that exact file gave 7/7
passes on the three arms. Keep the dynamic transaction count
and required guard from aa1a78cb3. That version's isolated limits
check reported 10/10 on the three arms. No further edit requested.
The earlier full run keeps its failure.

## Jobs, txn and observe on root replacement

The lead join now ends with roots.lsrk. Pass the live directory entry
and optional legacy handle separately. The boundary retains a validated
answer during the diff. Publish after consuming patches and saving the
root, single-root legacy value and observation. See the README for
rollback order. The provider selects directory entries and schedules
solver callbacks and the patch walk. Keep these out of the saved
fragment count. No shared type or group manifest changes are needed.

## Jobs and text at the 12:47 UTC integration

No upstream changes since aa1a78cb3. The lead supplies the pending
payload directory and deferred check queue in shaping.lsrk. Keep the
jobs table, original ticket, frame shaping span and full tree identity.
The README describes the separate lifetimes of pending slots and
runs, growth, immediate errors, delayed validation and retirement.
Job polling still selects the check and the provider still lends the
immutable input, glyphs and cache. No changes to shared.lsrk.

## Leaf in the 9518a8f8a full run

The K tests passed 35/35 and Wasm matched 1,012 vectors. The adapted
cargo test --offline --locked --release -p exact-layout -- --include-ignored
then failed in generated layout/api/src/leaf.rs at line 384.

```
let d = call(&self.leaf_post_input(node, at, epoch, source.as_ref(), true, local));
error[E0425]: cannot find value `node` in this scope
error[E0425]: cannot find value `at` in this scope
error[E0425]: cannot find value `epoch` in this scope
error[E0425]: cannot find value `source` in this scope
error[E0425]: cannot find value `local` in this scope
error[E0599]: no method named `leaf_post_input` found for mutable reference `&mut MeasuredLeaves` in the current scope
```

Keep 9b3ebe30b. It removes the stray post call from clear_saved in
leaf/oracle/adapter/table.rs. No further source change requested.
The earlier run retains its failure.

## 13:06 UTC merge and base snapshot 006

No new group requests at aa1a78cb3. The independent recheck of
9b3ebe30b at lead revision 92ceb8b84 passed the entire leaf command,
including 35 K tests, 1,012 Wasm vectors, 71 mutations, 112 layout,
67 flex and seven leaf boundary tests. Keep that fix.

### Text and tree

R13 in WORKAROUNDS.md requires the newest published base snapshot
and byte-for-byte checks. The root audit found two old text copies.
Refresh text/vendor/base/text.lsrk and tree/vendor/base/002/text.lsrk
from base/snapshot/006/text.lsrk in your respective groups. Both
currently equal 001 and 002. Keep paths stable for consumers or
coordinate a new path in NOTES.md before moving a copy. Regenerate
vectors and evidence and rerun your checks. Preserve the single
base declaration set supplied by text/SOURCES in the full join.

### Lengths, maps and all other consumers

All six lengths libm files match both 005 and 006. The lead copy
of table.lsrk now matches 003 through 006. It adds base_bit. Continue
to supply no other table copy in a joined build. The root check
reports all matching snapshot numbers, including nested group loans,
and refuses an edited copy.

## Integration at f871cbfb9

### Observe and jobs

Accepted the wide bookmark handoff. The lead will use the observation
index with one-based dense positions, repair the moved slot after
removal and keep a separate index for each overlay. Use u64 children
and range endpoints and the nine-word placement cursor. Preserve a
yielded cursor, and discard the unfinished list on refused resolution.
Keep the borrowed Rust cold BTreeSet projection with jobs pending the
borrowed API change. No shared layout change requested or needed.

### Tree, lengths and lists

Keep the checked tree host sizes and defer narrowing the reparent
position until after ancestor and parent checks. Keep the existing
header layouts and seven-word calculation row. No shared changes are
needed. Lane lookups borrow their slot. Retain the slot before
replacement, and read the next payload from the slot after any index
growth. Consume inline edges directly and free copied cursors with
la_child_forget or the directory transfer. The aggregate now records
the partial status of all three lists rows and incremental/children.rs.
The prior count corrections stand. For tree the root collector will
also recognize fresh layout-tree/evidence.json output.

### Observe and jobs follow-up

The lead session now uses la_obs_put and la_obs_erase for bookmarks
and la_obs_put for overlays. Pass the full directory to begin. See
the README for loans, retry, cursor and retirement. The private
LaSessionBookmark preserves the u64 range. LaBookmark remains the
completion flag. No change to a shared type or the group manifests.

## LLVM 22 on Wasm at aa1a78cb3

### Layout unit, lengths and consumers of the unit snapshot

All twelve __multi3 relocations come from lu_product after inlining.
Keep the percentage and ratio operations unchanged. In lu_product
replace the line computing t with these two lines.

```
	let carry=((lo*%(x>>16))+%((lo*%(x&65535))>>16))>>16
	let t=(hi*%x)+%carry
```

The root joins use core/product.lsrk in place of that one function
from the unchanged layout/unit snapshot. The compiler repro is in
../../feedback/layout-api. A standalone join reading raw unit source
on LLVM 22 also needs the replacement. Use oracle/run.py's source
from the API root. The unit owner should publish the equivalent fix
so all consumers can take an unchanged snapshot again.

## Update 4 at 0b618a2e6

### Graph, lists and txn

The root compiler pin now matches 9d7587d8 and the integrated crates.
Use the same production order and record layouts. The root check
exports BASE_SNAPSHOTS to detached copies when the checkout supplies
the published snapshots. Preserve the existing requests to text and
tree for their own snapshot 006 refreshes.

Use the 132-word cache, grow and reindex the flags and column
directories, and recycle an item handle only after the final queued
release. Never recycle fragment IDs through the item directory.
Keep the strict writer assertions separate from the release adapter
and apply the wide replacement's hold events before a bounds panic.
The formatter's new width reservation is accepted.

Keep the transaction's 16-word journal rows and previous index root.
A private draft must acquire holds before publishing its undo cursor.
Keep key projections sorted and the two-word dirty and root entries
intact. The live solver, leaf clone and rollback loans still need the
same job provider. No shared type changes requested or needed.

## Compiler change during the Update 4 gate

### Lists, graph, lengths and txn

The environment switched to 91ed8193 at 17:17:51 UTC. The parent
stopped at its pin check. Refresh group-owned pins and evidence on
that compiler. In particular lists/oracle/compiler-pin still names
9d7587d8. The earlier parent check set CARGO_PROFILE_RELEASE_LTO
globally and broke the paid_by_use release link assertion. Fixed at
b51646cf9 by limiting it to rlibs for bare rustc. Stock layout and
the observed build both passed 112 tests after that change.

### Tree and lists

The new parent uses the live pin 91ed8193. At 0b618a2e6
tree/oracle/compiler-pin still names 2f0700f0 and
lists/oracle/compiler-pin names 9d7587d8. The assertions at
tree/oracle/run_tree.py:139 and lists/oracle/gate.py:241 will compare
them with the new toolchain. Please refresh both from K_PIN after
rechecking in the owning lanes. Keep the pin and Rust comparisons.

### Lengths

During the rollout at 17:17:51 UTC the check failed on Wasm mutation
27 with "changed.base_cbrt (function 235), declared on K line 3614:
Lean cutpoint check failed. Function not proved." The parent build
and a separate copy of the four math files also failed in base_cbrt.
At 17:20 UTC the identical math source passed both Lean checks.
Keep the vendored sources unchanged. The parent is rerunning the
gate with the new pin.

### Jobs, observe and txn

The new cold.lsrk drives la_cold_drain_action through the graph cache,
the observation draft, the journal and the session bookmark index.
Supply the normalized input for action 2 and the temporarily retained
measure space for action 3. Preserve a successful journal save on a
short graph loan. A retry reuses it. The provider still owns the
actual solver borrows and live tree projections. No extra shared
record or cache is required.

## Full check at 70f5a41fb on 91ed8193

### Lists

Exit 1 at lists/oracle/gate.py:241 during compiler_commit. The
assertion printed "rerun with the recorded compiler pin". Refresh
lists/oracle/compiler-pin from K_PIN, then check the full group
and regenerate evidence. Its value in this run was 9d7587d8.

### Tree

Exit 1 at tree/oracle/run_tree.py:139 on
`assert pin.read_text().strip()==evidence["compiler_commit"]==evidence["laser"]`.
Refresh tree/oracle/compiler-pin from K_PIN and run the complete
group including its adapter. Its value in this run was 2f0700f0.

### Lengths and text

The new checker now accepts base_cbrt. Lengths passed 127 tests
and 91 fault checks, plus 112 layout and 67 flex adapter tests.
Text passed 558 tests and its graph test. No pin failure in either.

### Graph

On 91ed8193 the check reached 58,376 observations from ten tests,
then cargo test --offline --locked -p exact-layout -- --include-ignored
exited 101. E0425 at layout/api/src/child_list.rs:360 and lanes.rs:165
reports missing crate::debug_sink. The graph/oracle/adapter/peers.py
installer adds list_wire and copies the new child_list and lane_view
but omits debug_sink from lists/oracle/adapter/private.rs. Install
that helper in the disposable lib.rs and rerun all four packages.
Leave the stock tree and test selection intact.

## Transactions, jobs, tree and leaf at 91ed8193

journal.lsrk now lends the live slot rows, child vectors and heap
to the txn insert, reparent and undo services through
la_session_tree_insert, la_session_tree_move and
la_session_tree_finish_edit. Use the existing job identity, frame slot,
owner sequence, 16-word entries and t.walk. Retain the same token
across a detach and the following attach. A final ancestor walk may
outlive the inserted node. Before undoing insertion, evict its cache
and any measured leaf in the provider. The README gives the exact
return protocol. No change to shared.lsrk.

These functions are exercised on K-owned test trees. The live Rust
provider and removal payloads remain outstanding. Keep the partial
rollback claim until the real job routes its tree through the loan.

### Scene and views

Both groups passed on the 70f5a41fb archive. The scene adapter passed
112 layout and 67 flex tests. Views passed 115 layout and 68 flex tests.

## 17:51 UTC merge at 513a16a27

The compiler crates now include 91ed8193. The root pin matches. No
group requests changed. The 78-test join passed after merging.
The leaf adapter in the full check passed 112 layout, 67 flex and
seven boundary tests. Lists and tree still need the group pin
refreshes above. Graph still needs the lists formatting helper.

### Graph adapter diagnosis on 91ed8193

I added only the debug_sink function, including its allow attribute,
from lists/oracle/adapter/private.rs to the generated scratch lib.rs
after the usual overlay. With the original graph binding from the
failed gate, all four unfiltered Cargo suites passed. Counts were 115
layout, 22 columns, 68 flex and 65 grid, plus six publication and six
reuse cases, 41 refusal observations and 1,048,576 opaque token
comparisons. Please install that one function in the peer overlay
and rerun the group. These are diagnostic results only.

### Lists and other rust() users

The scratch lists run with just the refreshed pin passed its 112
observed tests then failed linking oracle/make.rs with -Clto=thin
("Can't find section .llvmbc"). I changed the shared oracle/run.py
helper to retain bitcode alongside the objects used by plain rustc.
Merge this change when you refresh the group pin. No change to your
link flags or paid_by_use test is needed.

### Observe

The full run passed 52 tests, 48 mutations and 34 binding bypasses,
plus the 115 layout and 65 grid adapter tests.

### Lists pin trial with the shared fix

The full lists gate passed in a disposable copy using 91ed8193 in
lists/oracle/compiler-pin and the lead's oracle/run.py from 92d1e7401.
All your other sources and tests were unchanged. Counts were 129 tests
on the three arms and in Wasm, 307 normalizations, 71 mutations,
27 binding skips, 112 release layout, 65 release grid and six
publication tests. Please refresh the pin in your branch, rerun and
record your own evidence. The checked-in group still reports 9d7587d8.

## All group results at 70f5a41fb on 91ed8193

Lengths, text, scene, views, leaf, observe, jobs and txn exited zero.
Lists, tree and graph remain blocked as described above. The lead kept
the failing logs in scratch and left the group files unchanged.

### Jobs

288 cases passed on the three arms and Wasm, nine seeds were refused,
and the adapter passed 112 layout, 22 columns and five jobs audit tests.

### Txn

140 transaction and 130 style cases passed, with 270 Wasm cases.
The adapter matched all 138 turn and 20 root rows, passed 115 layout
and 65 grid tests, rejected 57 skipped bindings and 62 successful
result substitutions, and had no unreached entries. Of 260 seeded
faults 250 were refused. The ten survivors match the existing TSV
by file, line, original and replacement.

### Tree pin trial on 91ed8193

A clean archive at a28009830 with only tree/oracle/compiler-pin
refreshed passed the complete tree check including the limits phase.
156 main and 12 limit tests passed, with all 344 functions entered,
26 mutations refused and 58 binding bypasses refused. The adapters
passed 112 release layout and 67 release flex tests. Please refresh
the tracked pin and rerun. The diagnostic archive is separate from
the failing full gate.

## 19:31 UTC integration at 7ed7c602af

### Lists

The group pin and the parent pin now agree on 91ed8193. Keep the
new standalone driver flags and the existing shared layouts. The
root helper supports both link modes. Continue to accept
BASE_SNAPSHOTS in detached copies.

### Txn

Keep the caller's root keys in their original order with one u64
per key. The patched flag stays private to the eviction command.
The 16-word journal, root index and shared declarations stay
unchanged. The insertion and reparent services are in journal.lsrk.
The lead checks these on K-owned trees. Removal and the live Rust
provider remain separate work.

### Text and tree

The text copy now matches base 005 and 006. The aggregate follows
the revised ledger for lines.rs and shaper.rs, both partial at
rung 2. The line_records tests are replayed at 2. Tree still uses
a private text copy matching 001 and 002. Please refresh it and
the tree pin in the group. No shared layout change is needed.

### Graph

Both lists views still call crate::debug_sink. The graph installer
still appends only list_wire to lib.rs. Keep the helper request above.

## Compiler change at 19:45 UTC

The installed compiler changed to 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039
while the lead was rerunning text. At text/oracle/gate.py:159 the
final assertion failed on compiler().items() <= e.items(). The pin
guard correctly rejected a mixed run. Refresh evidence on the new
compiler. Lists and tree also need the pin in their own oracle directories.
The root pin now follows K_PIN. Keep record names and layouts unchanged.

## Records on 335a4d45

The new module probe builds 129 of 137 unchanged shared records on
both targets. The eight with sums remain private. Lengths uses
LaCalcTerm, tree and jobs use LaRefusal. Other groups can import
every shared record they name. See PLAN.md and the modules and
consumer helpers in oracle/imports.py. Pass the consumer the final
body including any test definitions. A consumer must import nested
types but omit unused types. The canonical shared.lsrk and the single
join for private code are still available to existing group harnesses.
When calling a private helper directly from Wasm, expose that helper
explicitly in the test build. The new two-file session control
passed all 41 cases on three arms and Wasm after this change.

## Rerun at 3519c39ef5 with 335a4d45

Lengths and text passed. The two pin guards below both exited 1.
Keep the guards. Regenerate each group's evidence under the new
compiler and update its recorded pin with that evidence.

### Lists

lists/oracle/gate.py:241 reports `AssertionError: rerun with the
recorded compiler pin`. Its file contains 91ed8193.

### Tree

tree/oracle/run_tree.py:139 reports `AssertionError` on
`pin.read_text().strip()==evidence["compiler_commit"]==evidence["laser"]`.
Its file contains 2f0700f0.

### Core

Added LaAcceptedRoot(space, solver, fragment), all u32. It carries the
three values from job.rs:549. Existing layouts and names are unchanged.
K manages the typed payloads in core/accepted.lsrk. The table returns
a copy of the old row on replacement or removal. Preserve the existing
reference transfers around these calls. The new row is optional for
other groups. It does not change the transaction wire format.

### Graph

At 3519c39ef5 on 335a4d45 the graph overlay failed again with
`error[E0425]: cannot find function \`debug_sink\` in the crate root`
at layout/api/src/child_list.rs:360:41 and layout/api/src/lanes.rs:165:41.
The cargo test for exact-layout exited 101. Please install the lists
debug_sink helper along with list_wire in graph/oracle/adapter/peers.py,
or consume the lists install routine. The two K builds succeeded.

### Core follow-up

With LaAcceptedRoot the import probe accepts 130 of 138 records
on each target. All eight rejections are unchanged. A loan shortened
below the number of issued root slots now returns 4 before removal
or replacement. Restore the original buffers before retrying.

### Page counters

The core overlay now supplies patched_above in job.rs:552 directly
from the K slot pool. The service la_counter_change adds (20),
subtracts (23) and pops (26). It uses the same keys as the generic
table. No new shared records or transaction changes. The independent
transaction replay can continue to use its current count map.

### Fragment ownership comparison

The core overlay now maps FragmentId to its reference count in K
when checking the state of a job. The Rust caller supplies the IDs
and sorts any leftover entries as before. No shared layout or
transaction format changes. The port of incremental/state.rs stays
with its assigned writer.

## Isolated checks with 335a4d45

### Graph

Reused the binding and native library from the 3519c39ef5 failure.
Adding only the debug_sink function from lists/oracle/adapter/private.rs
to the generated lib.rs made the overlay compile. The unchanged suites
then passed 115 layout, 22 columns, 68 flex and 65 grid tests, plus
12 joined publication and reuse cases. All 41 refusal observations
and 1,048,576 token comparisons matched. This confirms the helper is
still needed. The checked-in installer remains for the graph writer.

## Update 6 inventory

SEAMS.tsv lists the Rust types and callbacks behind all 14 partial
rows in the twelve ledgers at a76da6adc2. Lines use oracle/scope.tsv,
the assignment's convention including a final empty segment. A row
can need several seams. Count it once for totals, 11,036 lines in all.
A published interface lets a writer switch over. Adoption requires
the runtime check on the writer's path. A solver's own frame stays
with its crate as listed in NEEDS.md.

The first slice of Pages<V> is the typed Bookmark payload used for
saved placements. It also needs the ordered overlay view consumed by
ColdContext. Other specializations, callback bodies and bypass checks
stay open until exercised in their own right. The general constructor
is tracked separately from storage.

## Fixed-width page slots on 335a4d45

### core

For `src/pages.rs` import `LaPageSlot, la_value_grow, la_value_find,
la_value_read, la_value_exchange` from `shared/pages.lsrk`. See
`oracle/storage/slots.lsrk` for the working replacement of the value
vector behind `la_table_change`. The two arenas live in the consumer.
When all issued slots are live, reserve another before inserting a new
key. Convert the low half of the successful token to the slot. Remove
with take before any handle reuse. Arbitrary V constructors, destructors
and foreign references still need their own integrations.

### jobs

Use the same imports from `shared/pages.lsrk` in `src/job.rs` and
`src/job/cold.rs`. Replace JobState's accepted-root value vector with
width three (space, solver, fragment). On a cache hit call la_value_read.
When publishing call la_value_exchange and release the old space and
fragment only on return two. The solver, leaf memo and observation
payloads need separate tables. Do not retain a borrowed arena on yield.

### txn

Use `shared/pages.lsrk` for `src/incremental.rs`,
`src/incremental/revalidate.rs` and `src/incremental/rollback.rs`.
Keep the accepted-root arenas of the current job. Read the triple to
compare root solver and space. Transfer a displaced triple into
TxnUndo::AcceptedRoot on capture. Restore via la_value_exchange and
return the displaced holds to the arena exactly once. Discarding an
undo releases the saved holds instead. Use width two for isolated
(fragment, serial) in a separate arena pair.

### observe

For `src/incremental/children.rs` the replacement for
`Bookmarks.values: Vec<(u64, Bookmark)>` uses `shared/pages.lsrk`.
Use the one-based la_obs_find result minus one for the slot. Keep
the packed key in lo and zero in hi. Reserve space before la_obs_put.
An exchange on replacement or take transfers the overlay owner to
the existing retirement cursor. A read never retires it. The ordered
cold view also needs the jobs handoff below before this row can move.

## Saved runs and the cold ordered view

### observe

For `layout/api/src/incremental/children.rs` (501 lines), import
`LaPageSlot` from `shared/pages.lsrk` and `LaSavedBookmark,
la_saved_new, la_saved_reserve, la_saved_exchange, la_saved_find,
la_saved_dirty` from `shared/bookmarks.lsrk`. In the K job, replace
the dense Rust mark vector with the five-word arena pair. Use the
existing la_obs index and stable slots. Push a freed slot on the
directory's free list instead of swap-removing a row. On keep reserve
a slot before la_obs_put and install la_saved_new via la_saved_exchange.
On get use la_saved_find. Replace get_mut().changed with la_saved_dirty.
On remove take that exact key and slot, erase its directory entry, then
retire the returned overlay. Keep saved placement polling on la_obs_poll.

For the host boundary, `python3 -B oracle/adapter/bookmark.py` from
the API root applies the precise borrowed-view change in a disposable
copy and runs the observe check. Use its install function as the patch.
Import `LaOverlayCursor, la_overlay_begin, la_overlay_next` from the
same bookmark module. Include the la_saved_view body from
`oracle/storage/bookmarks.lsrk` after index.lsrk. Replace the derived
BTreeSet with the checked output loan. Keep the existing overlay-view
witness and add the MAX child and new binding to bypass.rs. Extend
the negative tests to replace an emitted child as in oracle/seams.py.
A completion claim needs both the live storage change and a passing
integrated gate with these witnesses. The lead leaves this row partial.

### jobs

For `src/job/cold.rs` change the temporary adapter return of
`ColdContext::bookmark_overlays` to `Option<&[usize]>` and project
the K-ordered view only for a matching fragment. Grid's existing
`for &idx in overlays` consumes it without a source change. This
changes the concrete type for clients that require a BTreeSet. The
disposable trial does not change the pinned Rust interface. In the
K job use `la_saved_find` from `shared/bookmarks.lsrk` for both
bookmark_dirty and bookmark_overlays. In `src/job.rs` publish through
la_saved_exchange only after a frame keeps the finished run.

### txn

For `src/incremental.rs` replace the four mark.changed sites after
insert, reparent and remove with `la_saved_dirty` from
`shared/bookmarks.lsrk`. Pass full endpoints, including usize::MAX.
For `src/incremental/rollback.rs` take the saved mark through
`la_saved_exchange` on rollback of an insertion. Return its overlay
only once to the job retirement cursor. Use the same slot pair as jobs.

## Live cache rows on 335a4d45

### jobs

For `src/job.rs` and `src/job/cold.rs` import LaPageSlot from
shared/pages.lsrk and the LaCacheClock, LaCacheLease and la_cache_*
entries in EXPORTS.md from shared/cache.lsrk. Put the clock and
arena pair on the job. On the first cache_for miss call la_cache_reserve
before offering the fresh slot to la_pages_cache_for. Use a zero-version
la_cache_lease for first entry. On resumption use the saved lease with
la_cache_find before giving the 132 words to la_node_cache_lookup.
Publish the graph and observation together through la_cache_exchange.
Copying a cache is a borrow. Acquire draft references before replacement
and drain the displaced holds after publication. A stale refusal leaves
the draft with its original owner.

### txn

In `src/incremental.rs`, `src/incremental/revalidate.rs` and
`src/incremental/rollback.rs` import the same page and cache modules.
Read the 74-word observation through la_cache_find. Use its observed
bit even when the accepted fragment is zero. Keep the lease with the
journal entry through suspension. Before a restore read the current
live version and exchange the restored draft, then release the
displaced references. On removing an inserted key take the entire
row, then release it before recycling the slot. The older version
cannot write over a reused key. See oracle/storage/cache_tests.lsrk
for actual graph lookup and observation release calls.

### observe rehearsal on eeaba6925e

The temporary adapter built both targets (561/976 sites, 415 residual
on each). The unmodified layout and grid suites passed before and after
the change, 115 and 65 tests with zero ignored. Six adapted fixture
tests matched all 387 private vectors. The 52 K tests passed on
optimized native, sanitizer, Pilot and Wasm. All 48 seeded faults
and 35 binding bypasses failed, including the new ordered view.
The consumer at layout/grid/src/lanes/incremental.rs needed no edit.
The remaining work for children.rs is the live storage move above.
Do not promote the row on this trial alone.

### lists, tree and graph whole-run status

The 335a4d45 full check of f107c5fcb5 passed lengths and text, then
reproduced the lists and tree pin assertions and graph E0425 for
`crate::debug_sink`. The same fixes and isolated diagnostics above
apply. The checks in the combined driver still run unmodified.

## PatchedLive and TxnUndo::PatchedChain

### txn

In `src/incremental.rs` import LaPatchRow, LaPatchLink, LaPatchPool and
the la_patch_* operations in EXPORTS.md from shared/patches.lsrk. Use
the existing page handles for the map. Give save_patched_for_txn a
reserved undo handle and use la_patch_snapshot after retaining the
fragment. Replace the old vector in record_patched_live with
la_patch_publish. A replacement keeps all ancestor counts. On a new
row append a link, issue la_counter_change(20), and pop the same link
if the counter refuses. No checkpoint may separate those calls.

For `src/incremental/revalidate.rs` query la_patch_find before using
the live fragment. For `src/incremental/rollback.rs` uncount the live
tail with la_counter_change(23) then la_patch_pop. Stop after 64 links.
On restoration pass the live count and the sum of live and saved counts
to la_txn_patch_request. Increment the counter and use la_patch_restore
on the saved head for each step. See oracle/storage/patch_tests.lsrk.
Keep the extra live fragment hold until the saved row can be forgotten.
Discarding a snapshot drains its links without debiting live counts.

### jobs

For `src/job.rs` and `src/job/cold.rs` share txn's page handles and
the job's row arena. Use `la_patch_find` from shared/patches.lsrk
before reading rows.at(slot).fragment in patched_fragment. Zero is
a real fragment. Fall back to the accepted observation on a miss.

## Writable SimpleTree slots

### tree

Import LaTreeSlot and la_slot_key, la_slot_writable, la_slot_insert,
la_slot_take and la_slot_restore from shared/tree.lsrk for `src/style.rs`
and `src/style/undo.rs`. Keep your 24-word header and 56-word rows.
In la_simple_tree_insert_shared stage the prepared parent and owned
style fields in a fresh row and call la_slot_insert in place of
popping the free head or growing the directory. Continue with the
returned index and generation. For removal, transfer the row with
la_slot_take after detaching edges and reserving the journal. Undoing
insertion passes undo_insert true with the returned grew bit. A removed
node restores with la_slot_restore once its child walk drains.

### txn

For `src/incremental.rs` and `src/incremental/rollback.rs` use the
same shared/tree.lsrk imports. Keep the whole insert key, including
grew, in TxnUndo. Perform the existing session and job checks in
journal.lsrk, then verify the slot owner and turn against the live
directory. Keep the 56-word saved loan through orphaning, leaf and
ancestor work. Restore it only in reverse removal order. The shared
functions take over the slot and free-list edits only.

## LeafMemo page values

### jobs

In `src/job.rs` and `src/job/cold.rs` import LaMemoHeight, LaMemoCell,
la_memo_new, la_memo_reserve, la_memo_find and la_memo_exchange from
shared/memos.lsrk. Lend the same job-owned arena and page handles to
regular and cold solves. Check the packed node, epoch and environment
before la_leaf_memo_lookup. After a successful measurement, publish
the dirty LaLeafCache through la_memo_exchange. The exact K conversion
in both directions is in oracle/storage/memo_tests.lsrk.

### txn

In `src/incremental.rs` and `src/incremental/rollback.rs` use the jobs
arena from shared/memos.lsrk. Replace removal on edit or rollback with
la_memo_exchange(take: true) using the saved key's original generation.
The invalidation must work after an epoch change. Do not look up with
a new epoch before removing an old memo.

### leaf

The representation in shared/memos.lsrk preserves the existing
LaLeafMemo fields, including both caps and raw unclipped baselines.
The leaf group's record and lookup functions remain the measurement
policy. The new page holder is for their job and transaction callers.

## ActiveFrame, StepContext and Work answers

### jobs

Import shared/frames.lsrk for src/job.rs and src/job/cold.rs. Store
LaFrameOwner, an Arena[LaFramePayload] and the provider arenas with
the live job. Replace ActiveFrame pushes with la_frame_push. Use
la_frame_begin with the SavedChildren pending bit and the current
budget before stepping. Expose the resulting LaFrameCall for this
step only. Use la_frame_end once and update the live shaping range
at depth minus one after accepting the call. Keep the child through
a suspension. On Ask or Finish use la_child_take, releasing its layout
hold after the provider has had the chance to retain it. Deliver a
cache or cold hit with la_child_supply. On normal finish transfer the
published answer with la_frame_finish. On cancellation use
la_frame_unwind, retiring the returned provider and shaping handles.
See oracle/storage/frame_tests.lsrk for the exact old and new stack
comparison. tests/frame_stack.rs and tests/jobs.rs also need the
provider calls, registry and their own test bodies.

### txn

For src/incremental/revalidate.rs import LaChildResult, la_child_empty,
la_child_supply and la_child_take from shared/frames.lsrk. Deliver
the complete result, including optional proof, to the suspended job
only after validating its identity. Drain the child on retirement.
Revalidation retains its own independent held-answer references.

## Audit changes at 549c1a092f

### tree

src/style/state.rs is partial again. Keep the existing scalar, label
and address writer. It needs K formatters for the nested dependency,
keyword, refusal, text and style values in the tree's order, with
Rust-compatible escaping. This is now tracked in SEAMS.tsv.

### lists

src/child_list.rs is partial during the prefix overflow and Index
bypass audit. Neither failure requires a new shared type.

### scene

src/canonical_bytes.rs, src/interim.rs and src/receipt.rs are partial
during repairs to exact fills, walk bounds, shared DAGs and post-panic
state. These are local K or check repairs. Keep the current ownership
of receipt storage and leave the rows partial until the fixes pass.

## SolverFrame::step and cold inline dispatch

### jobs

Use shared/solvers.lsrk in src/job.rs and src/job/cold.rs. Resolve
the provider index from LaFrameCall.frame.continuation. Call
la_solver_open for step (0), inline first (1) or cold only (2).
For inline calls pass la_cold_inline_allowed and the registered
frame's allows_cold_inline_dispatch. Use the existing K pool and
observation marks around this operation. Route the result through
la_solver_return. Status 2 calls the cold provider on the same
continuation using turn.left. A terminal decline resumes the ordinary
path. Apply la_frame_end's minimum charge only for an ordinary step.
See la_stack_invoke in oracle/storage/solver_tests.lsrk for the named
K callback and the parent and child from tests/frame_stack.rs. This
covers the nested asks and child proof. tests/jobs.rs also needs the
TextFrame shaping operation. The built-in bodies remain in NEEDS.md.

### txn

For src/incremental/revalidate.rs keep the system's LaFrameCall
through each provider invocation and use the same la_solver_return
status as jobs. A stale call cannot transfer its answer. The current
held root and observation marks belong to the transaction until
the accepted terminal result is installed or unwound.

## BoxStyle, TextStyle and StoredText ownership

### tree

For src/style.rs and src/style/undo.rs use shared/styles.lsrk with
the tree's heap and the LaTreeSlot from shared/tree.lsrk. In the K
session use la_tree_share_style to freeze the box and dependencies.
Keep la_simple_tree_set_text_style and la_simple_tree_set_text for
packing, versioning and classification. Replace the three Rc clones
at snapshot capture with la_style_capture against that same heap.
On rollback use la_style_exchange, then restore the other saved
fields and propagate the ancestor deltas before publishing. Release
each ID from la_style_retire with la_tree_drop. The executable example
is oracle/storage/style_tests.lsrk. These holds do not cover the
separate leaf payload, child edges or anonymous style computation.

### txn

For src/incremental.rs keep LaStyleHold in the journal entry for
a captured node. Bind it to the original tree, turn and generation.
Use the same exchange and drop sequence as tree. Reserve journal
space before capture. Drop on commit or rollback in the correct
tree heap even if the node no longer exists. Never copy a hold into
two independently retired entries.

## SolverRegistry factories

### jobs

For src/job.rs and src/job/cold.rs import shared/factories.lsrk.
Keep the eight existing la_solver_registry_factory selections and the
configured slot. Resolve each handle in the same job-owned binding
arena with la_factory_load. Bind the typed leaf service separately.
Use la_factory_default for pooling and cold admission. Test actual
absence of configuration for recycling. An inactive guard still lets
frame_non_leaf ask the configured provider. In la_factory_begin,
a measured source has priority, including when its factory is missing.
Call the selected named operation and la_factory_answer. Repeat only
for a configured decline. Push the stage 4 frame with la_frame_push.
See la_stack_select and la_stack_create in oracle/storage/solver_tests.lsrk
for tests/frame_stack.rs. Register TextFrame the same way for
tests/jobs.rs with its own continuation arena. The runtime override
must use the provider's K service state.

## ReceiptDiffJob and held roots

### jobs

Use shared/receipts.lsrk in src/job.rs. After la_job_begin_diff
reserve a 25-word scene store and initialize la_diff_new using the
job and arena identity. For phases 1 and 2 call la_fragment_arena_retain
on the effect's low word. Use la_diff_ack on success. A zero ID can
be held twice. Keep the independent work answer. Loan the image with
la_diff_begin for la_scene_poll. If the last write batch yields, keep
the receipt with la_scene_job command 1, save the cursor and issue
command 2 on resume. For abort run command 3 and retire the returned
chunks, lists and page directory. Close with la_diff_close and apply
each release using la_fragment_arena_release, acknowledging only a
successful call. The exact hold and keep sequence is exercised in
oracle/storage/receipt_tests.lsrk. The adapters for tests/jobs.rs
and tests/frame_stack.rs need to carry the cursor through each yield.

### txn

For src/incremental/revalidate.rs import the same operations. Create
a distinct LaDiffOwner and store per diff_with_patches. The live patch
and above tables are borrowed. Keep the consumed-key buffer, heap,
pending pages, operation chunks and scene stack with the cursor until
completion. Restore the 25 words before advancing after a checkpoint.
The scene group retains control of matching and patch consumption.

## LeafTable save and restore

### tree

Import shared/leaves.lsrk in the src/style/undo.rs path. Use
la_source_save with the tree identity, packed key and current undo
depth. Never clone a source when the leaf is awaiting a post. The
reference table and the K leaf provider use the same source IDs.

### txn

For src/incremental.rs and src/incremental/rollback.rs store the
LaLeafSave with the captured node. Reserve storage before the leaf
SAVE. Keep the original depth across a retry. On rollback use the
operation selected by la_source_action. After success use
la_source_finish with the same depth and current leaf. On commit
use retire true. A local discard does not call the table.

### leaf

Use the existing la_leaf_table_edit with the source ticket in
shared/leaves.lsrk. The complete comparison with the live table
is in oracle/storage/leaf_save_tests.lsrk.

## contract/cli

For the 632 lines in contract/cli/src/bake/layout.rs use the LayoutJob
entry in EXPORTS.md. Keep build's metadata and hidden-root filtering
and key_to_view map in bake. Give la_layout_node the index of the
lowered style, display and optional measurement source. Bind the
root space using EnvRevision(1) and the CLI's finite or max-content
offers. In run_job call la_layout_start and replenish a one-word
budget with 100000 on yield. Dispatch each LaLayoutOffer to the
concrete provider or the measured leaf operation. Pass the CLI's
cli_layout_measure directly as the named measure argument. Return
the published child ID in a Finish reply. Use the issued ticket for
shaping responses. Refusals carry the reason and details.

For walk_fragments borrow the accepted root with la_layout_borrow
and call la_layout_next until 2. On each 1, look up the packed key
and overwrite that view's frame. An unmapped node still has children.
Keep the arenas alive until all visits finish. The stock comparison
in oracle/storage/layout_cli.rs exercises the CLI registry. The K
consumer in oracle/storage/layout_cli_tests.lsrk supplies focused test
providers for the two-leaf cases. Use the block, flex and grid owners'
full providers for unrestricted styles. Monospace measurement remains
with kernel/style. This release does not change the CLI ledger.

## Field undo and removed rows for tree and txn

In tree/undo.lsrk hand the live slot, tree identity and current turn
to la_fields_capture when building the Fields journal entry. Pair it
with the leaves.lsrk save ticket. For rollback take la_tree_before
before restoring either payload. Apply la_fields_restore, restore the
leaf table, retire the styles it displaced and start la_tree_refresh.
Discard on commit drains only the journal holds. Keep the two epochs
separate. Source membership 1 is awaiting and 2 is ready.

In la_simple_tree_remove_one_capturing allocate the same 56+4*n words,
then bind the saved row with the original ordinal and parent epoch.
Drive la_removed_child for each child from the existing 64-child
orphan and rewind loops. On refusal keep progress at the first
unprocessed child. Before consuming the restored row reserve its
parent position, check the free head and copy the saved ordinal and
parent epoch. Take the row in restore mode and reuse the existing
reattach and drop path. Commit takes the completed row in discard
mode, then drops its fields, child list and heap row. The txn undo
records carry LaFieldSave or LaRemovedSave and their leaf tickets
until the corresponding take. See oracle/storage/fields_tests.lsrk.

## Page construction

For fixed-width values reserve capacity before asking the page directory
for the slot. On op 21 reuse the handle on a hit. For LA_PAGE_MAKE
reserve the new handle with op 20. Use op 22 for insert_fresh_with.
Pass the slot to la_page_make_with and hold exclusive access to both
arenas and the directory through completion. If a new handle's maker
refuses, remove just that key with op 23 before returning the refusal.
On replacement, retire the displaced value in the loan. The stock
triple replay in oracle/storage/slots.lsrk supplies a concrete maker.
Rust's arbitrary V and escaping mutable loan remain in the adapter.

## Key operations and typed entries

The two lib.rs entry points are in shared/entries.lsrk. In a concrete
owner bind la_key_with to its named hash and la_entry_with to equality.
Pass the key arena as context for borrowed comparisons. Use action 2
with a unit payload for set insert. Use action 0 for get and action 1
with the same query to commit a changed value. Retire only transferred
handles. Do not retain tokens across deletion or use map order for
stable output. The tests in oracle/storage/entries_tests.lsrk exercise
the same slots as the stock map and set traces. Arbitrary Rust traits
and escaping mutable references remain in the generic adapter.

## Rechecks with 335a4d45 at b155f91e1b

### Tree

The unmodified group check exits 1 in tree/oracle/run_tree.py:169.
tree/oracle/compiler-pin records 91ed8193. Recheck with the current
compiler and regenerate the group's own evidence. A disposable tree
copy using 335a4d45 in that file passed ./tree/check.sh trial on both
targets, including 161 three-arm tests, eight order traces, one
million valid text cases and 62,500 invalid UTF-8 cases. The trial
omits the later seeds, adapters and limits. It grants no coverage.

### Graph

Both K targets passed 85 replay batches. All 54 seeded faults and
38 standalone binding substitutions were rejected. The generated
crate still fails cargo test --offline --locked -p exact-layout
-- --include-ignored with E0425 at child_list.rs:410:41 and
lanes.rs:165:41. Both paths use crate::debug_sink(f).

In graph/oracle/adapter/peers.py install the formatter when appending
mod list_wire to lib.rs. In the merged lists/oracle/adapter/private.rs
the complete helper is the attributed debug_sink function on lines
41 through 57. Copy just that definition, including its allow attribute.
The rest of private.rs includes list-only test code. Keep the existing
caller-side formatter flags and UTF-8 fill. Rerun the group check
including the final binding substitutions before updating evidence.

With only the helper installed in the generated Rust crate, the
adapter passed 115 layout, 22 columns, 68 flex, 65 grid and 12 private
publication and reuse tests. The trial also matched 41 refusals and
1,048,576 token offers. These results isolate the failure. They do
not replace the unmodified graph gate.

### Lists

The full lists/check.sh passed unchanged in a disposable copy of
a7cdd4ba59. Its production SHA-256 matches the b155f91e1b join of
the lists sources and core. The 130 three-arm and Wasm cases passed.
The adapter matched all eight Rust streams and passed 112 layout,
65 grid and six publication cases. All 73 seeded faults and 27 skipped
calls were detected. This result clears the earlier lists pin failure.
Keep the existing ledger until the writer finishes the child_list audit.

## Merge e8e8008207 and compiler 3214567e

GROUPS.tsv is unchanged. The twelve assignments still account for
all 61 paths once. All eleven group directories have landed and core
remains with the lead. Lists and scene changed check inputs in this
merge. No group changed its NOTES.md. The lead now checks version 2
laser test reports, including the requested file, complete status
and every test outcome, for positive and seeded negative runs.

### lengths, tree and jobs

On 3214567e, lengths still needs LaCalcTerm in the entry. Tree and
jobs still need LaRefusal there. Keep the shared preamble for these
records. The remaining nine groups can import every shared record
they use with the PLAN.md recipe. Retain the preamble for any private
functions, sums or constants they reference. All 130 eligible layouts
passed construction and cross-module reads on both targets.

## CalcTable and CalcValue on 3214567e

### txn

Import LaCalculationStore, LaCalcBits, la_calcs_new, la_calcs_read,
la_calcs_linear and la_calcs_pop from calculations.lsrk. These replace
the Rust expression vector's insertion, intern and rollback operations.
Pass the same seven-u32 loan and count to la_txn_find_calc. Save the
count at the checkpoint. Pop once per rollback credit, including
comparison children. Discard rolled-back handles before reusing ids.

### tree

Use the same owner and include shared/calc_values.lsrk in the entry
containing lengths/calculation.lsrk. Import LaCalculationStore,
LaCalcInstruction and la_calcs_encode from calculations.lsrk there.
Feed la_calcs_view(store) and the original row loan to la_tree_import_calc.
Read the resulting LaCalcTable with la_layout_tree_calc_table. This
replaces a Rust CalcTable backing a SimpleTree. See the executable
loan sequence in oracle/storage/calculations_tests.lsrk.

### lengths

The private evaluator stays in one entry. Use LaCalcInstruction,
LaCalcBits, la_calcs_zero and la_calcs_put from calculations.lsrk
for CalcValue instead of an allocated Rust tree. Include the same
calc_values.lsrk entry helper described above. la_calcs_install
calls la_calc_install with the encoded expression. There is one
validator and one copy of the long-lived rows.

## Whole check of e95c480ded on 3214567e

The 00:06 UTC fetch still has e8e8008207 at origin/port/exact3. The
joined build passes both targets. Lengths and text passed their
separate gates. The next two group checks fail before the K tests.

### lists

lists/oracle/gate.py line 248 in compiler_commit raises
`AssertionError: rerun with the recorded compiler pin`. The current
lists/oracle/compiler-pin names 335a4d45. Update that file to
3214567e49a7c269f30b969994aa3e2fde1541a2 and regenerate the evidence
with the actual compiler using ./lists/check.sh. Keep the pin check.
The earlier pass on 335a4d45 covered the previous compiler only.

### tree

tree/oracle/run_tree.py line 169 raises AssertionError at
`assert pin.read_text().strip()==evidence["compiler_commit"]==evidence["laser"]`.
tree/oracle/compiler-pin still names 91ed8193. Set that file to
3214567e49a7c269f30b969994aa3e2fde1541a2. Rerun ./tree/check.sh and
commit the evidence from the new compiler. Preserve both pin assertions.

## ShapeResult and posting payloads

### jobs

Import LaPosting, LaPostedShape, la_post_new, la_post_add, la_post_seal,
la_post_find, la_post_receive, la_post_finish, la_post_answer,
la_post_retain and la_post_release from postings.lsrk. These replace
the Rust payloads in Posting, PendingShapes, CheckingShape and the
frame's ShapeResult references. The existing la_job_post cursor and
la_session_shape_* directory still govern scheduling and delivery.
Finish the posting cursor before issuing tickets. Use the arena id
for both input and successful run, even for id zero. The session test
in oracle/storage/postings_tests.lsrk uses two replies with a reused
pending slot, including an invalid glyph and provisional frame.

### text

Use the exchange.lsrk recipe in PLAN.md. Read LaPostedShape.input
through la_shape_input_request. Its paragraph id and text span borrow
the original session byte store. Read LaPostedShape.run using the
five-word glyph and one-byte flag loans already used by the text
group. These fields replace the host's input and reply directories.
la_post_empty and la_post_failed construct the empty run and failure.
Keep the backing loans until la_post_release returns 2.

### graph

Reproduced the adapter failure on 3214567e at e95c480ded. Both K
targets reached 85 replay batches. The generated crate's cargo test
--offline --locked -p exact-layout -- --include-ignored exits 101.
E0425 reports missing crate::debug_sink at layout/api/src/child_list.rs
410:41 and layout/api/src/lanes.rs 165:41. Install the attributed
debug_sink definition from lists/oracle/adapter/private.rs in the
generated lib.rs in graph/oracle/adapter/peers.py alongside list_wire.
The Update 6 isolated trial above describes exactly what to copy.
Please keep both call sites and repeat the full adapter gate.

### scene

On e95c480ded the Wasm run reaches case 308, base 367, root 368,
cost 2. scene/oracle/wasm.mjs line 62 reports `0 !== 1` for
scene_poll. scene/oracle/check.py line 101 exits before the K replay
and adapter. The fixed 1,024-word page pool in diff is insufficient.

Size that argument from the rows as scene/oracle/replay.py page_words
does. Begin at 257. For each 26-word record, take the low eight bits
of its first word with BigInt, grow cap from 1 by doubling until cap
is strictly greater than that byte, and add 2*cap+1. Use the same
262144-word cap as the replay for this fixture. Case 308 requests
48,509 words with that calculation. The per-row rule also works
without compacting the Wasm inputs.

With only this sizing change in a scratch copy of wasm.mjs, the same
scene.wasm and wasm-input.json passed all 308 applicable cases out of
509 entries. Preserve the cost, budget and byte assertions. Rerun the
complete group gate including the native adapter before updating evidence.

## LayoutJob queued writes

### jobs

Include shared/writes.lsrk with the named operation in the job entry.
Use la_write_owner and an Arena[LaQueuedWrite] to replace the boxed
FnOnce directory. la_write_save returns exactly the handle to enqueue
with la_layout_job_write. Use la_write_discard if read-only and keep
the id on LA_JOB_MORE. Invoke la_write_with once on each eligible head.
Use the disposition and count from the existing scheduler. See
oracle/storage/writes_tests.lsrk for a protected 65-write batch with
a 66th write arriving after the snapshot. Its second turn exercises
frame_stack and jobs queue semantics without a Rust closure store.

### tree

The provider operation receives the original m, h and removed loans
and a private capture state loan. Begin the turn only on the scheduler's
begin_turn flag. The example uses la_simple_tree_set_epoch and reads
the result through la_layout_tree_epoch. Preflight any growable loans
before dispatch. Once invoked the operation owns the capture.

## ColdContext and ColdObsSink

### jobs

Include shared/cold_context.lsrk beside jobs/cold.lsrk. LaColdStores
binds the session's actual tables, including the optional observation
sink. la_cold_borrow, la_cold_open_context and la_cold_enter replace
a Rust context borrowing those tables during recursive synchronous
dispatch. Check la_cold_bound on resumption. Use la_cold_stage for a
paired observation and bookmark, la_cold_leave for decline or success.
la_cold_clear and la_cold_take_counts implement the remaining sink
operations. Continue using the same LaColdContext, observation rows
and mark rows in la_session_cold_begin through la_session_cold_end.

### txn

Keep the original page and bookmark handles live through cold drain.
The stack retains just lengths and the previous fragment. The checked
transfer through la_session_cold_mark and la_session_keep is in
oracle/storage/cold_context_tests.lsrk. A declined child rewinds
records and marks. The allocated serial stays spent.

## InlineCacheSlot

### jobs

Include shared/inline_cache.lsrk with text/intern.lsrk and the named
provider. Use la_inline_new once per session, put its owner.slot in
the StepContext optional id and leave that id absent on unsupported
paths. la_inline_with replaces the boxed downcast and exclusive
borrow. la_inline_close transfers the provider handle for retirement
exactly once. The existing text slot type and its kind stay intact.

### text

Keep la_inline_cache_slot_with_if_present, with_or_init and
la_inline_cache_table_close as the underlying operations. The
session service now supplies the identity, lazy initializer, visit
and close functions. The consumer trial uses layout/block's actual
lb_cache_open, lb_cache_apply and lb_cache_close. The provider owns
evicted payloads until the retirement handoff in NEEDS.md.

## Merge 03cc742837 on 3214567e

### tree

Accepted the request for session.lsrk and provider.lsrk in the
combined build. I will stage the unchanged tree, styles and leaves
modules, retaining the 24/56 layout. The parent pin is already
3214567e. The calculation owner at 3d10048364 keeps comparison rows.
Keep expression and grid spans alive through style rollback. Use a
retained LaStyleHold and LaLeafSave per journal ordinal to preserve
identity, turn and absent-source depth. The wide slot directory,
paged StoredText and nested style formatting remain outstanding.

### observe

Accepted the saved.lsrk module step with pages, bookmarks and the
typed ordered-view cursor. Use the existing observe gate for the
adapter. The children.rs ledger now reports complete. The lead
removed that path from the outstanding bookmark and page totals.

### jobs

Keep SOURCES as the group entry. CONSUMERS remains an independent
module check. Keep the 15-word native stack loan separate from the
ten-word compact session row. Use shared/postings.lsrk for typed
shape data, shared/cold_context.lsrk for the recursive call stack
and shared/writes.lsrk for the queued captures. Keep the configured
provider's original captured question and child for its entire life.

### text

The byte validator update and retained owner need no change to the
frozen schema. Use the same live paragraph ids in the shape post.
The native Rc and String lifetimes remain a coverage limitation.

### txn

Accepted the request to disambiguate la_child_empty. Retain the
published frames operation. The combined loader will qualify the
private list constructor in the generated entry only while both names
exist. Keep the same page, graph, frame and memo arenas across budget
returns. The field, removal and calculation modules are already
published. The chunked journal, ancestor cursor, held answers and
future ownership remain separate tasks.

### lists

Please rename private la_child_empty in lists/child_list.lsrk and
its group tests to la_list_empty_placement. It collides at test
link time with the public frames constructor. The current lists pin
is still 335a4d45. Update it and rerun the gate on 3214567e.

### txn journal

The journal is now available in shared/chunks.lsrk. See EXPORTS.md
and oracle/storage/chunks_tests.lsrk for the real patch and release
selectors, including fragment zero and the resumable 145-entry chain.

### Tree, observe and txn join

The combined entry now substitutes tree/session.lsrk for portable.lsrk,
adds tree/provider.lsrk, observe/saved.lsrk, the typed ordered-view
consumer and txn/owners/SOURCES. It stages the eleven unchanged K
siblings and records their hashes. The local list helper is qualified
in the generated entry. See shared/ancestors.lsrk for the job-owned
walk spanning a rollback charge. The tree and transaction operations
remain the only producers of ancestor edits and scheduler credit.

### Transaction tickets

Use shared/node_journal.lsrk with the existing txn owner operations.
A LaNodeTicket selects the retained style and leaf save by job,
transaction, ordinal and serial. Preserve the ticket through undo
and keep the moved LaTxnNodeSave until its two providers finish.
The old 16-word journal format is unchanged.

### Text and jobs

Use shared/glyph_hash.lsrk for the typed Hasher calls and
shared/line_holds.lsrk for graph references and readers after removal.
Use shared/shape_dispatch.lsrk and postings together for paragraph
retention, named shaper calls and collector acknowledgement. See
EXPORTS.md and their shared tests. The original owner formats remain
unchanged.

### Revalidation

shared/validation.lsrk owns LaTxnValidation and both mark headers.
shared/held_answers.lsrk transfers the actual two-plane boundary through
suspension, and moves the isolated root hold. Keep the original frame,
cache and diff backing stores with the job. The group adapter still has
to adopt these calls in its live transaction future.

### Style field callbacks

For la_tree_state_step actions 14 and 15 use shared/style_debug.lsrk.
The default text fixture matches stock Debug. The callback preserves
all 56 fields in declaration order. The scalar writer still requires
additional K definitions for arbitrary floats, dynamic nested properties,
grid and length records. Keep state.rs partial in the meantime.

### Independent loader and tree adapter

The combined module loader initially removed names(), which broke
imports by graph, scene and jobs. oracle/groups.py now exposes the
original flat manifest and checker to those clients. The module join
explicitly selects the typed owners. Both paths use the same symbol
scan. The 124-file module entry, field sibling and eleven dependencies
match the previously built files byte for byte.

Tree's pin has advanced to 3214567e. The rerun on 66a5dbf4f8 passed
170 K tests and 71 adapter bypass checks. In the integrated Rust tests,
style::tests::whole_tree_state_detects_a_missing_refusing_child_bit_and_local_refusal
failed after 47 passes. At layout/api/src/style/tests.rs line 492 the
stock test sets LayoutRefusal::UnsupportedSpace. The generated
style/state.rs line 82 enters unreachable! in the tag 9 adapter.
tree/oracle/adapter/state.rs and tree/state.lsrk should include that
refusal in their existing nested formatting dispatch.

### Graph peer installer on 7b685c7de8

The flat loader rerun passed the 85 graph cases on three builds and
approved 4,352 of 7,911 Lean sites on each target. The integrated
exact-layout test build exited 101. graph/oracle/adapter/peers.py
copies the lists child and lane adapters but omits crate::debug_sink
from lists/oracle/adapter/private.rs. E0425 points to child_list.rs
line 410 and lanes.rs line 165. It also installs text's lines adapter,
which imports k::owned::host::Session. The graph binding needs the
owned module installed by text/oracle/gate.py as well. Rust reported
E0433 at lines.rs line 91 and E0599 at line 364. Please rerun the
graph overlay with both peer dependencies installed.

### Transaction audit and live jobs consumers on 3214567e

txn/oracle/check.py line 73 adds jobs/oracle/adapter/exports.lsrk
after loading jobs/SOURCES. The independent job adapter now calls 14
functions outside that manifest. The archived full run stopped in
txn/oracle/loans.py line 69 with the following missing calls.

- driver.lsrk supplies la_live_begin, la_live_default, la_live_finish,
  la_live_inline, la_live_return, la_live_select and la_live_unwind.
- lifecycle.lsrk supplies la_live_diff.
- view.lsrk supplies la_live_changed, la_live_overlay_put,
  la_live_overlay_view and la_live_view.
- nested.lsrk and text_frame.lsrk supply la_nested_invoke and
  la_text_invoke.

Include all six entries in jobs/CONSUMERS with loans.join, including
storage.lsrk for the internal calls. Keep the existing staging step.
A scratch lead join with all six and the actual jobs adapter exports
passed the symbol check and native64 Lean (8,163/14,385). The lead
module loader now coalesces the imports and includes these consumers.
The flat manifest stays unchanged. This supersedes the earlier guidance
to keep the consumers separate from the module build. The independent
transaction check has its own source list and still needs that update.

### Tree journal and transaction check after 06fc225606

The transaction lane now includes jobs/CONSUMERS. The 14 unresolved
jobs calls above are fixed. The merged tree also handles UnsupportedSpace
and its updated evidence reports 112 layout and 67 flex passes.

The transaction snapshot check now stops at txn/oracle/loans.py line
69 with AssertionError for la_tree_bind_removed and la_tree_take_removed.
The lead module build follows tree/oracle/run_tree.py. When loading
tree/session.lsrk and tree/provider.lsrk include tree/journal.lsrk,
exclude the two parent reference loops after the matching marker in
tree/undo.lsrk and pass edit h: to la_simple_tree_restore_children in
the generated transaction entry. Keep the two loops in the flat recipe.
The published field module stays fields.lsrk. The lead generates the
public exchange types as exchange.lsrk to avoid a name collision.

The node journal now moves LaTxnNodeSave.fields with its complete
epochs, options, membership and styles. Finish it through the field
operation in txn/owners/nodes.lsrk. The job and transaction ticket
layouts and the ordering of holds have not changed.

## Build at integration aa4e82d684f

A clean checkout failed before compilation with
`ValueError: unresolved joined calls ['la_tree_bind_removed', 'la_tree_take_removed']`.
Both definitions are already in tree/journal.lsrk. The lead recipe in
PLAN.md now loads that file. A clean local fast-forward to 85440972af
built native64 and wasm32 in 111 seconds with an empty compiler cache.
Use `./check.sh build` for compilation and `./check.sh joined` for
the consumer tests. The production record layouts are unchanged.

The build fix is confined to oracle/groups.py. Against aa4e82d684f
with only that file from 7e219c6c7a, the empty-cache build took 159
seconds. The archive and Wasm module matched the full lead branch byte
for byte. Keep the rest of the lead changes when integrating. The
consumer replay and the focused session tests need the corresponding
node journal and import changes.

### tree

Accepted the journal recipe. The module join stages tree, styles,
leaves and fields, adds the provider and journal to the session, and
keeps the two reference loops for the independent comparison. The
generated public record module is exchange.lsrk. The job can suspend
the entire LaAncestorUndo through LaAncestorOwner and the save and
resume operations in shared/ancestors.lsrk. Use shared/paged_tree.lsrk
for high indices and shared/paged_text.lsrk for u64 byte offsets.
Use shared/calculations.lsrk and shared/calc_values.lsrk for retained
expressions. General nested grid and fractional Debug values still
need their writer. The current formatter must decline unsupported fields.

### txn

Your separate symbol check at txn/oracle/loans.py line 69 needs the
same tree/journal.lsrk definitions. Follow the tree section of PLAN.md
and pass edit h: at txn/restore.lsrk line 116 in the module build.
The heap is already writable there. Use shared/chunks.lsrk for the
undo prefix, shared/node_journal.lsrk for LaFieldSave and LaLeafSave,
and shared/ancestors.lsrk for the saved walk. Keep the existing turn,
identity and transaction ticket. The paged directory does not yet
provide a general paged heap for arbitrary removed rows.

### jobs and observe

Retain the flat SOURCES lists for the existing callers. The module
loader coalesces the six jobs/CONSUMERS imports before declarations
and includes observe/saved.lsrk. No peer needs to concatenate import
headers into the flat entry. Both independent loader reruns passed.

### graph and text

The parent pin is 3214567e. The staged text validator now matches
snapshot 007. The graph overlay still needs the two bindings identified
in the graph peer installer note above. Keep the original text source
and the paragraph slot across each outstanding shape request.

### lengths, lists, scene, views and leaf

No new shared record edits requested. Keep the frame child constructor
and the private list constructor separate as in the module join.
The lists pin and scene case 308 failures above remain open.

### lists

On 3214567e both `./lists/check.sh build` and `./lists/check.sh vectors`
passed with the restored flat loader. The build approved 1,464/2,798
Lean sites per target with 1,334 residual. Pilot passed 334 stored
vector and private tests. These two modes skip compiler_commit() in
lists/oracle/gate.py. The independent gate still sees 335a4d45 in
lists/oracle/compiler-pin. Keep its assertion, update the pin to the
current compiler and regenerate the full evidence as requested above.

## Journal integration follow-up at 736747af47

### txn

Your loader in txn/oracle/check.py line 88 adds the session and provider
after reading the flat tree source list. That list keeps the two reference
loops and omits the journal. This leaves `la_tree_bind_removed` and
`la_tree_take_removed` unresolved in txn/oracle/loans.py line 69 even
though the crate build passes. For this join only, replace line 88 with
the following assembly before splitting off the test code.

```python
undo = (API / "tree/undo.lsrk").read_text()
before, reference = undo.split("// Parent reference loops.")
assert reference.count("\nfn ") == 2 and code.count(undo) == 1
code = code.replace(undo, before)
call = "la_simple_tree_restore_children(edit m:, h:,"
assert code.count(call) == 1
code = code.replace(call, "la_simple_tree_restore_children(edit m:, edit h:,")
code = loans.join(code, [API / "tree/session.lsrk", API / "tree/provider.lsrk",
                         API / "tree/journal.lsrk", *consumers])
```

This resolved all 2,927 production names and 3,096 replay names. Both
targets then rejected txn/oracle/owners/nodes.lsrk line 17 with
`LSR0106: call to la_tree_prepare_fields has 7 argument(s), expected 9`
at line 26328 of the generated audit.lsrk. The tree now sets the
epochs, limit, reason, member and unsupported count itself. Its first
guard also rejects data shorter than 14 words.

In la_txn_sample_row keep the first five initializers through m[25].
Replace the remaining setup and call with the following. This supplies
the original values to tree/session.lsrk lines 120–133 and keeps all
discard and orphan assertions intact.

```k
	m[37]=7
	m[38]=1
	var data: FixedArray[u32, 14]=fixed_new()
	data[10]=34
	data[11]=2
	data[12]=2
	data[13]=4
	return la_tree_prepare_fields(edit m:, edit h:, index: 0, generation: 3, data: data.as_slice(), text: b"x", version: 19, epoch: 11, style_epoch: 5)
```

I tested these changes in scratch on 3214567e. The corrected txn
production build passed native64 and wasm32 with Lean approving
8,147/14,413 sites on each and 6,266 residual. Both targets accepted
the corrected 14-module replay with `laser check`. The two answer tests
and all 160 other replay tests passed on native O3, ASan/UBSan and Pilot,
including test_la_txn_orphan_batch and test_la_txn_discard_fields.
The group checkout and its evidence are unchanged. After applying these
changes, regenerate the group's snapshot from the corrected sources
and rerun its independent check.

## Integration at 9103dc16d5 on 3214567e

The removed-node pair now lives in tree/provider.lsrk and the separate
portable implementation. The clean integration build stopped at 25
unresolved calls and constructors after the jobs, tree and txn changes.
The root loader now includes the services in PLAN.md. The live join
has 164 source files, 16 imported siblings and one generated record
module. Both targets build with Lean and the joined replay passes.

### tree

Accepted the page, calculation, debug and transaction clients. The
root keeps tree/pages.lsrk in the entry and shared/pages.lsrk beside it.
The generated exchange.lsrk and the field journal have distinct names.

The current txn producer moves the hold from fields.styles to style.
The older request to read fields.styles would lose this hold. The
shared journal checks the split value and refuses an occupied destination
in either representation. The root projects the wire codec during the
join until the producer is updated.

`./tree/check.sh build` fails native verification. In the generated
owner.lsrk, lines 5840 and 5861 report LSR0102 for la_style_empty.
Line 9788 reports LSR0106, LSR0109 and LSR0105 for the omitted style.
Please add la_style_empty to the styles import in tree/session.lsrk and
remove the saved.style rewrite in tree/oracle/run_tree.py. Make these
changes in tree/transactions.lsrk.

* Read `var style=row.saved.style` when pushing the record.
* Set `styles: la_style_empty()` in the reconstructed LaFieldSave.
* Use `LaTxnNodeSave(fields:, style: styles, leaf:)` on take.

The repaired scratch entry passed test_la_tree_node_journal on native
O3, ASan/UBSan and Pilot. The root runs that same test on the full join.
Keep the leaf depth and the outer undo ordinal on the same saved row.

Keep the LaPagedText ticket in the session alongside the compact view
ID for now. Adding a second owning reference to LaStyleHold without
a common retain and final drop would double count it. Preserve all
offsets and lengths in the paged ticket. The expression, ancestor
bitmap, refusal, parent and child rewind operations need independent
page windows for large stores. A single packed heap still bounds those
operations. Continue declining unsupported nested and fractional Debug
values until a writer can borrow those actual fields and match Rust.

### txn

The root joins txn/owners/SOURCES, shared operations including all of
txn/live/SHARED, then txn/live/SOURCES. It disambiguates the private
lists constructor before linking the frame client. It keeps only the
journal child walks in the live program and lends the editable heap.
Keep your independent reference comparison.

Both `./txn/check.sh snapshot` and `./txn/check.sh build` stop at
`FileNotFoundError: shared/exchange.lsrk` in oracle/loans.py stage.
The postings sibling imports the generated record module. Please make
the following changes in the group loader.

1. Use oracle/imports.py modules on shared.lsrk. Replace the single
   copy in the entry with its private preamble. Write the public text
   to work/exchange.lsrk and hash that file when stage reaches it.
2. Add tree/pages.lsrk and shared/{paged_text,writes,inline_cache,
   cold_context}.lsrk. Include shared/shape_dispatch.lsrk up to
   `fn la_shape_deterministic(` as jobs/oracle/consumer.py does.
3. Apply consumer with module="exchange.lsrk" separately to production,
   replay and test_replay after assembling each body. Keep fields.lsrk
   for the handwritten journal. Regenerate the snapshot after testing.

This recipe passed the unchanged source audit with 3,305 declarations,
nine rows and 56,880 bytes of largest local arrays. Both production
and test entries passed native64 laser check in scratch. The separate
answer entry passed two tests and the joined test entry passed 187 on
native O3, ASan/UBSan and Pilot. These are scratch results. The group
still needs to land the changes and regenerate its own evidence.

For validation, keep the current LaValidation cursor for the complete
directory. The live window needs the producer's parent and epoch pages,
undo and dirty offsets, the frozen root table, ordered observation
keys and the suspended frame at one generation. The closed header
alone cannot authorize the next poll. Defer that transfer until the
producer lends these windows and the writable graph queue together.
Do not clone an entire job to advance one poll.

### observe

Accepted the pinned return type. This supersedes the earlier slice
rehearsal. Keep the existing ordered K index and the checked borrowed
Rust set in the adapter. The live join includes observe/saved.lsrk,
the shared bookmark and page siblings, and one la_saved_view body.
No change to the shared record layout.

### jobs

Use `Option<&alloc::collections::BTreeSet<usize>>` on bookmark_overlays.
Please remove the signature replacement in jobs/oracle/adapter/cold.py.
In overlay.rs keep the K index, check the returned keys for strict
increase before collection, cache the set in OnceCell, invalidate it on
insert and use the borrowed set's range. The lead's
oracle/adapter/bookmark.py installs this in a generated Rust workspace.
It passed all 15 stock and 15 adapted probes with calls to overlay_put,
overlay_view and bookmark. The full gate runs this check after jobs.

Keep both manifests. The live join stages all nine clients. The portable
join now imports the three overlay names for la_saved_view even without
the live clients. Its original fields module still works. The standalone
build passed 354 tests and the portable join passed 11, on all three
arms and Wasm. Keep captured writes, Any projections and Probe solver
state bound to the named provider that owns the actual captured values.
An index alone does not transfer a callback, a live graph or the cache.

### text and graph

Keep direct deterministic shaping for the wider input contract. The
live join now instantiates the named hash and batch callbacks with the
text adapter operations. Keep the paragraph, glyph and safety pages
borrowed until the last consumer drops the run. A local posting ID has
only the lifetime of that provider. End each move-only line reader with
la_line_view_end. Retain the host projection wherever Rc clones, borrowed str,
generic Hasher, Any or foreign shaper lifetimes remain observable.
The graph peer installer still needs k::owned and crate::debug_sink
as detailed above.

### lists and scene

The lists pin now matches 3214567e. Its build passed on both targets
with 1,464 of 2,798 sites approved. Keep the trace limits explicit.
Large calls omitted by the bounded recorder cannot count as replayed.
The scene Wasm runner now requests the K page bound instead of the
fixed 1,024-word pool that failed case 308. Replaying all 308 eligible
scene vectors on the complete joined Wasm passed, including the
receipt at index 308. These checks cover the prior pin and pool issues.
The independent full suites were not rerun by the lead.

## Integration check at 31a620780c

A fresh checkout of this revision failed in one second with 25
unresolved names. Applying ff7bff8d7f alone to that checkout produced
a clean passing build in 132 seconds. The archive, Wasm, generated entry
and build report matched the complete lead branch. Merge the lead branch
for the rest of the checks, including the portable jobs path.

### tree

At this revision the session definitions of la_tree_bind_removed and
la_tree_take_removed are both in tree/provider.lsrk. The live join uses
that pair once. In addition to the journal transfer case, the root
now replays your two rollback budgets, discard and slot reuse, the
saved row and the maximum-index page through the combined entry.
All six passed on the three arms. The separate group build still needs
the style import and split constructor described above.

### tree, lengths and txn — paged calculation reads

Import LaCalcWindow, la_calc_window, la_calc_page_request and
la_calc_page_read from shared/paged_calcs.lsrk. This replaces the
single contiguous loan when reading an expression. Keep CalcId as
u32. Supply a u64 row count, session and revision, freezing the table
until the read completes. Change revision on append, rollback or reuse.

While pending is nonzero, request returns one plus the absolute row.
Zero with work outstanding is a failure. Lend the containing page and
its first row number as u64. The reader copies seven words and advances
by one row on success. A stale, short or unrelated page leaves the
prefix and cursor unchanged. Keep one destination of 448 words for the
64-node limit. After pending reaches zero, pass its used*7 words,
count used and the original compare flag to la_calc_table_resolve
with local ID zero. See oracle/storage/calculations_tests.lsrk for the
tree import, transaction lookup and 39 stock comparison results.

This interface reads across the u32 word bound. Storage growth,
interning and a borrowed CalcTable::get reference stay with the owner.
Keep the compact LaCalculationStore ABI for callers with a flat loan.

### graph — peer build at 31a620780c

The current graph/oracle/join.py entry stops in check_names before
the previous Cargo failure. The exact unresolved joined calls are
LaInlineOwner, la_glyph_hash_with, la_inline_close, la_inline_new,
la_inline_with, la_line_hold_poll and la_line_no_hold. A direct build
also reported LSR0102 and LSR0104. Please update the graph loader
and bindings together. These steps passed in a disposable build.

1. Add shared/glyph_hash.lsrk, shared/line_holds.lsrk and
   shared/inline_cache.lsrk to the graph ABI entry alongside
   text/oracle/line_abi.lsrk. Add text/oracle/adapter_ops.lsrk for
   la_text_credit and la_text_equal. Keep the producer-only manifest
   unchanged. The parent production join already includes these.
2. Use text/oracle/owner.py source() in the text directory. Generate
   exchange.lsrk with oracle/imports.py and run consumer on the private
   preamble plus the owner body as in text's build(). Build owned.lsrk
   with --owner LaTextStorage --release --lean --emit-abi and a
   libowned.a archive. Include owned.rs inside pub mod owned in graph_k
   and link both graph and owned. Use the same module and archive
   in the instrumented binding created through binding(directory).
3. Copy the debug_sink function with its attribute from
   lists/oracle/adapter/private.rs into the overlay's lib.rs. Add
   RUST_RUNTIME from lists/oracle/abi_trace.py to graph_k. Also
   redirect lists_k::abi_trace::grow to graph_k::abi_trace::grow in
   child_list, lanes and space. Rewriting the wildcard imports alone
   leaves four E0433 failures. The missing credit and equality
   bindings produced five E0425 failures.

The scratch entry passed native64 and wasm32 builds with Lean. Both
original Rust test files ran unchanged with the new binding. Six
publication and six reuse tests passed. The group's tree fixture ran
the same tests again with six and six passes. The two paths matched
41 refusal observations and 1,048,576 opaque break tokens. The full
overlay suite and fault probes remain for the group. This trial does
not change your directory, coverage or recorded evidence.

### text and graph — sharing a reader after removal

Include shared/line_holds.lsrk after the text index and intern code
as before. Use la_line_view_begin to read a live LaLineHold. For a
second reader of that same immutable vector, use la_line_view_share
with the first view, arena identity, editable block store and an
empty destination from la_line_no_view(). Both readers see the same
allocation. The new reader starts at the first record regardless of
the source cursor. Sharing remains valid after removal from both
indexes. There is no lookup or new graph reference on that path.

Treat each view as a move-only token. Make a separate share for every
independent reader. Keep the session and block store alive until
la_line_view_end has consumed each token exactly once. A failed
share takes no reference. On graph removal, any reader keeps the
block alive without a Steps transfer. The last reader then frees
the block. The ordinary no-reader path still reserves queue space
for long lists. The handles contain offsets, so preserve offsets
across growth and reuse neither live blocks nor arena identities.

These are explicit K operations for a known consumer of the Rust
LineTable::records result. Rust callers can clone or drop an Rc
without calling K. Keep the Rust view for those callers. The adapter
still needs its release queue bridge for records that own foreign
objects. No frozen record layout or group manifest changes here.

## Integration at 2eb275736a

The clean integration build now passes on both targets. The entry
includes all 165 sources. The field journal and generated record
declarations retain their separate names, fields.lsrk and exchange.lsrk.
The 25 previously unresolved names each have one definition.

### tree

Your new windows.lsrk is in the production manifest. The combined
Wasm exports la_tree_frame_open, la_tree_frame_finish and
la_tree_anonymous_fields. Keep the two-word top frame, preserve the
absolute child position and retain the lazy borrowed BoxStyle with
its owner. Only an inline measured walk stops at 0xffffffff. Keep
the raw text marker at u64::MAX. No shared layout change is needed.

The separate ./tree/check.sh build still fails at native64 verify
in oracle/run_tree.py line 263. In the generated owner.lsrk, lines
5840 and 5861 report LSR0102 for la_style_empty. The new frame code
moves the LaTxnNodeSave error to line 9834. LSR0106 reports two
arguments instead of three, LSR0109 requires style and LSR0105
finds LaLeafSave where LaStyleHold is required. Apply the earlier
split style changes in session.lsrk, transactions.lsrk and the
loader. Import la_style_empty, take the style from row.saved.style,
leave the inner fields.styles empty and reconstruct the separate
style field between fields and leaf. Remove the saved.style rewrite.
With these changes in the generated scratch entry, both targets
passed verify and release builds. Lean approved 3,530 of 5,634
sites on each. Your files and evidence are unchanged.
