# Layout transactions

This group owns the journal and incremental policy in Exact3 LLP 1190 and 1186.
The table is the target interface. See coverage.csv for implemented portions.
Names in the job rows use the prefix `la_layout_job_`. The shared join order is in
../PLAN.md. The lead's flat build consumes SOURCES.
Our native and Wasm builds also join owners/SOURCES and live/SOURCES.
The private functions in live/SHARED join the caller unchanged.
The published module imports come from ../shared. The sibling modules are staged without changes
and their hashes are checked in the evidence snapshot.

| Rust public surface | K counterpart | Owner and transfer |
|---|---|---|
| RevalidationResult, Default, Debug | LaRevalidationResult, la_txn_result | Validation produces ordered receipt and retired spans, full_roots, short_circuits, nodes_revalidated, spent, child_questions and measured_leaf_questions. Caller owns completed spans and formatting. |
| ChildAnswers, ChildResume, CompletedChildren, SavedChildren | observe group exports | Reexports only. Observe owns holds and cursors. |
| LayoutJob::intern_calc, intern_calc_value | intern_calc, intern_calc_value | Lengths owns the table. Transaction chooses bitwise reuse and restores the initial length. |
| begin_txn | begin_txn | Jobs cancels work. Journal saves initial slot and calculation counts. Tree alone advances turns. |
| txn_insert, txn_insert_shared | txn_insert, txn_insert_shared | Tree owns slots and style handles. Journal records growth, recycled generations, parent epoch and dirty keys. |
| txn_set_style, txn_set_shared_style | txn_set_style, txn_set_shared_style | Tree classifies the change. Journal holds old fields and schedules node, parent and placement owner. |
| txn_set_leaf | txn_set_leaf | Tree owns measured source. Job drops memos. Transaction handles membership and contract invalidation. |
| txn_set_text_style, txn_set_paragraph_limit, txn_set_text | txn_set_text_style, txn_set_paragraph_limit, txn_set_text | Tree owns interned fields and local epoch. Journal restores snapshots in reverse order. |
| txn_reparent | txn_reparent | Journal owns both parent epochs and old position. Tree detaches and attaches. |
| txn_remove_begin, txn_remove_step | txn_remove_begin, txn_remove_step | Transaction owns pending removal and its observation and root holds until journal transfer. Tree orphans children in batches. |
| mark_dirty, accepted_fragment | mark_dirty, accepted_fragment | Transaction deduplicates dirties. Observation lends the accepted fragment. |
| txn_revalidate_roots | txn_revalidate_roots | Transaction orders the depth heap, issues isolated questions to jobs and requests scene diffs. It stages answered holds until installation or release. |
| commit_txn, rollback_txn | commit_txn, rollback_txn | One end cursor charges the supplied LaBudget. Commit retires saved state. Rollback returns saved state, releases displaced holds and reports the original journal length. |
| common::registry, Fixed::step, common::run | la_txn_registry, la_txn_fixed, la_txn_run_request | Product owns registry and start/step/release driver. Host prints output. |
| no_leaf, seeded_leaf_storage, with_leaf main | la_txn_no_leaf, la_txn_seeded_leaf_storage, la_txn_with_leaf | Each product owns its tree. The seed keeps a separate measured source. |
| paid_by_use, style_forms | oracle product and style cases | Original tests own assertions. Harness owns compilation and symbol inspection. |

Run `./check.sh` with the environment from ../../../PORTING.md and RUST_TREE
pointing at the reference. Build outputs go under CARGO_TARGET_DIR. The oracle
and adapter are scaffolding and do not count as ported code.

## Implemented handoffs

The example driver, end cursor and revalidation future use K requests with
explicit completions. The adapter hands out typed values by slot, executes
each requested operation and returns its result. The source files of the
Rust tests are compared byte for byte in the scratch workspace. The
adapter also retains the five embedded rollback tests. The original
paid-by-use test builds all three adapted examples through Cargo.

Three files remain partial. For incremental.rs, K owns the tree journal,
calculation lookup and ordinary insertion, chunk growth and retention, capture and dirty policies,
removal, patch and retirement walks, frame priority and handoff. The
integrated job stack uses the jobs group's frame records. The live
job now uses the lead's K accepted-root and ancestor-count tables.
K marks the dirty range at all four edit sites and snapshots and
publishes patch chains. The tree session supplies live slot and heap
loans and the measured leaf undo table. K holds LaFieldSave and
LaRemovedSave, checks the tree and generation, journals child epochs
and ordinals in bounded batches and retires completed entries. Rust
still lends the typed node, style and source views, bookmark,
cache, memo and chain payloads and invokes the solver. The direct K fixture uses the fixed and measured
factories. The standalone check in repro/live_session.lsrk demonstrates
why a slot cannot identify the solver outside its session. K installs
general CalcValue programs in the numeric table. Rust retains typed
mutation payloads and the public borrowed projection.

For incremental/revalidate.rs the file claim is rung 2. The adapter
calls K for first-match root lookup, counters, escalation, checkpoint
and retirement policy, refusals and ordered publication. K reads the
borrowed root, observation and patch, validates the suspended job and
transfers the isolated result with its proof or intrinsic limits. K parks
the answer IDs and epochs and transfers the root hold. It also controls both mark sets and the one-unit or exhaustive checkpoint window.
Rust drives the async loop, projects root keys, lends provider values
and performs tree, solver and scene effects. The separate standalone
validation cursor runs in K replay. See AUDIT-RESPONSE.md for the tests
that distinguish these paths.

For incremental/rollback.rs the claim is partial at rung 3. K issues
the credit, suspension, replacement, eviction and undo commands. K
moves up to 64 links per call, updates the count table and returns
the number moved. Rust converts the typed chain slice and updates the
backing vector. K takes the inserted bookmark and chooses whether to
retire its overlay. K restores the field ticket and the measured leaf
journal, rewinds at most 64 orphaned children, checks the slot generation
and free head, and returns the sibling ordinal and parent epoch. Rust
reattaches the typed node and advances bitmap and refusal work. The
shared K ancestor cursor advances dependency and keyword repairs.
Only la_txn_wide in restore.lsrk
runs through the adapter. The other five functions there are exercised
at rung 2 against the standalone tree representation.

| Entry | Protocol |
|---|---|
| la_txn_install_calc, la_txn_pop_calc | Lend typed prefix instructions and seven u32 words per writable row. The high half returns the absolute count. Bit eight keeps comparison dispatch enabled across undo. |
| la_txn_stack | Supply a block of 64 LaTxnUndo records and its live prefix length. One call appends or withdraws one row. Dirty keys use tag zero. |
| la_txn_journal_push, la_txn_journal_take | Keep the generated node, field and leaf tickets together until transfer. A saved nonmember consumes no measured-provider depth. |
| la_txn_ancestors | Project the charged prefix of parent, dependency and keyword columns. Preserve the 32-word image until the walk finishes. |
| la_txn_window, la_txn_mark, la_txn_close_marks | Restore withheld credit on return. Keep the two Patricia buffers until the validation closes, then retire the reported chunk counts. |
| la_txn_held, la_txn_hold_root | Keep generated answer rows between requests. Use the resumed IDs for publication and cancellation. Bit 32 distinguishes a valid root transfer from refusal even for fragment zero. |
| la_layout_job_begin_txn | Start after cancelling the prior work. Supply 16 u64 words per journal row, plus two words per dirty key in insertion order. Preserve the prefix and links on growth. A pending removal holds its row through the last child batch. |
| la_txn_validate_step, la_txn_validate_resume | Supply interned root projections, two index words per root, sorted packed observation keys, mark and heap loans. The cursor returns yield, root, boundary, closed, grow or refusal. Return the parent on escalation. Close and reclaim marks even after cancellation. |
| la_txn_run_isolated, la_txn_step_until_answer | Hand back the requested ask or frame result with its charges. Jobs still owns cache, shape and frame objects. The cursor tracks pending asks, saved-frame priority, depth, serial and refusal. |
| la_txn_answer, la_txn_diff_done | Supply a comparison or refusal per answer. Stage the resulting receipt token. The owner must publish the staged holds or acknowledge each release. |
| la_txn_save_hold, la_txn_restore_patched | Save once. Each observation ID identifies a retained 74-word row. Root and patch values retain graph IDs. Restore live counts in groups of 64. Reserve four hash words per distinct live or displaced ancestor. Rebuild the map after drain or on growth and retry with the same prefix. |
| la_txn_retire_layout, la_txn_retire_one | Retain a graph root through a LIFO walk. Supply immutable list loans, a patch projection sorted by packed key and space for retired key and index pairs. Report false abandons the walk and drops its hold. |
| la_txn_save_observation, la_txn_finish_observation | Save the old row once and stage graph holds. Commit drops the saved row. Rollback drops its replacement and transfers the saved row back, including an absent entry. |
| la_txn_poll_tree | Drive a tree-only journal to yield or completion. Non-tree holds require separate job effects. The adapter drives those via la_txn_end_poll and la_txn_wide_credit. |
| la_txn_find_root | Project one word per named root with the index high and generation low. The first match wins. The end offset means absent. |
| la_txn_chain_batch, la_txn_chain_debit | Lend the remaining chain length as u64. Pop the low word's count from the tail. Bit 32 means this is the final batch. Only present positive counts are debited. Remove an entry when its result is zero. |
| la_txn_review_poll, la_txn_review_answer, la_txn_publication | Preserve phase and root offset in two u64 words. Pass the full root, dirty and heap counts. The adapter searches blocks of 256 packed keys and adds the native block offset to the first K hit. A 14-word row holds the u64 question count and offset, current answer, serial, three running counts and refusal token. K parks six or fewer answers across suspension. The producer retains each solver and any typed intrinsic payload. K selects the ordered publication requests. The drop bridge releases a mismatched box first and drains the accepted prefix in insertion order. |
| la_txn_undo_program, la_txn_patch_request, la_txn_close_request | Decode all eleven undo variants. Keep a detached move for its second step. Restore the current patch count before publication. Reclaim marks before asking for one bounded release batch. |
| la_txn_changed_range | Pass the same overflow mode used to compile the Rust caller. The checked case refuses a same-parent end past usize::MAX before any bookmark or undo write. The wrapping case yields end zero, then the tree guard rejects the invalid index. |
| la_txn_product_program, la_txn_run_request | The typed adapter calls the K program for each main and requests the next action after every job completion. A fresh 64-unit budget accompanies each poll and each release pass. The K-only binaries use la_txn_run for the corresponding private one-root session. |

## Running the experiment

Use the pinned compiler, checker and Cargo environment from PORTING.md.
Set RUST_TREE to the disposable pin. If it is unset, the full check
and bench use EXACT3_BASE. Use EXACT3_PIN for a tree without git metadata. The compiler
identity comes from K_PIN or LASER_PIN and the Rust identity from rustc
at run time. All dependency locations come from Cargo JSON. Run here.

* `./check.sh snapshot` checks the committed report against the compiler
  pin, joined production and transaction replay hashes, declaration
  count and base provenance. Rerun the full check after a peer change.
* `./check.sh build` verifies and builds both K targets without Rust.
* `./check.sh` also compares Rust vectors, runs the three-arm and Wasm
  replays, inspects release products, runs the mutation sample and
  executes the adapted Rust suites. It also checks the live adapter against
  the original turn and root vectors. A second complete suite run includes
  K lengths and style admission in the same transaction workspace. The
  Rust compiler checks the original Send and Sync constraints.
  oracle/adapter/mixed.rs repeats the same seeded edits in the reference
  and the adapted job. Each round reuses a removed slot, compares every
  rollback poll and requires the complete tree dump to match its initial
  value, including epochs and child order.
* `./check.sh audit` runs the deterministic kmutate sample separately.
  Optionally append a production filename to inspect that file only.
  oracle/sweep.py drives `kmutate --fast` (40 faults for the six
  driver files, 6 for the rest, two jobs) and oracle/mutant.py is the
  per-fault command: it replays the tests that can reach the changed
  declaration, small direct fixtures first. A result is reused only
  when its key matches: the compiler pin, kmutate itself, the
  generated exchange, every layout/api/shared and core K file, the
  lead's projection, boundary and journal, the ten peer groups'
  SOURCES and files, jobs/CONSUMERS, every vendored base file, the
  txn fixtures and scripts and the focused replay of the file. Each
  record names the compiler it was computed on. The committed
  oracle/mutation-history.json is the fresh 26-file sweep on 3214567e.
* The wasm32 replay runs every case in one module. A test whose
  fixture is large (turns, roots, the orphan batch and the saved
  directory) has a body la_txn_X_lent(edit a, edit b): `laser test`
  runs test_la_txn_X, which lends local arrays, and oracle/wasm.mjs
  lends two 4096-word buffers of linear memory, so no case depends on
  the fixed 64 KiB wasm32 stack or on how a C compiler lays out
  frames. The body zeroes what it uses, as fixed_new() does.
* `./check.sh replay` exercises the committed tree, root and product
  vectors without recapturing Rust output. The frame tests use their
  own entry. The combined build qualifies the private lists constructor
  in scratch because the jobs driver imports frames.la_child_empty.
  Both test entries run on all three arms. The production targets and
  Wasm replay use the full graph. See NOTES.md for the remaining loans.
* After the full check, `python3 -B oracle/reach.py` builds the same
  replay for native execution and adds entry counters to a separate
  diagnostic C copy. Compare `$CARGO_TARGET_DIR/txn/reach.tsv` with
  oracle/reach.tsv. These counters measure function entry. The two
  Rust overlays and bypass tests provide the integration evidence.
* `./check.sh bench` prints the paired heap benchmark. The initial
  baseline is in oracle/bench.csv. The earlier pinned rerun is in
  oracle/bench-steer.csv. See oracle/bench-update3.csv for the
  previous compiler, oracle/bench-audit.csv for the first audit response
  oracle/bench-update4.csv for the rollback audit and oracle/bench-update5.csv
  for the third audit. The shared-module run is in oracle/bench-update7.csv.

The optional release benchmark in oracle/journal_bench.rs measures
field snapshots, child batches, slot reuse and rollback. After the gate,
copy it as examples/txn_journal_bench.rs into each disposable
layout/api under $CARGO_TARGET_DIR/layout-api/{txn_original,txn_styles}.
Build each with cargo build --offline --locked --release -p exact-layout
--example txn_journal_bench and separate Cargo targets. Use the same
untraced txn_k library and RUSTFLAGS as the first overlay for txn_styles.
On macOS, run each executable with /usr/bin/time -l, alternating order
for nine pairs. The three output columns are elapsed nanoseconds, polls
and budget spent. oracle/journal_bench.csv is the earlier measurement. The current
pairs in oracle/journal-shared.csv include peak RSS in bytes.

The optional root and patch differential uses the generated library
from the full check. Run it in the group directory.

```sh
out="$CARGO_TARGET_DIR/txn"
rustc --edition=2024 -Copt-level=3 --extern "txn_k=$out/libtxn_k.rlib" oracle/lookup.rs -o "$out/lookup"
"$out/lookup"
```

A successful run of the full check writes `$CARGO_TARGET_DIR/txn/evidence.json`. The
checked-in file is a snapshot. The lead also collects the new file
from its disposable group copy. Build and replay need no Rust tree.
All generated sources, Cargo mirrors and mutation copies live under
the supplied target directory.

The join uses the lead's source reader, including its LLVM 22 product
implementation. The lead's vendor checker reports the matching base
snapshots for the entire API. When the API is copied without the rest
of the checkout, the same inputs are verified against published hashes
in oracle/base.json. Regenerate that catalog with
`python3 -B oracle/snapshots.py > oracle/base.json` in a full checkout.

The first integration uses ordinary compiler-generated bindings. The
second checks the calls listed in oracle/adapter/entries.txt after K
returns successfully. Each observed executable runs again with the
same arguments, first normally and then with one binding returning a
contract error before it can enter K. Missing calls and accepted skips
fail the check. Each binding also has a substitution after a successful
K call. A marker must show that the altered return reached the process.
Output differences require a normal exit. For failures the probe
checks the panic location against the operation named for that fault
in oracle/adapter/consumers.tsv. It excludes panics already present on
the normal path, such as the intentionally caught overflow. A new
comparison with a Rust copy cannot stand in for the listed operation.
The trace also replays each scalar fault while returning the original
answer and while asserting equality first. Both controls must lose the
witness. The root controls independently search the keys in Rust.
The other controls save the successful result before substitution. Both root and observation replacement calls
are tested independently at selection and release. Commit entry and
rollback entry have separate substitutions.

Two callers use the first matching root. A fresh child of a dirty
parent must be queued if it is named as a root. The solve must use
the first solver for a repeated key. With either membership or solve
changed to a miss the job must finish without that receipt. Selecting
the next match must finish with Flex instead of Block. The stock
cases include stale prefixes of 0, 1, 255, 256 and 257 keys.

oracle/adapter/profiles.py sets the compiler overflow flag and the K
mode together. The range fixture compares the panic message, bookmark
bounds, journal length, parent and turn after an invalid same-parent
move. Both crossed configurations run with overflow checking and
debug assertions set independently.

The additional in-range trials change a command, a count or a written
field. For the driver, substituting DROP for PRINT must produce a
successful exit with different stdout. The example program, fixed
frame and seeded lookup have the same strict output requirement.
This catches a caller that checks a command's range and then makes
the decision again in Rust. The private job tests warm a cache and
repeat the same layout ID with and without a patched descendant.
They also observe a 65-entry cleanup, its final map removal, eviction,
parent escalation, release completion, work counts and run serial.

Private cases run against the original bodies after
the stock tests and compare signed-zero keys, infinite fractions, chunk boundaries, an
idle future, bookmark edits and bounded patch restoration. They also
compare three example panic messages. Separate K tree fixtures exercise
the edit helpers without claiming live solver or cache replacement.
The calculation comparison checks a generated NaN by class. All other
floating results compare by bits, including the sign of zero. Lookup
uses exact authored bits before applying the insertion rule.

The style overlay calls the lengths group's percentage parser. A seeded
generator compares each Rust FromStr answer or public error with K,
including malformed exponent and precision boundaries. Lone non-UTF-8
bytes exercise only the K byte boundary because Rust FromStr takes str.
This group has no serde implementation, Unicode tables or platform math.

Native product objects on Linux use function and data sections so
the linker can remove unrelated functions. The Rust tests and adapter
still link the ordinary K archive. The release probes inspect the
symbols of each executable separately. Wasm uses the lead's bulk-memory
wrapper and default stack for replay. The runner reserves a result
byte in a fresh page and reads it through a new view after each call
because an arena may grow linear memory. The group introduces no arithmetic
on f32 literals. Calculation keys are input bits, including signed zeros.
The calculation harness compares 1,048,576 insertions against the
pinned CalcTable, retaining the input bits of authored NaNs. The
infinite-fraction case is the only one that generates a NaN.

The fifteen entries in SOURCES contain 2,042 K lines. The five files in
owners/SOURCES add 542 K lines and live/SOURCES adds another 246.
Local scaffolding has 2,087 K test
lines, 14 K reproducer lines, 304 Rust harness and benchmark lines,
1,716 Rust adapter lines, 1,332 Python adapter lines, 818 other Python
lines, 17 C lines, 14 JavaScript lines and 24 shell lines. Counts
include blanks and comments. Generated bindings, committed data and
the other groups' producer bridges are excluded.
