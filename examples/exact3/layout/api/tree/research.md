# Layout tree study

The first comparison is rendered_text on a 16,385 byte blank prefix with
a final visible byte, normal whitespace. Time 2,000 calls per sample in
alternating order, check every answer, and compare a second Rust pass as
noise control. Record the shared input size and per-call allocation. The
Rust public entry includes dynamic tree reads. K receives the borrowed
text and rule. This measures a boundary and scan together. No shipping claim.

The scan replay covers six CSS rules, seeded ASCII and part boundaries.
Both targets use u32 slice indices. A paused read needs both source identity
and version because stores can recycle addresses.

[Observed](oracle/samples.csv) on this shared host, the median of nine
samples was 22,389,847 ns for Rust and 17,885,578 ns for K. The second Rust
pass ranged from 18.8 to 35.1 ms. Both paths borrow 16,386 input bytes and
allocate no heap storage per call by inspection. The variation and different
call boundaries preclude a speed claim.

The child walk requests a read before advancing. The K header stores
depth even in measured mode. Rust keeps the backing allocation and an Rc
alive for a suspended scan in the integration adapter. No callback pointer
crosses the ABI. A short stack leaves the cursor unchanged for retry.
The per-byte visit limit is tested independently from traversal order.

The K child list allocates space for its refusal words with the list.
The Rust list allocates bits on demand. A logical word count still controls
billing. The code counts ordinal changes separately from list copies.
The stock oracle emits a rolling hash over each ordered key, generation,
position and refusal after moves, deletion and reuse. Six widths fit Pilot.
The two largest sizes run only through the optimized ABI on both targets.
The test checks credit consumed against actual flag writes.

Storage and edits use private rows because the public LaBoxStyle has
nested records and bools. [The codec](storage.lsrk) is standalone K.
One shared box occupies 213 u64 words, one text style 27 and a slot 56.
This is expensive compared to compact Rust values. The heap reuses free
blocks whole and can fragment. Counts fit the allocated slot space.
Tree text entry uses the unchanged base snapshot 002 text module for
UTF-8 validation. Neither hashbrown nor libm occurs in the assigned bodies.
The lengths producer supplies exact decimal raw units and comparison
evaluation. The tree keeps a frozen dependency projection as described below.

The stock edit vector hashes eleven public observations including leaf
hints, keyword reads, ordered child keys, checked removal, text, versions
and dependency totals. Intermediate observations include two different
turns. Exact tests for allocator failure and restoration supplement this
hash. A hash can conceal collisions. The Rust debug rendering includes
pointer identities. The K dump uses explicit handles and hex fields for
comparison inside one session.

The private rollback probe checks the two-stage downward move under
one and maximum credit, zero-credit polling, orphaning, restoration,
repeated restore rejection, and single-field damage to refusal bits and
counts. The Rust suite through the additional order projections passed
48 debug unit tests. That adapter marshals ordinals and lists for
non-append operations in linear space. A fast tail projection keeps
ordinary appends constant time. No performance inference follows from
adapter execution.

The first wide mutation run found a missing source pattern for flag
growth. A second found a stale epoch pattern. Both failed in the harness
before the mutant ran. Subsequent seeds change the actual flag write and
the epoch assignment. The initial Rust runner also selected rustc 1.93.1
outside the workspace and looked for dependencies in release/deps.
The pinned tree uses 1.100.1 and per-package directories. Running rustc
in the tree with paths from Cargo JSON resolved both errors.

## Integration follow-up

The merge at e1c90be60 brought in the lengths implementation. The
temporary comparison replies and edge fixtures were removed. All public
calculation operations now use the lengths owner's LaCalcTable and
seven-word loans. Tree freezes a five-word-per-row copy for dependency
queries before acquiring the first immutable style. Shared styles store
eight words of box dependencies after each 205-word payload. Text and
leaf edits reuse those counts. The extra eight words save traversing the
grid forests when a measurement changes.

The child cursor retains its mode across restarts. A raw cursor can ask
for a new checkpoint after store reuse. A measured cursor can be kept in
five u32 words when traversal is shallow. The K heap uses two header words
per payload. It handles zero length, growth refusal, release and rollback
holds without a Rust allocator. A 56-word slot, 24-word header and
non-splitting free list trade memory for stable identities. Memory use
depends on the order of previous allocations even at equal live node
counts. No claim is made about peak resident memory of the entire job.

The editor reserves crossed keys and journals before publishing. The
admission adapter copies only input fields read by the rule. The order
adapter has an O(1) append and copies an entire sibling list for a
non-append edit. The original Rust tests still call the original
transaction writer for high-level mutations. That run does not
establish an integrated K owner of SimpleTree. In the K-only tests a
measured slot can be saved, removed, restored and retired through the
leaf table, including an exhausted undo loan and retry. The session
owner coordinates the two services in that fixture.

The fixed join is still needed. The new record importer rejects boolean
fields as well as nested records. The group uses no dynamic K import to
carry style aggregates. The text group now provides the identical base
002 text file at combined link time. Vendored text is used separately
for this group's check. The new compiler rejects missing callees in a
joined source. Rechecking on 378c10b8 also used Rust 1.100.1.

## Test inputs

| style/tests.rs case | How the tree path is exercised |
|---|---|
| Dimension scans | 120 px, percentage, 90 px, percentage and 120 px with measured and unmeasured transitions. Both edit modes track the number of style scans. |
| Child and text reads during rollback | A percentage indent and a measured sibling, two relative and fixed edit rounds, one-credit repairs and restored state. |
| Four cursor restarts | Same store replacement, transferred address, shorter replacement, equal-length replacement. Stock Rust tests supply actual reused allocations. |
| Suspended scan rollback | Original cursor and version across new text and restoration. |
| Vertical writes | Depth 8 and 64 with siblings outside the path. Separate counts for one and three changes. |
| Authored lengths and calculated edges | The oracle compiles the original two case bodies, shadowing their resolver names with recording forwarders. K replays raw terms, comparison programs, missing bases, saturation and NaN. |
| Whole-tree damage | Flag change, changed count with preserved indices and a different node-local refusal. |
| Downward reparent | Rust state equality and child identities before and after each rollback budget. K verifies the ancestor steps and the surviving refusal. |

The keyword vector covers five variants in seven positions for three
display classes. The diagnostic vector checks the stream using the
polynomial contribution of each borrowed Debug field. This detects
label, slot, ordering and request errors. It cannot establish that K
independently formats nested derived Debug values. The test hashes and
other rolling digests can collide. The K-only diagnostic comparator
uses session handles and does not reproduce Rust allocation addresses.

## Development failures and changes

The old version-restoration mutation returned this result with a test
that compared only state text.

```
{"ok":true,"passed":1,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":9776.903}
```

Text versions are deliberately omitted from state text. A direct version
check now detects the change. Earlier stale mutation patterns gave
`AssertionError` and `AssertionError: ('m[r+3]=epoch', 0)`. The runner
requires each mutation to match once and a real failing test to run.

The first length run reported the following failure.

```
FAIL test_la_tree_length_126: pilot=Ok(0) arm1=`test_la_tree_length_126 0 0` arm2=`test_la_tree_length_126 0 0`
3-arm parity test trial.lsrk: 134/135 passed (Native -O3 == ASan/UBSan == Pilot)
```

For f32::MAX, a saturation diagnostic still carries a usable answer.
The first temporary fixture treated all diagnostics alike. The
production table now uses lu_saturating and the real resolver. The
self-only edge check accepts saturated values too.

The first post-merge combined build stopped with

```
ValueError: base_compare defined in tree/vendor/base/002/text.lsrk and text/vendor/base/text.lsrk
```

The two files were byte identical. SOURCES now relies on the earlier
text group. The compiler's earlier missing memmove error and the
non-storable slice and callback probes are recorded in BLOCKERS.md.

## Integration at 57ddbe47c

The lead reproduced this failure after the leaf interface changed.

```
replay.lsrk: K line 7887: la_leaf_table_edit mutates result. Use `edit result:` at the call
```

The previous call already passed result by edit. The parameter preceding
it now takes an undo slice. The tree fixture lends its zero-length prefix
for the refusal, then the full one-word loan for retry, restore and
retirement. It checks the saved tag and the restored source as well as
the original refusal and slot assertions. The combined check includes
only production files, so the standalone replay is needed to catch this.

The K transaction service can now drive the snapshot operations. The
additional test uses the real journal for a suspended 16,385-byte scan,
an edit, a zero-credit poll and a one-credit rollback. The original
handle and text version must be restored before the scan resumes. The
same suite includes the transaction group's own tree reuse, move and
commit probes. The session that supplies Rust test-facing borrowed
objects is a separate integration boundary.

## Mutation findings

A generated fault was sampled in every production source using kmutate.
In addition to the hand-picked seeds, these survivors prompted tests.

| Source | Change the earlier suite accepted | Added observation |
|---|---|---|
| children | Restart accepted a four-word source | Refusal and preserved target depth |
| bitmap | Unmarked append left a pending record | Both marked and unmarked append plans |
| admission | Suppressed the preferred-size refusal | Five keywords in every size position |
| tree | Skipped key validity before subtree check | Removed key after reuse |
| proofs | Reversed a proof equality | Equal and unequal normalized proofs |
| fields | Rejected every fractional track | Equal tracks at different offsets and an unequal value |
| undo | Required both forms of exhaustion | Independent generation and journal exhaustion before allocation |

During the first sweep a running shell read the end of a modified audit
launcher and printed `syntax error near unexpected token ';'`. The file
results had already been written. The revised launcher passed bash
syntax checking. Reruns use the saved source and additional witnesses.
The sample is deliberately small. Passing this set cannot establish
that every possible fault is detected.

[The final sample](oracle/audit.tsv) contains 15 refusals and zero
survivors, one generated change per file. Each row points to the
original expression in the production source. The targeted reruns for
the seven findings used the strengthened tests. The six boundary and
journal checks passed on native-o3, native-asan-ubsan and Pilot. One is
a repeat of the public tree trace and three come from the txn group.

## Scratch adapter integrity

At the final gate I compared style/tests.rs byte for byte with the
pinned Rust source. I also compared everything from the first test
attribute to the end of each of style/admission.rs, style/order.rs
and style/children.rs. All four comparisons matched. These files
contain 12, 10, 2 and 1 test cases respectively. The adapter build
warns about unused Rust helpers, an unused order import and taking
mutable references to temporary maximum budgets.

## Compiler change during the 57ddbe47c run

The previous pin passed the main 149 checks, 23 seeded mutations, the
112 and 67 release tests and six journal and boundary checks. The
compiler changed between the first and last checksum reads. The
evidence writer correctly stopped at the following assertion.

```
File "oracle/limits.py", line 21, in <module>
    assert data["compiler_sha256"]==tree.run("sha256sum",tree.laser).split()[0]
AssertionError
```

The new run starts at 9a723f226 with compiler 2f0700f0. It regenerates
the evidence from the Rust oracle and keeps both checksum and joined
source assertions. The transaction group added a fourth tree test
requiring an observation record to stay live when a tree-only restore
is refused. The second suite counts all the transaction tests it joins
and explicitly requires the new guard.

## Final run at 9a723f226

The new gate completed with the same compiler digest at both ends.
Lean approved 2,600 sites on each target, with 1,742 residual. The
combined build approved 6,668 on each target with 4,969 residual.
The 149 main checks and seven journal and boundary checks passed in
all three modes. One test repeats. The hand-seeded suite rejected all
23 changes. The new kmutate run reproduced every row in oracle/audit.tsv
with no timeouts. The release suites passed all 112 and 67 tests,
including ignored cases. See REPORT.md for what each run establishes.

## Steering audit on 2f0700f0

No entry for layout/api appears in SILENT-FINDINGS. The joined production
and ABI source had no duplicate declarations. The current compiler checked
the join for missing callees. The tree production sources use no eq_at,
signed 64-bit slices, arenas or f32 literal arithmetic. Their largest
local array is 27 u64 words. The large arrays in replay fixtures are
native and Pilot only. The Wasm runner supplies the large buffers.

The exact state writer now lends keys, addresses, epochs, child positions,
limit and free-list values to K one at a time. K writes the complete
Debug syntax of these fields, including absent, unmeasured and measured
leaf cases. The new scalar test compares each byte with a stock Rust
format for zero, maximum values, a synthetic pointer and empty and
nonempty lists. It passed all three arms. Opaque nested values still
receive their own Debug calls by request. The independent packed dump
remains useful for comparing two snapshots of the same K session.

## Text input audit

The first generated run failed at the following case. The printed input
was a run of 32,769 spaces, abbreviated below.

```
assertion `left == right` failed: seed 0x5eed1248 case 65536 rule Pre bytes [32, ...]
  left: 1
 right: 0
```

The test caller had lent 16,384 heap words for every edit. Reusing the
whole free blocks had left no large enough block for the final part
boundary. The caller now requires a refusal to leave the slot and
counters intact and checks that remaining space cannot hold the payload
before growing the loan. It must then succeed on the same input. The
repeat exercised this retry once. The native run compared 1,000,000
valid inputs, 1,000,117 scan steps and 62,500 invalid UTF-8 refusals.
The Rust String API cannot accept an invalid sequence, so the oracle
for invalid bytes is str::from_utf8 and the K slot must stay unchanged.

## Adapter bypass control

A first projection trial stopped with `NameError: name 'folder' is not
defined` in the scratch installer. Supplying the adapter path let the
trial proceed. The first deliberate dependency bypass then reported
`AssertionError: ('adapter accepted skipped call', 'la_tree_project_deps')`.
The original probe used absolute sizes and did not ask for ancestor
hints. An authored percentage and an explicit observation of the root's
counts and hints now distinguish this case. All 15 initial controls
were rejected with that change. The normal suites use the unmodified
generated bindings. The separate control uses a second link of the
same overlay and archive, with optional early returns before the FFI.

## Deliberate adapter bypasses and public panics

A direct rustc build of the full unit suite failed during development.

```
error: the crate `hashbrown` requires panic strategy `abort` which is incompatible with this crate's strategy of `unwind`
error: the crate `foldhash` requires panic strategy `abort` which is incompatible with this crate's strategy of `unwind`
error: the crate `exact_layout_unit` requires panic strategy `abort` which is incompatible with this crate's strategy of `unwind`
```

The stock Cargo suites keep their normal profiles. Only the test-only
bitmap entry requires an additional in-module probe, so the control
compiles the unchanged rotations and splices test alongside the same
projected flags and generated ABI. That unit needs only std and the
bindings. An earlier probe tried to print the TextVersion wrapper and
got `error[E0277]: TextVersion doesn't implement Debug`. The probe now
compares its public u64.

The expanded control initially reported these accepted bypasses.

```
la_tree_project_anchor survived
la_tree_project_order survived
la_tree_rewind_start survived
```

An append-only tree can keep reporting valid indices when anchor reads
always select slot zero. Reparenting 257 existing roots into position
builds the groups through the order editor. Moving the penultimate key
to the front then observing every ordinal exposes both failures. A
rollback poll handles 32 records, each restoring up to 64 children.
The probe now removes and restores 2,049 children with one credit at a
time. It observes the poll sequence as well as the final length.

The final control enumerates every K entry reached through the Rust
overlay. A bypass must actually hit its hook and cause a different
observation or a process failure. A normal run must first match the
reference. All 53 individual bypasses and a combined bypass failed.
Five public panic payloads matched the stock crate, including a stale
read and write, anonymous mutation, cycle and invalid destination.

## Audit after the writer changes

The changed source selected a new mutation for undo.

```
SURVIVED undo.lsrk:99  `false` -> `true`   if la_simple_tree_undo_reparent(edit m:, edit h:, key:, former: la_tree_none(), index: 0, edit walk:)!=0: return false
```

The previous exhaustion case tried an occupied parent and a clean tail
undo. It did not try a valid tail while its parent still had a pending
dependency repair. The new witness checks the refusal and the generation
and walk before charging one unit, then retries the same tail undo.
The repeated kmutate invocation rejected the changed return. The
15-row sample in oracle/audit.tsv reflects the final outcomes.

The first run with the expanded adapter passed the full 112 and 67
tests, then stopped at the source check because the scheduled merge
changed core/marks.lsrk while the Rust suites were running.

```
File "oracle/limits.py", line 25, in <module>
    assert (tree.out/"tree.lsrk").read_text()==source
AssertionError
```

The merge also supplied three additional transaction cases. The new
suite checks ten cases including the original seven. A clean archive
of the merged API, c1461ee42, isolates the build from later merges.

## Final verification after steering

The clean run at c1461ee42 completed both Lean builds, 152 tests
including 136 Rust vectors, eight native and eight Wasm order traces,
the generated comparison, 26 deliberate mutations and the 54 bypass
controls. The stock suites passed 112 and 67 cases. Ten boundary and
transaction checks ran on all three arms. Repeating the boundary gate
after adding the pending-undo assertion reproduced the clean run's
evidence byte for byte. The check validates the compiler digest and
compares the production join with the actual built file. All nine
assigned paths occurred exactly once across the API ledgers.

State formatting now reaches rung 3. No original state_text body
remains in the overlay. Rust provides nested Debug values on request
and the actual Rc address. The selected keys, formatted optional
pointer, numeric fields, list structure and field order come from K.
Two rows remain partial due to the live ownership services documented
in BLOCKERS.md. Their K-only implementations and Rust projections
are tested separately. The measurements in oracle/samples.csv are
the baseline collected before the later adapter work.

## Independent checkout audit

The new line ledger counts newline bytes in the nine pinned files.
The assignment counted the final split element as well. This accounts
for the difference between 4,851 and 4,842. The set of files is unchanged.

I generated a separate native driver that enters each case of each
replay and verifies its answer, with one counter per K function from
SOURCES. The first attempt to build this extra driver failed.

```
calls.test_la_tree_state_values (function 753), declared on K line 9188: Lean cutpoint check failed. Function not proved.
```

The generated test repeated the same comparison loop nineteen times.
I factored out the byte comparison, keeping the per-field position,
bounds guard and final length check. The first diagnostic run entered
312 of 340 functions. The direct suite missed helpers for grid and
flex values, allocation growth, style epochs, display, text refusals
and several adapter operations. The later boundary tests exercise
these directly. One initial comparison between a u64 free-list link
and a u32 block ID failed to type check.

```
[LSR0105] binary operands have different integer types: `u64` and `u32`
```

The expected ID is now widened. All four added tests passed on native
release, sanitized native and Pilot. The diagnostic uses a separate C
copy. The Rust suite and three-arm test builds remain uninstrumented.

The integrated reparent path now asks K about each ancestor before
reading the old parent, then about the destination after accounting
for a same-parent move. The input index crosses this boundary as u64.
A cycle or stale key must take precedence even with usize::MAX. K also
decides when a generation is exhausted. For the journal I found that
converting its u64 length before comparing it with the loan could
wrap a full journal back to slot zero. Test the original count, then
convert only the checked index. An injected length of 2^32 exercises
that path without allocating billions of elements.

The unchanged-function measurements fell from 612 to 562 and from
715 to 572 lines. A new guard makes the enclosing function count as
changed. The Rust job still performs the rest of each structural edit
and holds the payloads. Both implementations remain partial.

This compiler distributes its commit in K_PIN and the compiler-pin
file. The CLI declines the --version flag with "unknown subcommand".
The gate records the environment pin, checks the pin files and hashes
the executable before and after the build. The Rust version is read
from rustc in the reference workspace.

The repository archive at d60235e72 built with RUST_TREE, EXACT3_BASE
and LANE_ROOT unset. The first full run then stopped during mutation
selection after the main replay and generated text comparisons passed.

```
assert replay.count(a)==1,(a,replay.count(a))
AssertionError: ('m[6]=1', 2)
```

The journal boundary fixture now also sets the subscription bit. The
mutation includes the production return statement in its search so
only the subscription write is changed. All 26 search strings occur
once. A fresh archive of e97040390 was used for the rerun.

The separate kmutate pass rejected one generated mutation in each
of the 15 implementation files, with no survivors or timeouts. Its
edit.lsrk sample now forces the removal-journal capacity guard true.
The selected sites, replacement expressions and results are in
oracle/audit.tsv. Only this sample was run. The deterministic seeds
in the main gate are a separate set.

The e97040390 rerun passed, with matching manifests of all 30,220
archived files before and after the two commands. The recorded result
has 156 main and ten boundary cases, one repeated, and no missing
function entries. The K library passed the stock release suites with
112 and 67 cases. The negative link rejected all 58 bypasses and the
ten panic comparisons matched. The reference answers and generated
function-entry ledger also matched the earlier diagnostic run.
The combined build in the d60235e72 archive used the same production
inputs and produced a Wasm module with no imports. See REPORT.md for
the native and Wasm counts. Only Linux x86-64 was available here.

## Independent reviews and Update 5

The Darwin review ran with 91ed8193 while our previous evidence still
named 2f0700f0. After the merge I refreshed the pin and checked the
tree's actual snapshot dependencies. The text module retained the
path requested by the lead. The contents now match 006. Linking the
new Unicode comparison against the archived 2f0700f0 tree reproduced
the old error.

```
assertion `left == right` failed: U+0277 upper=true
  left: [201, 183]
 right: [234, 159, 157]
```

The two wrong-answer witnesses were committed before changing the
bitmap. The empty insert and the pending-row projection returned 1
and 2 respectively on native-o3, native-asan-ubsan and Pilot. The
private planner comparison included clear inserts at word boundaries.

```
seed 0x9b709385 case 8 [9007199254872064, 1125899906842624, 74766790694912, 1073743872] op 0 index 256 to 17 marked false want false got true
assertion `left == right` failed
  left: [11909, 0, 0]
 right: [0, 0, 0]
```

For the public transaction, calls 1 to 13 of the parameter sweep
took three polls in Rust and four with the old adapter. Case 14 took
four in both. Cases 15 to 20 took four in Rust and five in the old
adapter. After the sparse bitmap fix, all 20 traces matched, as did
66,869 insertions, 66,579 removals and 66,552 rotations. This comparison
checks whether there is work. Separate shift and transaction cases
exercise the resulting word edits.

The new allocator test initially failed with return 2 on all arms.
Reusing a two-word payload consumed the only fourteen-word block.
Splitting the free range, coalescing both neighbours on final drop
and extending a free tail on growth fixed the example. No live payload
moves. The dense order loan shares the group and movement functions
with the standalone representation. The old 56-word row is never
allocated per physical tree slot for integrated order operations.

The new per-method expectation distinguishes the entry for a field
projection from one for key validation. Restoring each unmodified Rust
method separately in two temporary copies produced these failures.

```
missing K entry for children
missing K entry for hints
```

## Second mutation sample

The sample uses seed 5 and two generated changes per implementation
file. The first run exposed a missing assertion about clearing every
word of a completed text checkpoint. It also exposed missing checks
for the initial and decoded column flags and both short buffers in
tree initialization.

The bitmap mutation at line 135 forced every shift to return pending,
even when the caller supplied a credit. The polling fixture kept
retrying with one unit. I terminated the two stalled native arms in
my temporary mutant copy. I excluded that attempt from the result.
The updated fixture fails if an incomplete shift leaves credit unused.
It also retains the original comparison of words written and credits
spent. The same change is retried in an independent mutation run.

The subsequent order fixture moves the first item across two groups
of 65. It checks lengths 64 and 66, the permutation and the number
of ordinal writes. Tests of calculation-table import reject a short
input and two occupied states, then accept the same input in an empty
session. Grid contributions now distinguish all eight track tags.
Tests distinguish the contents keyword bucket from flex, block and
out-of-flow uses and the anonymous key from its owner. A shared style
cannot consume a reference while the row loan is full. A local text
change that crosses a refusal boundary must report its ancestor once
and preserve eleven bytes across two words.

## Update 5 reproduction

The first archive at 57a646087 used a fresh compiler cache and target.
The K build passed with the Rust tree, lane name and base override
unset. The complete Linux check then passed with 161 main and 14
boundary cases, 349 of 349 production entries and the stock suites.
The two manifests matched across all 49,098 files.

I also replaced the local text file in a disposable copy with the old
snapshot. My first direct probe passed an unresolved relative parent
in TREE_API. Its lookup of api/base/snapshot failed with FileNotFoundError.
The audit script supplies an absolute parent from pwd. With that path,
the snapshot check rejected the old copy with this diagnostic.

```
AssertionError: (PosixPath('$COPY/vendor/base/002/text.lsrk'), '006', ['001', '002'])
```

Restoring 006 passed the check of all seven base modules. The main
check and the K-only build run the same guard. All ten Python files
parsed using the Python 3.9 grammar under Linux. This does not verify
the system linker or SDK on Darwin.

## Adapter checks and audit runner

I added direct checks of the K functions used to marshal the adapter.
They cover all four refusal-walk results, all replacement masks, search
sentinels, a shift with a carry across a word boundary and the second
poll of that shift. They also cover missing capacity at initialization,
an undersized output, invalid text, node projections, writable versus
read-only anonymous keys, ages, paragraph limits and proof changes.
The separate diagnostic build observed 349 production entries and
24 entries from the three adapter K files.

I edited the audit loop to include those three K files while a running
shell was reading the previous version. The ten production rechecks
wrote all 20 results and then that shell exited 2 with this error.

```
./oracle/audit.sh: line 16: unexpected EOF while looking for matching `"'
```

The revised script passed bash -n and the separate three-file run.
For the combined sample I used the script and sources from a single
unchanging archive. The audit is separate from the 29 deterministic
mutations in check.sh. It leaves every survivor visible even when the
change is equivalent.

The archived audit of a35e4eccc completed with 35 refusals and one
equivalent survivor in 36 seeded changes. All 18 reports recorded zero
timeouts. The sampled sites, substitutions and results match the
committed ledger. The audit exited 1 with the following output.

```
kmutate: heap.lsrk: 2 seeded, 1 refused, 0 timed out, 1 SURVIVED
  SURVIVED heap.lsrk:49  `<` -> `<=`   while next!=0 and next<id:
```

The merge of 7ed7c602af brought in the updated parent journal service,
the cold drain and the text group's refreshed Unicode module. I compared
the joined tree and main replay against the archived inputs byte for
byte. The transaction and graph sources selected by limits.py and the
Rust overlay helper were unchanged. The parent build at 8962c013c1
reported both copies of text matching 005 and 006. Both targets approved
7,513 of 13,120 sites and the linked Wasm had zero imports.

The full gate in the clean a35e4eccc archive passed 161 main and 27
boundary tests with one shared case, and the integrated release suites
passed 112 layout and 67 flex cases. All 49,100 source hashes matched
before and after. The last direct replay entered all 373 instrumented
functions. The new evidence and entry ledger are copied from this run.

My separate bookkeeping assertion that every line of answers.txt is a
three-arm fixture initially failed with AssertionError. There are 138
Rust records. The generator includes 136 in the main replay. The order
records at 8,192 and 65,536 children run in large.rs and large.mjs along
with the six smaller cases. I checked the two sizes, the eight trace
count and the 136 generated test count against the archived evidence.
The reference answers file is unchanged.

## Third audit and compiler 3214567e

The raw length witness in d19e4cdd28 printed `4294967295 ok` and
panicked on the next value with `TryFromIntError(PosOverflow)`. It
exercised the adapter conversion with a synthetic length. Native
values, the K page test and the linked contents traces are described
in AUDIT-RESPONSE.md. The new scan writes a nine-word checkpoint
and requests one bounded loan. The reference already used 16384
bytes per step. Restored texts keep their old revision.

Two independent release archives rebuilt from 75231b7cae with M4 and
M6 in K failed the linked checks at MAX-1 and the visible wrapper.
One returned the exhaustion payload instead of MAX. The second lost
the anonymous key and completed a step early. The unmodified build
passed 165 main cases, 34 method checks, 63 binding checks and both
stock suites. Subsequent commits migrated transaction storage and
extended coverage. Direct runs after the style and leaf changes
rejected 67 and 69 binding bypasses respectively.

The first sample of fields.lsrk and undo.lsrk exited 1. The flex factor
comparison at line 315 changed `or` to `and`, losing floating point
equality on signed zero and NaN. Both factors now have equality,
inequality and NaN witnesses. The guard at undo.lsrk line 159 had the
same mutation. The rollback trace now refuses restoration before the
orphan walk has been undone and verifies the ticket is still usable.
Both files passed on resampling. The first state.lsrk sweep exited 1
at line 269 when a mutant accepted the wrong dependency count. The
limits suite now exercises every length from 0 to 9 for all three tags.

The parent API command stopped with `AssertionError: update the
recorded compiler pin`. Its recorded pin was 335a4d45. The group run
uses 3214567e. The boolean import and a callback with an actual named
K callee now check. Without the named caller the callback probe gave
LSR0105. The void finalizer and stored slice still fail as described
in BLOCKERS.md. The reviewer used Darwin. The Linux native linker
dry run checked the Clang override without an Apple SDK.

The aggregate diagnostic used the parent's unmodified
`groups.combined(report,check_groups=False)` directly after the pin
check stopped its entry point. The current compiler built both targets.
The combined source SHA-256 was
`da0f395338e5f37903cbebe70d170ab34f90df5e88a0627334b4192e23bcb11d`.
Lean approved 7,808 of 13,777 sites on each target, with 5,969 checked
at runtime. The published modules approved 2,200 of 3,452 each. The
Wasm product probe ran 66,112 operations with zero imports. The accepted
root replay matched, and the shared checks passed 51 tests and 822
page operations. This is diagnostic evidence. The parent command's
recorded-pin assertion remains a separate failure.

I ran a one-case K program with the proposed Darwin linker setting
on Linux. The compiler reported a complete entry and all three arms
passed. This checks argument handling only. The macOS toolchain was
unavailable.

The new sample in oracle/samples-3214567e.csv uses the release archive
from 29a3e2aa4b. Medians for 2,000 calls over 16,386 bytes were 43.33 ms
for Rust, 47.79 ms for K and 43.96 ms for the second Rust sample. The
control ranged from 35.80 to 85.31 ms under load. This is a timing
baseline only. The integrated scanner keeps the same nine checkpoint
words and borrows each 16 KiB page without allocation. The job directory
now uses 56 u64 words per provisioned slot in addition to its 24-word
header and the typed views. A style ticket uses nine words. Each saved
leaf member uses four words plus a reference count and the host's
optional source view. Block costs are unchanged. The job still bears
the cost of its typed views, and the estimates exclude allocator overhead.

The separate mutation record retains the 91ed8193 results for unchanged
files and the 3214567e results for ten new or edited implementations.
Each run used seed 5 and two generated changes per file. The state
resample refused the length mutant as well as the stage comparison.
The only new equivalent change, in scan.lsrk, writes the existing class
back on a tie. The other survivor was already documented for heap.lsrk.
The earlier audit passed all 27 limits tests and reached 382 of 382
measured functions at 75231b7cae. Its build and full check left all
60,632 source files unchanged. The new implementation has a different
function count.

## Whole-state refusal regression

At 29a3e2aa4b the release library suite printed `47 passed; 1 failed`.
The failure in
`style::tests::whole_tree_state_detects_a_missing_refusing_child_bit_and_local_refusal`
was `internal error: entered unreachable code` at style/state.rs:82.
The new writer had accounted for values produced by normal admission.
The test writes UnsupportedSpace directly to the private field. The
adapter now matches LayoutRefusal exhaustively and the K formatter
handles all alternatives. oracle/refusals.rs compares 17 cases,
including every length diagnostic and leaf error. The linked standalone
probe passed all 17 with the revised archive. The limits suite checks
the injected value directly. The original Rust test remains unchanged.

For the final gate the mutation runner uses two workers while the
stock adapter checks run. They read the same generated input, keep
separate test roots, and the stock suites use their own target and
two Cargo jobs. The report is written only after both finish.

## Rollback after insertion

The corrected writer at 77eabaa12c passed all 48 Rust library tests.
The jobs test
`an_intrinsic_keyword_edited_in_place_updates_admission_and_undoing_restores_it`
then failed with `assertion failed: tree_k::la_tree_exchange_hold(...)`.
The reduced public trace at 5f41eb34ef failed with the same assertion
in the separately linked adapter. The directory turn lagged the public
turn until an insertion. This made a snapshot taken before an insertion
look stale at rollback. The begin-turn operation now advances the
directory directly. A private entry lends the epoch at capture along
with its K ticket because one journal can span a revalidation and
several edit turns. Restore preserves the public turn and validates
the held ticket against its original epoch. The independent stock
trace then matched, with 34 method omissions and 71 binding bypasses
refused. The old shared-ticket test for a mismatched turn stays in place.

## Update 7 final run

The archive at acdaf7b59b passed the build with no Rust tree configured
and the full comparison with the pinned tree. Its 60,640 file hashes
were unchanged. Both previously failing release tests passed. The two
K files ran 170 and 29 checks on all three arms. The trace entered all
403 measured functions. The compiler binary, shared module hashes,
counts, traces and command lines are recorded in evidence.json.
The independent aggregate diagnostic approved 7,839 of 13,808 sites
on each target and kept 5,969 residual. The parent's older compiler
pin still stops its own entry point before the build.

The final run of oracle/bench.rs used the release library from this
archive. Nine alternating pairs and their Rust controls are in
oracle/samples-acdaf7b59b.csv. For 2,000 calls the medians were
16.395 ms for Rust, 19.416 ms for K and 17.360 ms for the Rust control.
The control ranged from 14.47 to 31.40 ms. Variation and the differing
tree dispatch costs prevent a speed conclusion.

## Shared field and removal journal on 3214567e

Merge fa1c75fe54 published shared/fields.lsrk and updated the parent
compiler receipt. The group stages the four shared modules unchanged
in scratch. The field snapshot now stores one 16-word K ticket. The
first nine words hold its immutable blocks and key. The remaining
words hold the epoch, style epoch, limit, refusal handle, leaf state,
source and height flag. The job still carries the dynamic leaf source
in the paired leaf journal. The original turn is validated inside K.
The exchange preserves the public turn and returns the displaced
blocks for retirement after the source has been put back. A consumed
ticket refuses another exchange while still permitting its final drop.

The linked removal previously retained a boxed TreeNode, 56 saved
words and a Rust Vec of child epochs and ordinals. K now transfers
the scalar fields, proof counts and style blocks in the slot row.
RemovedViews retains the values needed for typed Rust borrows. The
adapter lends each child with its epoch and ordinal. The same shared
operation moves the edge both ways. A refused operation leaves the
progress cursor on the first unprocessed edge. The directory key,
generation and free head are checked again on restore. A completed
discard releases the row's style blocks. The combined transaction
log has no slot for the full removal ticket. K carries the owner,
turn and original key in the last three reserved words of the saved
row and clears them when reinstating the slot.

The packed heap still uses 56 + 4*n words for n children plus the
existing child list. The linked adapter lends a contiguous block of
68 + 5*n words. That includes two headers, the eight-word ticket,
the row and its rewind entries, and storage for the lazy child keys.
The typed child array and refusal bitmap remain separate. The host
has to materialize the three immutable projections if the slot has
never been snapshotted. A first capture can therefore cost a text
copy. The 64-child limit bounds each orphan or rewind step. The
initial zeroed loan and the setup of the immutable blocks are outside
that limit. The directory and heap need paged loans for the full
Rust range. Neither packed nor linked partial storage is counted as a
complete port of style/undo.rs.

### Checks and intermediate failures

The first parent build at 4395067477 certified both targets but
stopped at oracle/seams.py:143 with `ValueError: not enough values to
unpack (expected 1, got 0)`. The seam check extracts both reference
loops from tree/undo.lsrk to compare 65 children with the published
implementation. Moving them to portable.lsrk broke that extraction.
I stopped the superseded group run after its build, restored the
reference pair in undo.lsrk and started the group checks from a fresh
archive of 1a472fe931. The module build substitutes journal.lsrk for
the reference pair. The session assembly adds the editable heap marker
to the one transaction rewind call. The peer test bodies are unchanged.
Both reference loops run in the portable mutation check.

An early sample of journal.lsrk accepted a malformed removal header
and a stale generation. Tests now try a short loan, corrupt progress,
a mismatched generation and a successful transfer. An early sample
of session.lsrk skipped retirement or refused a maximum field value.
The new tests observe all three reference counts before and after
discard, restore the largest valid fields and reject each overflow.
They include a second exchange, a stale key and a short
heap at commit. A test loan initially used take(c) and failed LSR0105
because it borrowed an immutable slice. take_mut(c) supplies the
editable span.

The parent build then passed with 66 shared tests and 18 rejected
substitutions, including the 65-child comparison and the mutation
that rewinds instead of orphaning. The linked trace compares twelve
commit and rollback traces over zero, one, 63, 64, 65 and 129
children. Its six independent result replacements corrupt the saved
style epoch, restored limit, parent epoch, sibling index, child epoch
and restored membership. Each changed the answer or failed the run.
The final kmutate sample refused all eight changes on undo.lsrk,
portable.lsrk, session.lsrk and journal.lsrk. The untouched files
retain their original receipts. See oracle/audit.tsv.

The 1a472fe931 scan baseline used the release library from the clean
archive. The median for 2,000 calls on the 16,386-byte input was
66.436 ms for Rust, 114.151 ms for K and 62.979 ms for the Rust
control. The second Rust control varied from 44.27 to 100.93 ms,
substantially wider than on acdaf7b59b. The scanner did not change.
See oracle/samples-1a472fe931.csv for all nine samples.

The 1a472fe931 archive passed ./check.sh build with no configured
Rust tree, followed by ./check.sh with the Rust oracle restored.
The manifest of 63,230 files compared equal after both commands.
The two suites passed 172 and 29 checks on all three arms. All 413
tracked functions were entered. Both stock release suites passed,
including normally ignored cases. The check refused all 36 directed
mutants, 34 method omissions, 73 binding bypasses and the six journal
answer replacements. See evidence.json and oracle/reach.tsv.

## Six published services on aa4e82d684

I took the 1,429-line style file first, followed by 998 lines of undo
and 35 lines of state output. Counts use wc -l. All three still have
Rust work at the adapter boundary. The release overlay changes bodies
and adds argument projections only in the temporary workspace. The
pinned Exact3 source is the reference.

### Calculations, slots and immutable text

The linked table now owns a seven-word row loan plus the session,
live count and comparison flag of LaCalculationStore. The scratch
workspace exposes the private coefficient and exponent to the adapter.
A bounded CalcValue input becomes a prefix of LaCalcInstruction in K.
la_calcs_encode accepts a whole fixed record slice. The group trims
the scalar result to the original length before calling the lengths
validator and evaluator. The Rust vector backs borrowed references.
Its rows are populated by la_calcs_read after K accepts an insertion.
The incremental checkpoint calls la_calcs_pop once per rollback credit.
A direct replay also imports that same loan with la_tree_import_calc
and reads it through la_layout_tree_calc_table.

The header and the current 56-word slot cross the ABI separately
for issuance, reuse and withdrawal. A one-based link can reach
0x100000000. The removal adapter projects a header and one slot.
Separate tests cover that last index, a child at the preceding index,
a short header, an exhausted directory and restoration from the free
list. These are sparse page fixtures. They do not allocate 2^32 nodes.

The text producer reuses the incoming String allocation. A separate
page of at most 16 KiB avoids aliasing the K input and output. A first
version allocated a different destination, which would violate the
address transfer in box_children_restarts_after_a_dropped_store_reuses_the_text_address.
The final producer writes every page, even after the visible summary
is known. The original source address, tree and version participate
in the scan checkpoint. The snapshot keeps a separate page lease.
A direct case starts with a written prefix of 2^32 bytes, writes the
last three bytes and resumes the final scan. The seeded generator
continues until one million nonempty strings have crossed both page
operations. Empty inputs, invalid UTF-8 at the string boundary and
page splits inside scalars are also covered.

### Undo and the shared journal

The scratch entry takes the node owner portion of txn/owners/capture
and joins the shared journal with two member path corrections.
LaFieldSave now holds the style. A 12-word extension preserves the
journal key, source ticket and reference count. The original 16-word
hold stays in the record. One boxed record holds one K journal row.
Rust still owns the enclosing stack and provides a borrowed callback
view. Rollback checks source depth before transfer. Commit drains
provider saves in the original job phase. A repeated push to a live
record, a reused ordinal, wrong depth and a second take all fail.

After moving to page loans two of 48 library tests failed.
rollback_restoring_wide_parents_renumbers_only_one_per_charge refused
la_tree_prepare_fields and rollback_restores_admission_and_a_stale_branch_is_skipped
refused la_tree_remove_child. The absolute free-list head could exceed
the projected count of one. The field view now hides that unrelated
link. Rewinding a child restores the original count, free link and
absolute child key before returning. Both cases passed on the next run.

The dependency and keyword phases pass one level of credit to
la_ancestors_advance. K retains the pending proof and next key across
page boundaries. The published full-directory test also exercises a
67-row walk, a denied resume after identity changes, and a second
charge. Bitmap and refusal edits still require typed child and ordinal
loans from the Rust job. See NOTES.md for the remaining provider needs.

### State output and the aggregate join

The shared writer controls all 40 box and 16 text fields. K also
formats writing mode, sides, overflow, margins, simple lengths and
resolved dependencies. Unsupported values yield without advancing
the field. The adapter supplies the Debug bytes of just that field
and K completes its name and punctuation. The integrated comparison
includes i32::MIN, signed zero, nonintegral float fallback, vertical
lengths, optional line height and selected margin bits.

The parent command from layout/api was ./check.sh build with the
Rust variables unset. At aa4e82d684 the parent combined entry selected
session and provider but lacked la_tree_bind_removed and
la_tree_take_removed. Moving those operations to the end of provider
preserves the group's assembled implementation byte for byte. The
parent now stops at oracle/groups.py line 121 on the reserved
fields.lsrk sibling. The tree group cannot rename the parent's generated
preamble. The lead request is recorded in NOTES.md.

The initial random samples missed refusal of a short header, a
short calculation table, a repeated journal push and invalid style
tags. Each was exercised by a new direct case before resampling.
The first K-only build of 2569db86fb passed. I stopped its redundant
comparison during Cargo compilation and restarted from ebc3adf179
to include the final tag and cursor cases and record the correct
production filename for each moved function in the reach table.

The ebc3adf179 run passed both builds and all 181 replay cases.
The independent freestanding binding compile then reported
`owner.c:2504:97: error: unknown type name 'LaserArena'`.
The generated laser_rt.h guards the arena types in freestanding
builds with LASER_WASM_STORAGE. The standard K Wasm build had already
enabled them. Defining the same switch for each clang binding object
compiled the owner successfully. I stopped the remaining fault workers
of that failed comparison and restarted the full check with this flag.
Two new removal samples after the file move required checking that a
wrong parent cannot publish a child key, and that a saved absolute key
mismatch prevents a rewind even with a matching slot generation.

The next clean run on 26f53460ff passed 181 replay cases and the
adapter bypasses. The paid_by_use integration case then reported
`an example with no leaf links leaf code` with left 2 and right 0.
The binary exposed the Rc<dyn MeasureLeaf> drop routine through an
unconditional duplicate source view on HeldFields. JournalLeaves
already owns the source view under the saved ordinal. Removing the
redundant Rc keeps its destructor out of empty trees. The unmodified
paid_by_use test then reported 0, 9 and 56 leaf symbols in no_leaf,
seeded_leaf_storage and with_leaf respectively. Its three job symbol
counts were 80, 80 and 88. I stopped the remaining fault workers of
the failed run and restarted from a clean archive.

The first new child refusal assertion inspected word 72, in the
rewind block of the two-child fixture. That missed the early write
to the key list at word 76. The final assertion follows the actual
list offset in word 27, checks the offset and retains the original
rewind-block check.

### Final verification on fea82fd4dc

The clean run used an archive of examples/exact3/layout/api and
examples/exact3/base/snapshot with output outside the archive. The
before and after manifests of 1,157 regular files matched. The answers
matched oracle/answers.txt byte for byte. The compiler certified 3,501
of 5,604 sites on each target. All 181 main and 29 limit cases passed
on the three test arms. Native reach recorded all 414 production and
24 adapter functions. The two unmodified Rust release suites passed
112 and 67 tests with no ignored cases. The controls rejected 34 method
omissions, 86 binding bypasses, 16 corrupt replies and 36 directed
mutations. The latest random samples on all six edited production files
were rejected. See oracle/audit.tsv and REPORT.md for the ledger.

The clean comparison and the independent sweep briefly overlapped
at the transition to the parallel fault phase of the earlier
ebc3adf179 run. I paused that comparison until the independent
workers finished. The final clean comparison ran its own fault
workers and Cargo without a concurrent random sweep.

## Follow-up to the independent review of aa4e82d684

The public selector can return request 2 and the packed caller can
still wrongly return zero. The Rust method probes alone cannot catch
that mistake. The packed nan_subtree fixture compares the error number
through two real nodes as the style changes. It also distinguishes a
writing-mode refusal from invalid lengths. Changing the packed result
to zero failed this test. The separate zero-length-count selector
check catches a redundant slow request on a valid node.

For order, an equality test on the final child list missed M4. The
group may split unnecessarily and still present the same children.
The insert_limit fixture records both group heads, the last follower
and the number of ordinal writes. Its 127-child insertion failed with
the lowered threshold. The 128-child case forces the opposite branch.
The bitmap comparison now follows Rust's special append dispatch at
children.len() in addition to the standalone planner.

The initial local test used an existing group_limit name and the compiler
rejected the duplicate. The insertion case now has its own name.
An early hints check compared node flags after writing the height field.
The original returned 21. The assertion now reads the height it seeds.
The separate order sweeps exposed non-progress on corrupt permutations.
The permanent isolated cases in oracle/receipts.py stop at the first
incorrect permutation, head, write count or tail. See AUDIT-RESPONSE.md
for the original results and surviving equivalences.

A compact before-text sentinel must be interpreted in the correct
coordinate system. With a wide external list, 0xffffffff is a possible
position. In the inline measured Rust path it is the completed marker.
The new frame loan keeps absolute and relative positions separate.
It also limits each cross-language loan to the top of the stack and
space for a single new frame. Rust supplies storage for arbitrary depth.

The parent `./check.sh build` still failed on aa4e82d684 with
`AssertionError` at oracle/groups.py line 121. The reserved fields.lsrk
name conflicts with the published field module. The requested parent
change remains in NOTES.md. No parent files changed in this lane.

The separate oracle/frames.py probe linked the clean build's generated
bindings and archive. It compiled the unmodified private Rust children
module and the projection against the stock tree. It seeded each cursor
at zero, one and high out-of-range ordinals on a tree with nested
contents and visible text. The 64-bit raw path included usize::MAX
for text. The measured inline path ended at u32::MAX. All 19 traces
agreed across five successive calls, 95 steps total. This probe uses
the existing Rust text scan on both sides to isolate frame behavior.
The integrated suites use the K scan.

### Verification of the independent review changes

On 920d9be32b the K-only and full group commands both exited zero.
Both targets approved 3,530 of 5,634 sites with 2,104 residual, up
29 approvals and one residual from fea82fd4dc. The native and Wasm
release outputs were built without RUST_TREE. The archive's 1,164
file hashes were unchanged. The replay passed 198 tests and the
limits stage passed 30. The adapter suites passed 112 and 67, including
the ignored cases. The negative builds refused 35 method omissions,
89 binding bypasses and 16 changed answers. All 39 directed mutations
failed tests. The sweep verifier accepted the 139 earlier fast-stage
refusals and repeated 15 comparisons against single-test witnesses.

The original limits reporter assumed a single shared test. Adding
nan_subtree to trace.lsrk made that count stale. On 50c069c24b I
reran the limits stage in another clean archive with the main-stage
outputs. It now intersects the test names and finds trace and
nan_subtree. The two runs had byte-identical K inputs and reach
tables, with 441 of 441 entries observed. Only the overlap count
changed in evidence.json. The second archive retained all 1,166
original file hashes.
