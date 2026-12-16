# Transaction group response to the fourth independent audit (round 4, C1 to C4)

The reviewer audited integration 31a620780c (txn at 44e65c2e2c) on
Linux x86-64 and found no wrong answer and no Rust body doing K's
work. The findings were about the check and its evidence. Fixes are
in 21c392b673, 3db0e5e376, db3c2864b9, 84be93dc20 and c7e23eef74 on
top of 31a620780c. That is still the head of origin/port/exact3
(`git fetch` brought nothing newer). Compiler 3214567e (update 7),
rustc 1.100.1.

## C1. The check could not start at the integration revision

[observed] `shared/postings.lsrk` imports from `exchange.lsrk`. That
file is generated, never committed: the lead's `oracle/seams.py`
writes it as the Copy closure of `shared.lsrk`. `oracle/check.py` now
does the same with the lead's `oracle/imports.py`, stages it beside
the other shared modules, and rewrites the entry as a consumer of it.
`oracle/loans.py` stages the generated file when no committed copy
exists. Check: the full `./check.sh` from a fresh clone of c7e23eef74
(which contains 31a620780c) ran every stage to exit 0 in 741.5 s.

## C2. The Linux product link

[observed] `oracle/products.py` now puts the sectioned `txn_sections.o`
first and then links `libtxn.a`, so `laser_la_slot_key`,
`laser_la_slot_insert` and the other staged-module symbols resolve
from the same build. macOS gives 0, 2 and 11 leaf symbols as before.
[not run] I have no Linux host. The Linux branch is the reviewer's
fix in substance, but nobody has run it since this change.

## C3. Recorded mutation verdicts

[observed] The sweep is now `oracle/sweep.py` (driver) and
`oracle/mutant.py` (per-fault command, `kmutate --fast` first, two
jobs, at most 40 faults). Each record names the compiler it was
computed on. The reuse key holds the compiler pin, the kmutate
script, the generated exchange, every `layout/api/shared/*.lsrk` and
`core/*.lsrk`, the lead's projection, boundary and journal, the ten
peer groups' `SOURCES` and their files, `jobs/CONSUMERS`, every
vendored base file, the txn fixtures and scripts, and each file's
focused replay. A change to any of these re-sweeps.

- The focused join now imports the records that imported signatures
  need (`loans.focused`), so `revalidate.lsrk` compiles alone. It
  refused 6 of 6.
- All 26 files were swept fresh on 3214567e (0 reused): 360 faults,
  346 refused, 14 survivors. Each survivor has a line in
  `mutation-survivors.tsv`. One survivor is new: `owners/unwind.lsrk:133`
  `row>h.len` to `>=`. At `row==h.len` the next disjunct `h.len-row<56`
  refuses anyway.
- The record is committed in `oracle/mutation-history.json` and
  `oracle/mutation-inputs.json`. A later `./check.sh audit` reported
  `retained 26 of 26`, so it reuses the record only while every keyed
  input still matches.
- The obsolete `oracle/owner-history.json` is removed.

## C4. Wasm32 traps on Linux

[observed] I measured stack depth by lowering the module's initial
`__stack_pointer` until each case traps (clang 22): the root cases
needed 54,720 bytes and the turn cases about 52,000 of the 64 KiB.
`-fstack-usage` showed that clang had inlined the helper the last
session split out, so `la_txn_fixed_roots` was still a 47,984-byte
frame. Splitting functions cannot fix this. So every large fixture
(44 turns, 20 roots, the orphan batch and the saved directory: 66
cases) now has a body `la_txn_X_lent(edit a, edit b)`. `laser test`
runs `test_la_txn_X`, which lends local arrays. The wasm32 driver
`la_txn_replay(which, edit a, edit b)` runs the same body on two
4,096-word buffers of linear memory that `oracle/wasm.mjs` allocates.
Each body zeroes what it uses, as `fixed_new()` does, and checks its
exact lengths. `evidence.json` lists these cases under
`rung2.wasm_lent_buffers`.

- After the change, all 320 cases pass on wasm32.
- Peak stack over all 320 cases is 35,872 bytes with clang 22,
  35,872 with Homebrew clang 21 and 35,856 with Apple clang 21. The
  peak is the shared owners' `test_la_ancestors_resume`. The worst
  txn case is 31,520 and the turn and root cases are 17,120.
- [inferred] That leaves about 28 KiB of headroom for Ubuntu
  clang 18, whose chain exceeded 64 KiB at 61 KB of arrays before.
- [not run] wasm32 on Linux.

## M8

[observed] `test_la_txn_guards` (oracle/policy.lsrk) asks
`la_txn_new_node` for index 1, 2 and 3 with `initial_slots` 2 and an
empty journal. That matches Rust's `key.index >= initial_slots`
(incremental.rs:289). The full check seeds the mutation as `seed_slot`
and requires a failure. M8 is refused, not equivalent.

## Also in this pass

- `check.sh` now calls txn's own `oracle/wasm-cc.sh`, so no script
  the check calls names a lane variable or path.
- `grep` finds no absolute or lane path in any txn script.
- The txn group vendors no base file. The check printed every
  vendored base file under layout/api as equal to snapshot 007.
  `STALE-BASE.tsv` names no txn file.
- The adapter's free-list case (two removed slots, then reuse) and
  `repro/questions.lsrk` (one question for a named root) were left
  uncommitted by the earlier session. Both are now committed and run.

## Clean run of c7e23eef74 (macOS arm64)

| Stage | Result |
| --- | --- |
| Lean, native64 and wasm32 | 8,753 of 15,231 approved, 6,478 residual |
| Products, leaf symbols | no_leaf 0, seeded 2, with_leaf 11; no unrelated symbols |
| K replay | 188 passed on three arms; answers 2 passed |
| wasm32 replay | 320 passed |
| Style cases | 130 passed on three arms |
| Calculation and root differentials | 65,536 lookups, batches and debits |
| Percentage | 1,000,144 comparisons and 128 K byte refusals |
| Targeted seeds | seven seeds, all refused |
| kmutate | 360 faults: 346 refused, 14 recorded equivalent |
| Rung 3 | exact-layout 115 and exact-layout-grid 65, twice |
| Adapter vectors | 138 turn rows and 20 root rows match; 100 mixed rounds and 219 polls match |
| Adapter probes | 0 unreached entries, 99 skips refused, 149 substitutions and 101 bypass pairs refused |

The table still holds three partial source rows, with the remainders
named in `coverage.csv`. No row changed status.

# Transaction group response to the fourth independent audit

The reviewer checked integration 03cc742837, with txn at 43c9f6368b.
The four complete examples and two replayed tests hold. All three
source rows stay partial. The reviewer found no incorrect answer in
28 additional cases. N2 and M1 through M7 were refused. The new
overflow comparison below exposed a separate state difference.

## C. The jobs export join failed at integration

I reproduced the 14 undefined names in a clean archive of 03cc742837.
The jobs exports now need driver, lifecycle, storage, view, text frame
and nested frame consumers. Commit d265b5a443 already brought those
in through jobs/CONSUMERS, installed the corresponding producer and
view bridges and qualified the unrelated private lists constructor in
the disposable join. loans.check_names still checks every reference
and import. A missing definition stops the gate before compilation.

The clean run uses an archive of the API and base snapshots with the
pinned reference supplied through EXACT3_BASE and no lane variable.
RUST_TREE takes precedence when set. A separate copy of layout/api
built both K targets without either Rust variable or any checkout
outside that copy. Both forms of the check require all nine API base
inputs to match the newest snapshot by content. All match 007.

## D. An equality assertion hid a discarded root decision

In the disposable revalidation adapter I seeded the reviewer's two
fallbacks. They call K, compute membership with Rust any and the
index with position, assert equality and return Rust's result. On the
previous branch both Cargo suites passed, 87 skips were refused and
all 134 result substitutions earned witnesses. The assertion itself
was the only reason the changed finder failed.

Commit 3b22680de5 adds a newly mounted child with a dirty parent.
The stock job must issue one receipt and select Block over a second
matching entry with Flex. The prefix contains stale generations of
the same key. Runs with 0, 1, 255, 256 and 257 stale entries exercise
matches on both sides of a block boundary. The admission and solve
calls are perturbed separately. A miss at either call must finish
with no receipt. Selecting the next match must finish with Flex.
None of the three accepts a panic. With both fallbacks restored in
scratch, 115 layout tests and 65 grid tests still passed. The gate
then failed with `discarded successful K answer` for precisely
`la_txn_find_root`, `root_admission` and `root_missing`.

For the other entries a nonzero exit by itself no longer counts.
The checker requires a changed normal observation or a new panic at
the consumer recorded in oracle/adapter/consumers.tsv for that fault.
It matches the Rust source operation at the reported file, line and
column and removes panics already observed in the intact run. These
include explicit contract checks for invalid commands or refused
writes. They establish dependence on the sampled operation only.

The traced bindings also return the intact scalar in place of each
fault and repeat with an equality assertion before returning it.
Both controls must lose the witness. Root controls use a separate
Rust search. Other bindings save the pre-substitution value because
their internal commands have no corresponding stock Rust ABI.
The independent Rust job supplies the expected end observations.

## Follow-up on limits and arithmetic

The K poll cursor, root count, dirty count and queue count are now
u64. The bridge combines first matches from bounded 256-key loans
in input order. The replay steps across 2^32 and reaches u64::MAX
without overflowing. I did not allocate a 2^32-element root vector.
A further native differential matched 65,536 root lookups, 65,536
chain batches and 65,536 debits.

For a same-parent move to usize::MAX with checks disabled the old
adapter panicked too early. Rust recorded a wrapped end of zero and
an undo entry before reaching the tree's index assertion. Commit
dc3a1267ea passes the overflow setting into K. The same setting
selects rustc's arithmetic, independent of debug assertions. The
fixture now compares both panic messages and the bookmark bounds,
journal length, parent and turn after catch_unwind. It covers MAX-1
and MAX with checks off and debug assertions on, then vice versa.
The K replay also checks a short loan, either argument at MAX, equal
indices and different parents. Checked overflow preserves the loan.

## Mutation results and coverage

The two changed implementations have new 40-fault kmutate sweeps
on 3214567e. All publication faults failed. Control exposed a
missing negative legacy-tag case and a missing combination of parent
attachment and root acceptance. The new tests reject both. The
remaining control change swaps equal indices. Its proof is in
mutation-survivors.tsv. The other 18 sweeps retain their original
compiler identities and input hashes. Of 324 samples across 20
files, 311 were refused and 13 are equivalent, with no timeout.

The live job still holds typed edits, general CalcValue insertion,
the undo stack and reattachment and ancestor repair state. The tree
directory and removal loan need paging. The async review retains
marks, heap storage, graph holds, checkpoints and solver and scene
continuations in Rust. See coverage.csv and NOTES.md for each row.

## Clean run on 3214567e

The full check on the dc3a1267ea archive passed in 557.46 seconds.
Each target approved 8,028 of 14,232 sites with 6,204 residual.
All 294 replay cases passed on three arms and Wasm. Both Cargo
overlays passed 115 layout and 65 grid tests and matched five
example outputs each. The combined job matched 49 private rows,
three example panics, four crossed-profile observations and 219
polls in 100 mixed turns. It rejected 87 skips, 136 changes after
successful calls and 89 pairs of bypass controls. Of the 136 changes,
29 produced different normal observations and 107 failed at the
specified consumer. The snapshot check passed in the worktree.

# Transaction group response to the third independent audit

The reviewer tested 0b618a2e6 with transaction commit 00bb87652 and
confirmed all nine rows, including the three partial rows. The fixes
are in 137f92f27 and b906242d1 on integration 513a16a27. The environment
now selects compiler update 5. There was no wrong answer in the
unmodified K on the reviewer's inputs.

## A. A patch below an unchanged layout answer

The original replay accepted N2, which removes `or q.inside` from
`la_txn_answer`. I reproduced that result with all 30 reachable tests.
The eight combinations in `test_la_txn_patch_inside` cover a repeated
ID, the patch bit, layout versus measurement, and an optional trailing
intrinsic answer. The state must request a diff only with a layout and
an interior patch. The existing unequal-ID and refusal cases still run.
The full gate now seeds N2 as `seed_inside`.

In `oracle/adapter/extra.rs` a live job warms the isolated cache and
asks the question again at the same epoch. Both branches assert that
the accepted ID equals the old one. The original Rust bodies report
one revalidated node, one short circuit and zero emitted receipts in
both cases. The distinguishing result is the new live patch on the
boundary. Only the case with a patch below it installs one. A native
library built with N2 changed exactly this row among 44 observations.

## B. A range check could hide a discarded command

I seeded the reviewer's fallback in a scratch example. It checked
that the request was in 1..=8 and took the next command from a Rust
match. The old 255 substitution triggered that assertion, which
counted as a witness. Now the additional trial changes PRINT to DROP.
It requires a normal exit and a change to the stock-checked output.
The fallback printed the original 40 × 10 px both times, so the probe
rejected it with `discarded successful K answer` for
`valid_la_txn_run_request`. All 60 skip tests still passed against the
seeded adapter, showing why the extra check matters.

The traced bindings keep the earlier refusal and malformed-command
tests. In addition, `oracle/adapter/faults.py` injects 26 alternate
results and five changes to output slices after successful calls.
This covers every command named in B, including publication, the undo
and eviction programs, frame requests and the lengths and admission
bridges. The seeded product uses the no-leaf program. It, the fixed
frame and the seeded lookup also require different output with a
normal exit. The other probes require a failed invocation or changed
stock observations. They establish a dependency on the sampled
answers. They cannot prove every caller uses every bit of every answer.

## Additional mutations and ownership

The new mutation sample exposed two missing guards. The hold test
crosses active and ending for both headers and roots. The release
test rejects a retained answer outside release and an empty release
inside it, with a successful final release between them. The changed
line number for the equivalent 64-entry append comparison is recorded
in `mutation-survivors.tsv`.

K now searches projected root keys in input order, determines patch
batch sizes and completion, debits counts and selects eviction with
or without a patch. Rust still owns the Vec and map writes and the
job and tree operations listed in `coverage.csv`. All three source
rows remain partial. The group has no private base copy. The old peer
text inputs were subsequently refreshed. See the fourth audit above
for the current comparison against snapshot 007.

## Clean rerun on update 5

All nine focused changes from the review (R3 and N1 through N8)
failed against the committed tests. The unchanged cases passed first.
The full gate also seeded six changes independently. The record credit,
detached insert, run serial, interior patch, seeded argument count and
style changes failed 20, 1, 1, 1, 1 and 26 tests respectively. The
15-file kmutate run refused 250 of 260 changes with no timeout. The
ten equivalent changes are eight in products, one in retirement and
one in undo. The older heap comparison is in the ledger but was
absent from this draw.

The separate build with no Rust tree supplied produced identical K.
The parent joined check also passed, including 66,112 Wasm products
with no imports and 35 private session cases. The group replay passed
145 transaction and 130 style cases in all three test modes and 275
cases on Wasm. The optional root and patch comparisons and queue
baseline are in [research.md](research.md).

The archive check finished in 8 minutes 22 seconds. Both overlays
passed 115 layout tests, 65 grid tests and five example outputs.
The traced overlay matched all 44 private observations and three
panic messages, detected 60 skipped calls and rejected all 96
changed successful answers. The generated [evidence](evidence.json)
records the outcomes by entry. This run was on macOS arm64.

# Transaction group response to the second independent audit

The Linux reviewer tested integration 3b5476346 with transaction
commit 59a539a16. The revised implementation is 1939b61f5 on
integration 49a000de2. Of the nine assigned files, four are complete,
two tests are replayed and three files remain partial. The two
rollback and incremental rows at rung 3 claim only the wired parts.
Revalidation remains partial at rung 2.

## F1. Successful calls whose results were discarded

The original check could detect an early return from all 57 bindings.
Its nine successful-return substitutions missed the five rollback
entries in the audit. The traced overlay now changes a successful
return in every binding listed in oracle/adapter/entries.txt. At a
shared binding it also matters which caller supplied the input.

* la_txn_end_enter has separate commit and rollback trials. The commit
  fixture starts with no credit and then polls with one unit. The
  rollback fixture suspends after an edit and then resumes.
* la_txn_suspend gets an invalid selection after an actual yield.
  la_txn_close_request gets an invalid command during the release
  loop. Both must change behavior.
* la_txn_restore_epoch has its boolean inverted with the actual output
  slot intact. The two parent epochs in the original job are 73 and 81.
* la_txn_replace is tested at the two calls in restore_root and the
  two calls in restore_observation. The traced binding uses Rust
  caller locations to change one call at a time. Selection gets an
  invalid command. Release has just its ownership bit inverted.

The first integration still uses unmodified bindings. The second
runs the real K call, checks its status, then changes the result
without changing the success status. The harness requires an execution
marker and a failing invocation or changed stock-checked observations
or example output. It preserves separate traces for the unfiltered
Rust suite and the private test. See oracle/adapter/faults.py,
runtime.py and extra.rs. The trials cover all bindings and the named
shared call sites. They do not establish that every invocation in
every caller is essential.

In a separate scratch build I restored the Rust decisions for all
five audited entries. I bound each result to a named unused variable,
including both root calls. The six real calls still ran, and the
original private executable matched all 34 Rust observations. The
successful-return check then failed on exactly suspend, restore_epoch,
commit entry, close_request, root selection and root release. Calls to
the observation path could no longer mask the two ignored root results.

## F2. Tree restoration

Rollback is partial at rung 3 in coverage.csv. K controls scheduling,
credit, programs and cursors. The adapter calls only la_txn_wide in
restore.lsrk. The other five helpers run in standalone K replay.
Rust owns undo_reparent, restore_children, restore_removed,
restore_fields, uncount_chain, ancestor walks and typed payload
transfers. The existing live producer needs to lend these objects to
the session. See NOTES.md and the separate replay entry log in
oracle/reach.tsv.

## F3. Evidence provenance

The old evidence was for a different peer join. The new check records
both the production and transaction replay SHA-256 digests, base
snapshot matches, tool pins and tool digests. The group uses the
lead's source reader and its LLVM 22 high-product implementation.
Run `./check.sh snapshot` to compare the current checkout with the
published report, including the compiler and declaration count.
This command rejected the old report at the pin check. Run the full
check after changing any input.

## F4. Detached insert and stale parent

test_la_txn_detached_order gives a detached node a logged parent
with 127 children. An insert has no current siblings. A move back
to the former parent would add one. The test then attaches the
node and checks the 127 and 128 boundaries. The intact case passed
on all three arms. Deleting the insert exception made it fail on all
three. The full check seeds this deletion as seed_detached. This is a
guard test, without a claim that public edits create this stale state.

## F5. Reparent epoch

After successful reattachment the adapter sets the old parent epoch
unconditionally, as the Rust original does. The destination still
uses restore_epoch_if_live. The private reparent case checks parent
identity, undo count and both restored epochs against the original
job.

## F6. Base snapshots

There are no transaction-owned vendored files. The group checks all
nine shared base files, including the license, using the lead checker
or a digest catalog in a detached API copy. An edited scratch copy
failed that check. The lead table and lengths inputs match 006.
The text and tree groups' text copies match 001 and 002. Only the
text group's copy is in the production join. Neither path is writable
by this group. Their owners' refresh is requested in NOTES.md.
The transaction sources directly use base_map64 from the current
table.

## Results for 1939b61f5

The full check passed in a clean git archive on macOS arm64 in
12 minutes 17 seconds using compiler 9d7587d8 and rustc 1.100.1.
The 707 files under layout/api retained their digests and timestamps.
The separate K build with the Rust tree unset matched byte for byte.
Both targets approved 7,351 of 12,853 Lean sites with 5,502 residual.
The new snapshot matched both source digests, 2,754 replay names,
compiler pin and base inputs.

* Optimized native, ASan/UBSan, Pilot and Wasm each passed 140
  transaction cases and 130 style cases. The native entry diagnostic
  reached all 140 transaction functions.
* Both overlays passed 115 layout and 65 grid tests, with none
  ignored. Each matched five paired example invocations. The adapter
  matched 138 turn and 20 root rows, 34 private observations and
  three panic messages.
* All 57 early returns were rejected. Of 62 successful-return changes,
  48 failed their invocation, 13 changed private observations and one
  changed example output. All 57 bindings had a witness.
* All 15 production files were sampled. The check refused 250 of 260
  mutations with ten documented equivalents and no timeouts. All five
  targeted changes failed. The twelve reviewer changes also failed
  in a separate focused replay.
* The binary64 comparison matched 1,048,576 inputs, including 32,768
  infinite fractions. The percentage comparison matched 1,000,144
  UTF-8 inputs and K refused 128 additional invalid byte inputs.

The parent group's joined launcher still reports a stale compiler
pin at this integration. A separate build and replay of the shared
sources passed on 9d7587d8. See research.md for the diagnostic and
the launcher failure. This revision has not been executed on Linux.

## Prior audit and historical results

The review covered d7620f69a in integration aa1a78cb3 on Linux x86-64.
The earlier ledger had five complete files, two replayed test files and
two partial files. The file-level claim for incremental/revalidate.rs
was reduced to rung 2. Only the coordinator assigns rung 4.

### 1. Infinite fractions in intern_calc

The first replay with the new regressions failed two cases. The
calculation case used 10 px and a negative infinite fraction twice
in an empty table. The other case asked 257 questions. The original
failure was 122 passed and 2 failed on the three-arm replay.

The bitwise lookup still compares the original seven words. On a miss
la_layout_job_intern_calc now applies CalcTable::insert directly to
the packed words. It converts the pixel component to NaN only when the
fraction is infinite. The adapter searches in chunks, calls la_txn_calc_px for the
new entry and pushes the returned bits into typed storage. It no longer
lets the Rust insert routine correct an erroneous answer from K.

The empty-table test in oracle/policy.lsrk requires IDs 0 and 1 for
the two negative infinities, then 2 and 3 for positive infinity. It
checks NaN by class and preserves the fraction bits. Another test
distinguishes infinity from the largest finite fraction and a NaN
fraction. The stock and adapted job fixture in oracle/adapter/extra.rs
starts with one ordinary value, then compares four more IDs, NaN class
and fraction bits. The signed-zero and chunk-boundary cases remain.

A wider comparison caught another issue. Converting authored bits to
K f64 canonicalized 0x7ff0000000000001 with a zero fraction. That
changed the next lookup. test_la_txn_authored_nan failed before the
packed-word change. It now checks payload-sensitive reuse. The default
check runs oracle/calc.rs against the Rust table for 1,048,576 inserts.
Only generated NaNs compare by class.

### 2. Live K call followed by a Rust decision

The first overlay still uses the original generated bindings. The
second records successful calls and requires every listed binding to
reject an early return. A discarded `let _` result is also rejected
when the adapter sources are inspected.

The extra check in oracle/adapter/runtime.py changes successful results
after the FFI status and trace. It leaves the return status successful.
For la_txn_skip_new it negates the boolean. The private job has a dirty
root and a solver that refuses. Skipping that root would turn the
refusal into success. A Rust fallback that ignores the K answer makes
the original and changed runs agree, which fails the check. Eight
other substitutions cover calculation search and insertion, changed
roots, review entry, routing and answer handling, the changed range
and the patch cursor. Each trial requires a marker from the changed
binding and either a failed test or a difference from the stock rows.
Only these nine entries have a successful-result substitution claim.

### 3. Revalidation ownership and rollback

The new review cursor carries running counts for nodes, full roots and
short circuits. K supplies the retirement batch bound in the poll
command. Both root and isolated solver errors go through the K refusal
transition with a token for the original typed error. The Rust adapter
returns that error only after receiving the refusal command and token.
The ordered escalation program selects the observed or tree parent,
checks liveness and requests notification, touch and queue insertion.
The adapter executes the typed effects. The rollback bridge also uses
la_txn_end_reply to update credit and la_txn_patch_request to decide
whether restoration has completed.

The stream, mismatched-kind and escalation fixtures in
oracle/publication.lsrk check counts, refusal after an accepted answer,
wrong first and subsequent answer kinds, parent precedence and missing
parents. The wrong-kind fixture first failed on all three arms. It
caught a missing node count when the first reply had the wrong kind.
The private differential observes the exact solver refusal and the
cleared validating flag. The end-reply fixture and 65-entry patch
test check the rollback changes.

The K-only la_txn_validate_step and la_txn_validate_resume still use
standalone tree and journal loans. The integrated adapter has a
separate review loop. Rust coordinates suspension, owns typed marks,
searches the root slice and executes solver, tree and scene effects.
The row is partial at rung 2. The other partial row, incremental.rs,
keeps its rung-3 scope for the bodies wired through the job adapter.
Rust retains typed edits, general CalcValue insertion, live solver
instances and shared cache publication. The lead's work and journal
services still need the provider that lends the actual live objects.

### 4. Serial guard

test_la_txn_no_run_serial supplies a layout answer with changed parent
summary, children and run serial zero. It requires escalation and release
without caching the fragment. The existing nonzero case requires the
opposite cache decision. The full check also removes the serial guard
in a separate copy and requires a failing test. See seed_serial in
oracle/check.py and the targeted results in evidence.json.

### 5. Lookup growth and question count

* la_txn_saved uses links in the journal. la_layout_job_mark_dirty and
  root lookup use two words per key, retaining insertion order and the
  first ordinal of a duplicate root. Each search consumes key bits,
  then tag bits for journal rows. Copying a prefix preserves links.
  Observation, root, legacy and patch holds join the index after the
  owner publishes the undo cursor. A refused acquisition leaves no
  dangling link.
* la_txn_count uses the shared base_map64 for multiplicities. The
  owner sizes the loan for live and displaced ancestors at half load.
  The map has expected constant-time lookup with that load. As with
  the shared table, collisions can require additional probes.
* la_layout_job_accepted_fragment and observation membership use
  lower bound on immutable projections sorted by packed key. The root
  index is built during the charged input pass. The initial dirty
  index remains valid while the stack is popped.
* The ABI processes a stream with a u64 count and offset. It needs
  only the current answer and whether it is first or last. The typed
  owner retains every accepted answer. The direct boundary uses the
  length of the caller's loan. The Rust observation producer at
  src/incremental/observe.rs lines 451–455 marks a seventh distinct
  question ineligible before insertion. Although ordinary captures
  are bounded there, the independent review interface now handles
  larger inputs too.

The K replays check duplicate lookups across 1,024 dirty keys, generation
reuse, a full directory, 254 cursor-only observation appends, multiple
tags for one node, patch table deletion, reuse and overflow, and 512
sorted patch rows including fragment zero. The 257-question sequence
checks every transition. A separate case resumes at offset 2^32 in
a sequence of 2^32 + 1 and checks the last answer and all counts.

### Reproduction

Use the environment in README.md. Run `./check.sh build` with the Rust
tree unset. Run `./check.sh` with the pinned tree for the differential,
Wasm, mutation and adapter checks. The generated report is under
`$CARGO_TARGET_DIR/txn/evidence.json`. The checked-in snapshot is
published separately. Run `./check.sh audit` to repeat the mutation
sample alone. The mutation worker builds the reverse dependency graph
from the original source. It first tries small direct fixtures where
available. Every survivor must pass all reachable transaction tests
including the committed vectors. The timed-out Linux review is prior
evidence only. The new run was on macOS arm64.

A separate scratch reproduction at 30344ab68 also bound the real
skip result to a named unused variable, then used the Rust condition.
The unchanged and inverted runs each returned all 25 stock observations.
That equality violates the new substitution requirement independently
of the source check for a literal discard.

The peer integration and mutation run exposed two more gaps.
test_la_txn_cursor_holds checks publication of each hold through the
cursor alone, including a refused draft. The lead's commit, rollback
and multiple-root fixtures also check duplicate suppression.
test_la_txn_review_layout_then_measure requires an earlier layout
answer to survive one measure reply. That catches inversion of the
stored layout flag, which the previous six-reply test missed.

### Verified results

The full check in a clean archive of 77407f2cd finished in 11 minutes
15 seconds on macOS arm64 with compiler 2f0700f0 and rustc 1.100.1.
All 693 files under layout/api retained their hashes and modification
times. The separate build without the Rust tree produced identical K.

* All 139 transaction and 130 style cases passed on optimized native,
  ASan/UBSan and Pilot. All 269 passed on Wasm. The separate native
  diagnostic entered 140 of 140 group functions.
* The two adapter configurations each passed 115 layout and 65 grid
  tests with none ignored. All 138 turn and 20 root rows matched.
  All 57 individual skips and nine successful-result substitutions
  were rejected. The private checks compared 25 observations and
  three panic messages against the stock bodies.
* All 15 production files were sampled. Of 260 mutations, 250 failed
  and ten matched the documented equivalents. None timed out.
  Eight equivalents were in products, one in undo and one in
  retirement. The ledger retains one previously sampled heap tie
  comparison that was absent from this draw. The four targeted
  mutations failed 20, 1, 1 and 26 cases respectively.
* The binary64 differential matched all 1,048,576 inputs, including
  32,768 infinite fractions. The percentage comparison matched
  1,000,144 UTF-8 inputs and K refused 128 invalid byte inputs.

See evidence.json for the executed checks, oracle/reach.tsv for
function entries and research.md for the separate ten reviewer
mutations and peer integration. Linux execution of this revision
remains unverified.
