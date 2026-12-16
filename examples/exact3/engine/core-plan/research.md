# Core-plan experiments

## Index scalar operations

The pin's geometry module is private. The harness links exact-core-plan
and includes the unchanged index source to observe private answers.
It harvests the estimate, key strings and push order from the original
membership test. The first replay checked the corresponding split and scalar cases.
The stateful replay below adds membership and rollback.
The two-module units build imports CpMeasurementToken directly. Standalone
tests and wasm join types once because target builds cannot import.
The predicate rejects negative, infinite and NaN heights while keeping
signed zero. An empty right subtree returns its parent's rounded end.

The prefix workload times alternating Rust and K queries over 16,384
prebuilt nonuniform positive and zero heights. Compare the checksum of
all f64 bits for the same deterministic sequence of 200,000 queries.
Each pair reverses arm order. Record elapsed ns including adapter calls
and process peak RSS separately. The optimized Rust and K arms share the
same loop and use rustc -Copt-level=3 and Laser --release --lean.
The experiment does not establish performance parity.

Dependency snapshots are byte copies of available production K from
engine/core, engine/core-eval, motion, num, plan, kernel/schema and scene
at Laser c1d03708, plus base 002. core-data and core-regions are absent
there. No dependency stand-in is needed by these scalar operations.
No Rust test source changes. The stock native rustdoc experiment with
flags only on the final crate failed with E0432 (no exact_scene::FieldHints).
Giving dependencies the same flags via RUSTFLAGS fixed it. The default
and native inventories include hidden items.

## Persistent index

The new stateful replay adds complete push and rollback commands for
both branches of the growing-either-end test. The private oracle includes
the pinned geometry source as Rust, which also includes sum_tree. No
generated K depends on Rust. The K join takes the unmodified UTF-8 scalar
and validation routines, initially from base 002 and now from 003. Native record imports remove the
need to concatenate declarations for the scalar library. A record argument
still cannot cross this module boundary. For the owner, join once.

Hash buckets live in spare fields of internal nodes. The leaves retain
UTF-8 spans and heights. Linked bucket entries use offsets within the tree.
The checkpoint holds one metadata preimage. Journal only overwritten nodes
of the original tree, discard appended trees on rollback and move the
published suffix down on commit. Rebuild checks finiteness before
publication. A point change checks its path to the root first. Window
traversal skips zero subtrees. Sparse segments are sorted and coalesced.
Unlike Rust, a recentering push refused for overflow discards its candidate
tree immediately. Use rollback after an armed refusal. Capacities are
u32-bounded. This trial does not establish allocator failure equivalence.

The first positive-side noise mutation survived (11/11 passed). A 9.005
candidate against 9 exercises the negative side of h - size. Adding 8.995
refused the mutation. The initial paired prefix run in baseline.initial.json used
nine measured pairs after warmup. The median elapsed K/Rust ratio was
1.73. Median process peak RSS was 4608 KiB for K and 5376 KiB for Rust.
RSS includes the runner and allocator. The Rust allocation counters in
integration cannot see allocations in the K runtime.

Stock and adapted plan each produced 457 passed, 1 failed. Both ledgers
were byte-identical. The unmodified ledger expected 81 apps and 101 plans
and both executions saw 83 and 103. The extra rows were frame and web-fixture/routes/appearance.
The apple-appearance row changed too.
The census test reports at tests/census.rs:344
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The real dependent exact-core-cost passed 25, ignored 6. Do not waive the
plan failure or claim rung 3. Other baseline probes failed as follows.

* exact-core-layout tests/turns.rs:576 reported
  `65544-byte allocations` with left 2 and right 3. turns/census.rs:311
  reported `LayoutJob::txn_set_text_style is a public call with no place in engine/core-layout/tests/turns/census.rs`.
* exact-core-link and exact-core-engine reported
  ``error[E0063]: missing field `clipboard` in initializer of `Links` ``
  in core-link tests/fixtures including products/source.expr, flex.expr,
  unread.expr and body.expr. The --lib --tests probe failed too.

## Coordinator sync at a4758abd

Refreshed direct dependency sources including core-data and core-regions
and upgraded the base snapshot from 002 to 003. These are unchanged
production K files without nested vendor trees, harnesses or the separate
plan/observe crate. The index consumes base_scalar and base_validate
directly from the new snapshot. No missing Exact3 helper stand-in. This group uses no libm calls.
Its K hash and byte-equality loops replace Rust HashMap access. The
base map requires a separate slice of slots and one contiguous text
slice. The index searches embedded bucket heads and reads key spans
from its own arena. Creating temporary map and text copies per lookup
would change ownership and cost.

## Splices, previews, work and diagnostics

Pinned test-mode Rust exposes the test-only counter. The harness now
compares word 9 on lookups, prefixes and nonempty and empty epoch
queries. Those tests observe reads across actual tree shapes. K also
counts work on writes. Some accounting differs because the K representation
co-locates tree and hash entries, journals preimages and skips full clones.
The Rust test facade still accumulates across indexes on a thread. The
test-only visit Cell in SumTree has no separate K projection.

Splices accept moved positions or lookup requests. Check every moved key
against its old slot before publishing a candidate. Reuse key spans and
compact after checkpoint retirement when dead bytes exceed live bytes.
Compaction scratch is optional. On allocation refusal the original
spans remain valid. A preview batch saves only affected paths and undoes
them in reverse before returning, including on failure. A preview handle
cannot be held across calls. Order snapshots are copies into caller
storage. Compare their actual bytes and every end, including empty keys
and multibyte text. Also compare the individual key copies and all seven
error spellings. The mounted adapter only needs the subset called by Rust.
No separate Rust map supplies K with its answers.

Initial expanded replay failed with `test_cp_preview 0 7302` and
`test_cp_measure 0 1202`. Rust accepts signed zero but canonicalizes the
stored height to positive zero here. K originally kept its sign. The
second failure compared an input-only end word to zero. Preserve the
input word in the recorded reply and explicitly compare the count. The
first compaction attempt also failed Lean certification. Splitting
copy and relocation loops restored the checked result. Residual arithmetic
and bounds checks remain live. See BLOCKERS.md for the diagnostics.


## Current evidence

The checked-in Rust oracle yields 54 scalar comparisons and 1,088
commands in 13 traces including four seeded sequences. Of those commands,
273 compare a logical read count as well as a result. The private K case
exercises protocol misuse, impossible capacity and exhausted counters.
The scalar test and all 14 stateful and private tests passed on native
-O3, ASan/UBSan and Pilot. The scalar replay also passed in Node on wasm32.
All 60 compiled source mutations lost at least one test. This is coverage
of the behaviors listed here, without exhaustive failure injection.
The stateful Lean check certified 334 of 746 sites and kept 412 residual
checks. The scalar replay certified all 98 sites. The native --owner
build passed --lean but its driver did not emit a site count.

Running build.sh with RUST_TREE unset produced the same K source and
generated Rust binding as the test build. The joined K source uses
no original Rust values. The test overlay retains the original geometry
test byte for byte. Its only source changes are the adapter in geometry,
removal of sum_tree and work, and linker setup in build.rs. The Rc
strong-count check alone is weak here because K copies key bytes. The
order, position and rollback checks also inspect actual K state.

After adding previews and projections, the second nine-pair run in
[baseline.json](baseline.json) gave a median paired time ratio of 1.89
with quartiles 1.65 and 2.11. Median elapsed time was 39.40 ms for K and
22.18 ms for Rust. Every checksum was 15449189655762315116. Peak RSS
medians remained 4608 and 5376 KiB respectively. Both runs were on the
shared machine, the second during a Cargo build. This measures a
particular lookup through an ABI. It cannot separate compiler, adapter
and contention effects or establish a memory win.

## Native imports at compiler update 2

At coordinator e1c90be60 the installed compiler pin is 378c10b8.
The older environment variable K_PIN still named dc92ac9b. Read the
installed compiler-pin and hash the executable. Record rustc --version
from the actual Rust build directory. The silent findings for this crate
were seven false alarms and no live miscompilations. Refreshed direct
K dependencies and base 004. The initial snapshots described above are
historical.

The native probe imports 90/90 frozen records into two different
consumers. Each constructs and copies each value and reads all 473
fields with distinct expected values. Its scalar handoff passed all
three K builds and its native library built with 180/180 Lean sites.
Thus native scalar API tests can use sibling imports without joining
the declarations. A shared record in a function signature, a mutable
arena argument, --owner and wasm32 still force a join. Only the
ordinary test and library paths accept the multi-file graph.

## Joining landed groups

A first runner attempt stopped with `TypeError: execute() got multiple values for argument 'records'`.
Renaming the local log parameter retained the count in evidence. The
first independent build of the landing at e1c90be60 verified the index
helper body (284 certified, 374 residual), built the library and owner
and tested the two consumers. Including the test entry changes the
record probe's certified total from 180 to 181.

## Native owner integration

The index and session archives initially both exported laser_base_scalar
and laser_base_validate. Separate archive builds do not diagnose this.
The joined runner gives each owner a symbol prefix and links all members
of the archives. The default check now installs both adapters only in a
scratch copy. The session adapter routes launch checks, mounted selection,
clock advance, sampling, sub-arena operations and the geometry predicate
to K. The host holds the generated wrapper and projects accepted clock
values into the remaining Rust graph. See session/research.md.

## Additional index mutation pass

Run `kmutate index/units.lsrk --root . --max 4 --run 'python3 -B oracle/replay_index.py'`
and repeat with every other source under index. Four faults per file
sample the generator's default seed. See oracle/index-faults.tsv. This
is a sample of the mutation space. The initial 36 mutations of the nine
helpers had six survivors. The scalar clamp survived because the first
fast runner left out scalar replay. The other five covered an invalid
preview position, a read at the key count, an uncounted zero-height
push, growing the undo log while disarmed and retaining an unpublished
tree on overflow. Added direct checks and re-ran the six affected files.
The runner now uses the actual owner initializers and send body and
checks the initial state against the private constructors. The owner
file also refused its four faults. All 40 sampled faults were refused
on the last runs. The first preview mutation from `p>0` to `p>=0`
kept allocating after p reached zero. Stopped both native mutant
processes. A per-process CPU limit now contains runaway copies. The
runner counts a nonzero exit as refusal, including traps or resource
limits. The manual mutations in the default check require failed test
counts as well.

## Session and aggregate coverage

At ff3c572c6 the two lead owners have ten partial files. Their combined
build includes the imported core-eval instruction reader for numeric
actions. It selects the original function and its three constants in
scratch. All 311 vendored K files matched their published sources,
including the base 004 snapshot. See [session/research.md](session/research.md)
for the local Constraints conversion and the limits on supported actions.
The second unmodified integration run installed clock, mount, sampling,
sub-arena and geometry paths alongside the index. Both complete suites
had the same outcomes as the original runs, including the census failure.
Later adapters also route the action id and arity decision and modal
bounds proposal. The root evidence records the exact commands.

The second combined process had loaded the older join recipe before
numeric action development. Its final step read the newer source and
failed to build the helper library and both owners with these errors.

```
[LSR0102] unknown K function `ce_instruction`
[LSR0102] unknown identifier `CE_BAD`
```

The committed recipe joins the actual vendor reader and its three
constants. A fresh `./check.sh joined` passed all seven build, import,
verification and link steps with 445 certified and 477 residual sites
in the joined helpers. Keep the source fixed for the whole combined
run. A diff check of the dependency refresh reported a trailing blank
line in each of plan/semantics/base.lsrk, topology.lsrk and
validate.lsrk. They match their upstream files byte for byte.

## First group landing at 95645d51d

The ledger now uses physical input lines. The 115 files all have a
trailing newline, giving 57,398 lines instead of the brief's 57,513
split fields. This changes no assignment. Coverage includes the
partial implementation rows of the six additional writers, with
their own conservative evidence levels. Display published its
interface only. Bytecode and session use the same wire decoder.
Clocks and native use the original math, num and UTF-8 sources.
All 320 K files in the lead vendor snapshot were compared byte for
byte. Removed the upstream-deleted ordinals and omitted diagnostic
reproducers. No conversion corresponding to Constraints::from_points
has landed.

Before the incremental preview work the nine-directory graph passed
all seven stages with 742 certified and 585 residual helper sites.
The clocks standalone check did not include two dependencies. See
LEAD-NOTES.md for the exact error and requested correction.

The standalone catalogue check passed 1/1 on 28 vectors. Bytecode
passed 8/8 on 74 and refused both mutations. Links passed 8/8 on
85 and refused two mutations. Sites passed 1/1 on 113 and refused
one mutation. No display test or K file had landed. Native's default
check built the K archive then failed before replay.

```
error: the generated executable for the input file "$PORT/oracle/words.rs" conflicts with the existing directory "words"
error: aborting due to 1 previous error
```

The separate native `./check.sh slice` passed 16/16 on 113 vectors,
refused seven mutations and verified with 203 approved sites and 38
residuals. As a separate diagnostic, building the unmodified
native/oracle/words.rs against the full stock exact-core-plan rlib with
rustc --edition=2024 and a distinct output name scan_words produced
the identical 113 rows. The default command remains red. No writer's
check or coverage was edited and the native claim remains at rung 1.

## Interleaved index previews

The earlier batch-only preview wrote the live sums and restored
ancestors in reverse. The new preview keeps an independent sparse
tree for each reader. An edit follows at most 30 edges. It reserves a
missing path before linking it and returns status 6 on refusal.
No-op updates allocate nothing. The committed nodes stay read-only.
The K caller must discard all preview storage before mutating its tree.
There is no host protocol to keep an arbitrary number of preview loans
across sends.

The pinned Rust harness produced 1,102 operations over 14 traces.
It compared 290 logical work deltas and 308 tree visit deltas. One
trace simultaneously retained two previews, changed them in alternation
and checked both totals and the source after every edit. A 64-byte
arena in the private case refused a partially allocated path, kept the
previous total and accepted a retry. The stateful replay passed 15/15
with 410 certified sites and 430 residual checks. All six preview and
visit mutations failed. Four additional kmutate changes in each of
the five modified production files were refused, with no timeout.

The first combined frame interpreter passed native, sanitizer and Pilot
but verification rejected its loop cutpoint. Generating a separate
straight-line K trace for the two live loans keeps verification and
the original frame interpreter independent.

## Modal adapter integration

A fourth run with the new index and the six-arena session attempted
to pass the owner as an extra argument to install. The test build
caught a caller inside state_work_tests.rs. The diagnostic was

```
error[E0061]: this function takes 5 arguments but 4 arguments were supplied
    --> engine/core-plan/src/state_work_tests.rs:538:13
 538 |             install::<true, { u32::MAX }>(state, &mut s.mounted, journal, prepared);
```

The corrected overlay retains the four-argument signature and lets
the mounted state share the existing host handle. The K session is
still the sole writer. The last Rust handle drops the generated
session. All test sources in the scratch overlay remain unchanged.

## Committed copies and limits

The K copy preserves relative links, offsets and tree shape. Key bytes
are independent of the source. Rust shares some of those bytes through
Rc. The K logical charge counts both Entries trees, Positions and the
base row slice. Prefix and suffix growth buffers are ordinary vectors
in Rust. An armed source is refused because its journal has its own
undo lifetime. The K host does not export two-owner loans.

The replay has 1,147 operations across 15 traces including copies of an
empty index, a measured row, both growing ends and a committed splice.
After cloning it edits the destination and verifies the source's old
bits. The private test forces partial allocation failures in each
destination arena. Verification certified 436 sites with 445 residual.
All 16 tests passed on all arms. The five copy mutations failed replay.
Two sampled changes to the allocation bound survived. Factoring the
span check out of allocation made the exact u32 limit and one past it
testable. Both formerly surviving mutations now fail the private case.

## Ten-group integration at d45a2a5d3

Paint supplied the first complete file claim, paint_field.rs. Display
added tier2 code and bytecode and links supplied more fragments. The
lead join includes these fragments even where the group's check still
selects an earlier subset. It projects the bytecode reader and fit
check from the current plan sources, layout data from plan/code,
decimal reading and padded formatting from base/004. The 328 K files
in vendor match their upstream copies byte for byte. No upstream core
Constraints conversion has appeared. All seven joined stages passed.
Lean approved 1,330 sites and left 1,392 runtime checks. No shared
type requests changed since the previous sync.

The four-arena session overlay passed the dependent phases suite
(4 passed, 1 ignored). The retained bytes were 154,008 for one row,
81,682,092 for 10,000 and 8,153 per additional row. The focused
install_after_commit_allocates_nothing test passed 1/1. Harvesting the
session vectors through the adapted crate reproduced the same 724
operations and SHA-256 d6b43aa1079ac7e073103626d9075ba93731a70c4e051a24ed5e0cd84b73fc15.
The new kmutate samples refused all four storage changes and all 16
changes across the four repacked session sources. No timeouts.

## Armed copies

The new same-source copy call preserves the saved metadata, the
current and retired trees, accumulated UTF-8 buffers and every undo
entry. It leaves both state records unpublished and all destination
lengths zero on a short allocation. One u64 accounts for the logical
Rust journal charge. Tree growth saves the two old tree arrays,
replacement saves the previous membership and tree, and splice and
resize note the whole preceding index. Simple row preimages carry
no clone charge. This allows a physically different representation
to report the pinned work on the measured paths.

The replay compares clone charge, positions, total, length, epoch and
generation across rollbacks of copies while the original stays armed.
It also disarms an edited source and copies the committed result.
17/17 passed on three arms over 1,191 operations in 16 traces plus
the private checks. Verification certified 464 sites, retaining 466.
The seven new mutations and the two adjusted seeds all failed replay.
The previous commit mutation named an outdated source prefix and was
retargeted to the inserted journal accounting field. Cross-owner host
loans, cumulative visits and allocation parity remain open.

### Same-length key collisions

The next kmutate sample removed the byte comparison after checking
hash and length. The original traces accepted that change. A seeded
search produced 300f3c06c656 and 2957ab39b58d, both 12 bytes with
FNV-1a hash 947226146. The new trace exercises both positions, distinct
measurements, removal, prepend, duplicate refusal and a missing anchor
whose key collides with a survivor. Capturing at offset zero originally
returned no row and left the anchor mutation alive. Offset two selects
row zero, which the Rust harness now asserts. The lookup and retarget
mutants both fail, each with 17/18 passing tests. The unmutated run
passed 18/18, covering 1,223 operations across 17 traces plus one
private test. There were 465 certified sites and 466 residual checks.

## Fifth combined run, frozen at d45a2a5d3 plus the lead join

The snapshot predates the armed copies and arithmetic extension.
The index replay passed 16/16 and all 71 seeded mutants failed. Session
passed 26/26 and caught 43 mutations. The stock and adapted plan suites
each passed 457 and failed the same census. Both cost runs passed 25
with six ignored. Stock retained 149,600 bytes for one row, 81,677,684
for 10,000 and 8,153 per additional row. The four-arena overlay retained
154,008, 81,682,092 and 8,153 respectively. Adapted public session calls
matched 724/724. Both census outputs again had the same digest.

Catalogue passed 1/1 on 28, bytecode 8/8 on 74 with two mutations,
paint 11/11 on 166 with three, display 1/1 on 292 with one, and sites
1/1 on 113 with one. Clocks and native failed as at 95645d51d.
Links now fails with 16 Rust errors, including the following.

```
error[E0425]: cannot find value `Str` in this scope
  --> $PORT/links/oracle/public.rs:65:26
error[E0425]: cannot find value `Float` in this scope
  --> $PORT/links/oracle/public.rs:66:24
error[E0425]: cannot find value `Int` in this scope
  --> $PORT/links/oracle/public.rs:66:51
```

LEAD-NOTES.md requests all three --externs and a column replay.
The previous 85-vector links check passed before the harness change.
The combined command stayed red. All seven joined stages passed, with
1,330/2,722 certified helper sites and 181/181 import sites.

### Malformed splices and partial estimate spreads

Two mutants accepted an invalid splice, one by failing to reject
reversed bounds and one by accepting extra key bytes. Another spread
a delta to the end of the index even when the caller requested an
interior band. The new private case checks malformed ranges, unpaired
offsets, unused bytes and unchanged storage. The public trace applies
a partial adjustment with a measured interior row, an all-measured
band and a range beyond the end, checking the original Rust index
afterward. These cases and the collision trace close all four gaps in
the latest index sample. All 20 changes across the five modified
files were refused. The cumulative sample has 40 refusals. The four
new manual changes each failed exactly one replay. The full 1,293
operations passed 19/19 with 477 certified and 468 residual sites.
The enlarged helper graph passed all seven stages with 1,487 certified
and 1,657 residual checks. The adapted phases test also passed 4/4
active cases with the same retained byte counts as the fifth run.

## Joined group manifests at 57ddbe47c

Bytecode, display and links now list their dependencies in join.txt.
The old lead projections would duplicate 34 names. Removed the
overlap and checked every function, record, sum and constant name
for collisions before invoking the compiler. This also catches
duplicate constants which can silently select a later definition.
The graph now uses the same provider projections as the group
checks. All seven joined stages passed. Lean certified 2,392 of
5,016 sites and left 2,624 checked. The native import graph certified
181/181 and passed 1/1. Neither a link nor a successful group replay
establishes runtime coverage for the entire graph.

The ledger accepts space-separated and semicolon-separated group
paths and validates each file. The 332 production vendor files match
their upstream copies, including the numbered base snapshots.

## Group evidence and diagnostics

The lead checks run from a frozen copy while group merges continue.
The combined runner now removes a previous evidence file only inside
that disposable copy before launching its producer. A missing file,
unparseable JSON, the wrong kind of rungs or an empty result fails
that step and lets later groups and the joined build proceed. Four
negative scratch commands and a positive command producing one replay
passed 5/5 handling checks. Logs now go directly to the printed scratch
directory so the current group can be diagnosed before the full suite
finishes.

The new session traces and their limits are recorded in
[session/research.md](session/research.md). A repeated four-change
queue sample rejected the missing end-of-row check after adding a
private call exactly at and past the end of the frame.

## Modules and joined providers at 9a723f226

Compiler 2f0700f0 now supports passing and returning all 90 shared
integer records. The three-module test passes each through an imported
sibling function, checks every field and repeats the test in wasm32.
Both builds certified all 181 sites. The native three-arm test and Node
both passed. Record-only files now check. With the new import recipe,
the 54 scalar index vectors passed native and Node with 98/98 sites.
The portable session projection imported two siblings and replayed
66 launch and bounds cases in Node with 284/284 sites. Standalone
native owners and mutable arena loans still force a join. Even unused
arena declarations prevented a wasm32 sibling build. Removing the
unused arena helper in scratch let both value signatures pass in Node.
The reduced examples are in BLOCKERS.md.

The sites and native projections both supply SC_NONE and sc_flag.
The join requires identical declarations and selects one copy.
The changed display and links manifests rely on the lead for layout,
radix and the decimal reader. After restoring those from the unchanged
providers, all nine stages passed. Lean certified 4,206 of 8,408 sites.
The library, CpSizeIndex, CpSession and whole-archive link succeeded.
All 347 vendored K files matched their sources.

The compiler changed during a combined run on the earlier snapshot.
I stopped its coordinator and bytecode driver and kept the completed
index and catalogue logs. The new combined run uses the changed
compiler, manifests, record exchange and sparse slot tests throughout.
The index portion of the interrupted run had 457 plan passes and
one census failure on each side and 25 cost passes with six ignored
on each side. The two candidate censuses were identical. The older
adapter matched all 775 operations. The later mounted session
experiments are in session/research.md.

## Indexed replacement and splice charges

Op 42 accepts an arbitrary enumeration of a unique key-to-position
map. K validates every byte end and the permutation, allocates a
temporary inverse, then builds new generations and a canonical position
table in target order. It retains the private key bytes in enumeration
order. Ordinary replacement shares the builder and needs no inverse
allocation. The Rust caller uses replace_keys_indexed directly. The
private tests cover invalid permutations and duplicate keys outside the
Rust contract. The traces include empty and multibyte keys, signed zero
height, preserved measurements and generations, end edits, rollback
and a nonfinite total. A new ordered comparison after reordering
verifies the second same-order check in Rust's non-indexed method.

The first run passed 20/22. Both new traces failed on the work field
of step 2. SumTree::new reads the root to check its total. Accounting
for that read exposed two later differences, again 20/22. The
front-buffer survivor in indexed step 30 lives in an ordinary Vec.
Splice step 76 compacted K's byte pool, an extra physical copy outside
the Rust observer. The K work projection now counts the central row
slice and the two retained order slices, the surviving middle rows,
the new tree and its total, and the checkpoint copy when armed.
K still pays for byte compaction. Timings and peak memory must include
that cost. The logical count cannot stand in for either measurement.
Refused splices can stop at different internal steps in each language.

The expanded Rust harvest yielded 1,433 operations in 20 traces.
Native, ASan/UBSan and Pilot agreed on 22/22 including both private
tests. Lean certified 496 of 985 sites. The standalone release owner
built. The before/after inputs include both orderings of a three-key
replacement and a suffix survivor. The full combined run started
before op 42 and uses the prior 1,293-operation index.

Nine deliberate faults were rejected by the 22-test index suite.
Changing the map order, pair count, duplicate-position test, stride,
root charge, end-buffer charge, second comparison, slice charge and
armed clone charge each lost at least one test. All nine mutated
sources compiled. The missing duplicate check trapped on the malformed
map and the three arms agreed on refusal. The other eight failed
value or status comparisons.

## Group handoff at aa1a78cb3

The last pre-merge build passed all nine stages with inherited change
times in the ten-group graph. The provider arrangement changed again
when the two consumers of the schema both dropped SC_NONE and sc_flag.
The lead selects them from the immutable common schema. The display and
links manifests now include all four missing files. I removed the lead
projections of those files and checked the joined declaration inventory.
There are 91 source fragments before the separate owner builds.

The previous aggregate copied the group ledgers to keep every Rust path
visible. The new text of WORKAROUNDS R6 explicitly covers split groups.
The root CSV now belongs to the lead index harness. The other writers,
including session, retain their own tables. The independent inventory
has only path, line count and kind. It keeps the join usable without a
Rust checkout. The ledger tool verifies the inventory against Rust and
materializes the 115-file view on stdout. It reproduced all 115 rows of
the updated aggregate exactly, including the 77 untouched paths. No
writer's claim was promoted by this change.

Of the new vendor files, 14 core, 14 plan and five scene snapshots
changed or arrived. All 361 K files compare byte for byte with their
sources, using base snapshots 004 and 005 where specified.

All nine joined stages passed at aa1a78cb3 with the sparse write sites.
The unmodified group manifests and lead providers produced 4,598 Lean
approvals and 4,483 residuals, plus 181/181 on both import targets.
The independent mounted overlay on the preceding manifests matched
1,174 stock calls, including the 98 reads through the new site table.

## Counting lead replays

The index trace descriptor still reported one private test after the
indexed-transfer refusal case brought the count to two. The actual
three-arm result was 22/22. Both lead runners now compare the observed
test total and passes with the number of Rust traces plus the private
test declarations, and require the verifier's Lean result. The replay
command writes separately labeled evidence to avoid overwriting the
full run during a long mutation pass.

## Refused splice and replacement work

The stock probe records logical entries on duplicate keys and on
overflow. A replacement creating a two-leaf tree from one leaf costs
eight entries when the total overflows. Keeping the same tree size
with an armed snapshot costs 26 here. That includes the refill of
the original rows and internal sums. K can discard its own candidate
but must expose the same count. A failed duplicate only visits the
prefix and previously reused middle rows. An ordered duplicate never
reaches the indexed replacement's second prefix scan.

The first overflow anchor experiment at zero offset observed no anchor.
With a one-point surviving measurement and offset 0.5, the old row 0
anchor retargets to row 1 before the extent check. The new prefix is 1
and the within value is −0.5. The old membership stays live. The first
native adapter returned the error before copying the six updated anchor
words. Now it copies them on either result. The first native probe
indexed non-trace lines and panicked. Filtering by trace first and
using the same central splice made both native cases match. The
21 Rust traces carry 1,500 operations. All 23 tests passed, with
487/1,007 Lean approvals. See replay-evidence.json.

The batch command overlay matched all 1,281 operations on the mounted
session. K selected all ten predicate drains and seven named or whole
drains. The previous checkpoint with only the dialog and reset additions
matched 1,211, with six target requests and six router comparisons.
The earlier 1,059-operation snapshot finished all 87 mutation checks
and detected every one. These counts refer to separate builds.

## Refused edits and end buffers

Rust flattens the end buffers after validating the splice range or the
resize dimensions. A repeated key or overflowing extent can leave both
ends empty even though the ordered keys survive. The old K version left
the ends live. The new trace checks both pop results, rollback and the
early invalid-estimate exit. Word 9 counts the resize root read and
whole checkpoint entries on success. A UTF-8 beta before a repeated
tail key also checks the paired end offsets used for diagnostic text.

All 1,541 operations in 22 traces plus two private tests passed under
the three runners. Lean checked 488/1,010 sites. The native wrapper
replayed 51 membership operations and two anchor overflow observations.
The four targeted changes to duplicate flattening, resize flattening,
the root read and the checkpoint charge each caused a test failure.

## Native height preview lifetime

The original op 27 borrowed a complete edit list for one answer. A
native HeightPreview can now keep a separate sparse overlay across
calls. One K pool holds all the preview headers and paths. The slot in
the token's low word identifies a header. A reserved marker
distinguishes a header from a branch, even if a leaf's height bits
coincide with a token. Generation exhaustion refuses a new handle.
The host entry point prevents mutation while any preview is live.

Reservation walks the free list without overwriting its links, then
extends the arena if needed. Refusal restores the free head and drops
any extension. Publication links the complete path only after all
slots are available. Closing a loan walks its edited nodes with a
bounded stack and returns them to the free list. The pool retains its
peak capacity for reuse until the owner closes.

The four-slot test forces two headers to compete for a three-node
path. It checks the failed edit, releases one loan, retries the other
and reuses the slots. It checks a stale generation, a duplicate close
and the mutation guard. The Rust harness sends all twelve interleaved
edits from parallel_previews through generated bindings. It compares
both totals, the unchanged source and entry deltas after every edit,
then drops both borrows and reopens a loan. The focused run passed
25/25 with 543/1,087 Lean approvals.

## Work for measurement and estimate updates

The height and epoch arrays have separate read observers in Rust.
The K tree stores both in one node. Its accounting now distinguishes
height-only or epoch-only updates from updates to both arrays. The
first read for a measurement checks the token. Equal height bits add
a measured-epoch check. On a write the old row is read again even
when there is no undo journal. End rows use ordinary vectors outside
the observer. The keyed methods charge the lookup before validating
a height, even for an unknown key.

For an estimate spread the first pass tests every row in the clipped
range. The second pass reads only unmeasured heights and their undo
values. In the new overflow case the first and last estimates start
at zero, with the middle row measured at half the maximum finite
double. The first estimate takes its half successfully. Applying the
other half fails at the root. The test sees the first change, 16
logical entries and a rollback to the original tree.

On the emitted native bindings 283 measurement and geometry calls
and 126 membership calls matched Rust. They include shared keys and
order, gap and padding, keyed tokens, measurements, denoising,
padded fit, windows and estimate spreading. The 12 interleaved
preview edits and both refused replacements also passed. All ten
targeted preview mutations were detected on the preceding build.

## Extent refusal after end growth

One row at the largest finite double has a one-leaf tree. Appending
another item first grows to four leaves with head one, then fails the
extent test. Rust keeps the four-leaf tree and reads 16 logical entries.
A second refused push needs only two sibling reads. Operation 19 with
one eighth of the largest finite f32 switches from true to false.
Rollback restores the one-leaf tree and the original answer.

The old K implementation discarded the entire working state on
refusal. It now keeps the recentred tree on extent failure. Blocked
capacity and invalid input still leave that state unpublished. K also
retains the work owed by undo records at the depth where each was
created. This reproduces the observer even though K can restore its
preimages without walking the Rust sum and epoch arrays. Undoing the
final pop and push in the new trace costs 21 entries.

The direct replay passed 29/29 with 560/1,149 Lean approvals. The
native membership count rose to 187. The earlier measurement build
caught seven new work mutations and the more specific splice seed.

## Visit lifetime and rebuild counters

The original tree owns its test-only visit count. Recording the count
at arm time loses subsequent reads on in-place rollback. K freezes the
old count on the first saved tree or whole snapshot. It also distinguishes
a same-capacity splice from creation of a fresh tree. Only accepted
membership replacements increment rebuilds. The additional trace
checks retained counts after two splices, a growth followed by an
ordered rebuild, a committed resize and an indexed replacement.
The replay now checks these observations in every full inspection.
All 30 tests passed with 565/1,161 sites approved. All eleven targeted
end, rollback and visit mutations caused failures.

The mounted overlay through the end-growth changes matched the 1,281
stock session observations. The dependent phases suite passed four
and ignored one. It held 153,952 bytes for one row, 81,682,036 for
10,000 rows and 8,153 per added row. Expressions passed 4/4.

## Paint build artifacts in the combined run

The paint group at 9a723f226 passed its native and wasm32 replays.
Both adapted packages stopped before tests with missing paint_ffi.rs
at engine/core-plan/src/lib.rs:470:52. The shared target contained the
earlier clocks.rs. Repeating the adapted census with its own clean
Cargo target produced a separate E0432 at paint_field.rs:41.
The host build script also imports this field file. The 9a723f226
adapter put its bindings only in the library. The aa1a78cb3 adapter
includes them in both places. The lead has asked for isolated targets
in LEAD-NOTES.md.

The combined runner now rewrites absolute scratch and source prefixes
even inside nested compiler diagnostics. The pruned proof still has
both paint errors and the same exit codes. Five synthetic evidence
cases passed, including rejection of missing or malformed proof data.

The isolated aa1a78cb3 paint overlay now builds and the adapted census
candidate is identical to stock. The 9a723f226 combined links suite
passed 142/142 with 877 vectors. The stock and adapted plan suites
each passed 457 and failed the census with the same candidate. Both
cost suites passed 25 and ignored six.

The session resource views use declaration search and a second K
decision on pending values. See session/research.md for the retained
value and stand-in cases and the remaining host equality boundary.

## Merge at f871cbfb9

Both standalone groups now include SC_NONE and sc_flag. The lead
removes an optional projection only when its whole declaration agrees
with the canonical definition. For each of sites and native the join
accepted absent declarations and rejected a different constant,
a different function body and a repeated constant. All eight probes
passed. The ten-group join has 91 fragments and two native owners.
All 393 K dependencies compare byte for byte with their providers.
This refresh removes the obsolete core-eval trig file. The compiler
pin and the compiler bulletin are unchanged.

The first focused session replay returned 101 in Cargo after a lock
wait on the target used by display. The harness truncated the
diagnostic to the opening compiler-artifact lines and the final
build-finished success false. Retrying under a separate stock target.

All nine joined stages passed at f871cbfb9 including both native
owners and the forced full link. The combined source has 4,745
approvals in 9,408 sites. Display under 9a723f226 passed 114/114
on native and wasm32. Its adapted exact-engine-origin passed 176
with two ignored. Both doctest targets failed with E0463 for missing
exact_core_data, exact_core_regions, exact_core_engine, exact_core_plan,
exact_origin_state and exact_core_fetch. A stock session compile used
the same target after the display cargo test released the build lock.
The combined runner now scopes Cargo targets by combined work directory
and group. Session failures also retain the full failed command output.

The older display run detected 497 of 503 mutations. Five had
explanations and the sixth was blocks.lsrk:47, and changed to or.
The newer display sample records this change as refused. All 535
observations matched 206 distinct scopes. Sites passed one test over
113 vectors and detected one mutation. Native passed 16 tests over
113 vectors and detected seven mutations. The old combined session
step failed at the same stock cargo build with exit 101. The fresh
isolated stock retry passed 61/61, and Node passed 81 vectors.

The combined command over the 9a723f226 groups has finished. The
final nine-stage join passed with 4,206 of 8,408 sites certified in
the shared code. The run exited 1. The index refused 84/84 seeded
changes, bytecode 33/33, clocks 12/12, paint 15/15, links 44/44,
sites 1/1 and native 7/7. The old runner used the truth value of
a batch refusal count. For display it incorrectly reported 4/4.
Reaggregating the eight groups' original records preserved the other
seven counts and yielded 500 of 506 for display, including three
manual seeds. The evidence now retains the entire survivor list and
the group's failed comparison. Six malformed count probes failed as
expected. The corrected aggregation leaves the failed exits intact.

## Independent error display

The Rust error can outlive its index. Exporting the K formatter as
a free function avoids manufacturing a session to render one. The
native probe presents nine stock messages through a dyn Error and
checks the result byte for byte, including the empty duplicate key
and a repeated multibyte key with NULs. Each short buffer retained
all its sentinels. Four private cases and 27 traces passed on all
three arms, with 1,947 operations and 572 approvals in 1,168 sites.
The five error mutations altered exact-fit behavior, short capacity,
UTF-8 rejection, a suffix byte and the key variant. All were caught.

## Mounted page and mutation views

The manual overlay first failed on the tuple insertion marker described
in session/research.md. The next scratch build used the same default
symbol prefix for both K libraries and rust-lld rejected duplicate
laser_base_scalar and laser_base_validate. Rebuilding the session
with the standard combined runner's cps_ prefix fixed that link.
All 1,774 operations matched, including all 48 five-bit failure inputs
and their answers. The original visible page failure test passed
1/1, expressions 4/4 and phases four with one ignored. The live byte
totals were 153,860 and 81,682,036 at one and ten thousand rows.
The joined-only command then passed 9/9 with 4,747 approvals in
9,418 sites. The repeated repository gate passed 22/22 budget
tests, issue checks and 1,707 references across 271 LLP documents.

## Anchor resolver calls and root reads

The adapter previously resolved an existing reading row before op 32
validated the viewport. An invalid viewport could therefore run a
callback with side effects. K now answers the preflight and supplies
the observed request bit in word 8. The stock probe counts actual
closure invocations, including a callback returning no survivor. It
also records work on refused inputs, a zero viewport, missing anchors,
followed ends and a moved row. The new trace contributes 112 operations
including launch. All 32 cases passed over 2,059 operations. The
native probe checked 394 measurement and geometry calls including
111 in the new trace, with status, resolver counts and logical reads.

## Named pins at the window boundary

All eight targeted anchor changes were detected. In a related case
the native wrapper used to look up both window pins before asking
whether the viewport was valid. The new owner entry borrows two
names and presence bits. K checks geometry first and owns lookup,
positive ranges, coalescing and segment publication. Rust retains the
returned ranges as its public Window. The new trace covers empty and
missing keys, NULs, equal pins, distinct Unicode strings, zero-height
leaves, an empty collection, all-zero rows, unequal overscan leads,
a negative viewport and a NaN offset. A private test also rejects
malformed UTF-8 or tags without changing the last segment list.
The expanded 2,171 operations pass 34/34 with 615 approvals in
1,229 sites. Native now matches 505 measurement and geometry calls.

The seven pin mutations and both re-anchored counter seeds were
detected. The live completion projection now delegates deadline
selection to the current clocks functions. See session/research.md
for the keyed phase and the remaining data-book boundary.

## Mounted clocks

The first completion overlay compared all 1,824 calls and passed the
three original timers tests, four expressions tests and four cost phase
tests with one ignored. The subsequent overlay also replaces timer
initialization, gate stepping, publication, firing and completion with
the clocks group's own adapter. It passed the same 1,824 calls and
three timer tests. Both use the original test modules. Session and
clocks share one set of timer functions and one stored change key.
Rust retains the slot buffer, evaluates expressions and executes
actions outside the numeric subset.

## Session site lookup

The session reuses cr_handler from the unchanged core-regions vendor.
One declaration serves both the standalone replay and the combined
graph. The joined helpers certified 4,790 of 9,507 sites. All nine
joined steps passed. The mounted adapter reproduced all 1,907 stock
calls and passed the unmodified regions (34), events (3), expressions
(4) and timer (3) suites. Four phase checks passed with one ignored.
The one-row fixture held 153,952 bytes. The 10,000-row fixture held
81,682,036. The public queries now select nodes and roles in K. The
underlying maps, occurrence contexts and evaluator still need work.

## Static site provider and generation numbers

The regions adapter can run independently from the session owner.
Compile the vendored mounted.lsrk and its unchanged prerequisites
with the cpr_ prefix. Lean approved 70 of 96 sites. Compile the
resulting Rust source as a 2021 binding with the archive bundled
in the rlib. This avoids gen in Rust 2024 owner bindings. The original
regions crate forbids unsafe code, so its upstream compiler wrapper
presents that rlib as an external crate. Apply it only to the overlay.
The adapter in the disposable tree keeps the original argument lowering
and narrows the argument cursor with try_from. The upstream K table
now handles registration, lookups with generations, control ids and
argument requests. The overlay matched 1,907/1,907 calls including
all 80 mounted site, role and handler reads. No additional Rust path
is claimed for an upstream dependency.

## Compiler 9d7587d8 and display audit

At 2cd2451f3 the display ledger reports three partial sources at rung
1. The audit response describes a corrected shared range capacity
and parent presence in caption queries. Keep the group's ledger as
the sole claim. The motion vendor reorganized 39 files. All 419
vendored K files and both regions adapter files match upstream.

The compiler pin changed during the f871cbfb9 check. The index stage
reported 131 rejected mutations and both Rust runs matched on the
single census failure and on all cost tests. These results cross
compiler versions. I stopped the outer check after the index stage.
The replacement graph at 2cd2451f3 passed all ten steps on 9d7587d8.
The extra step builds the regions provider with its own prefix.
The import experiment kept 181/181 sites on each target, the helper
graph certified 4,800/9,524 and the regions library certified 70/96.
The new owner binding calls its parameters laser_arg_0 and so on.
The minimal gen example now compiles.

Local arenas are available in freestanding wasm32. The complete owner
traces compile to standalone modules with no imports and run in Node.
The index passed 34/34 and the session 181/181. Both builds kept the
same approval counts as the native traces, 615/1,229 and 1,344/2,037.
Each entry runs from the real field initializers to the end of one
stateful trace. Persistent native host handles have no wasm32 target.

At 3b5476346 the display group restored its three rung 2 claims with
the audit response and a fresh adapter comparison. The aggregate
has 26 complete sources, 11 partial sources and one replayed test,
covering files with 17,404 physical Rust lines. No path is claimed
twice. The additional core geometry and plan collection sources
bring the dependency snapshot to 423 K files. All match upstream,
as do the two mounted regions adapter files. The full combined run
already started from 5f310b60b uses the preceding dependency set.

## Canonical encoding through owner operations 58 and 59

The unmodified and adapted sessions matched across 2,217 operations.
Calls to canonical_encode send clocks and slot facts to K, then
return to K for the stored modal frames and timer deadlines. The
session notes document the boundaries of each loan. Both native and
wasm32 passed 187/187 and certified 1,428/2,148 sites. The narrower
portable projection passed all 199 operations. At 3b5476346 the parent
accepted the updated paint harness and the common text helpers. All ten
joined steps passed and Lean certified 4,844/9,595 helper sites.

Op 60 encodes active tab, optional epoch, stacks, URLs and fragments.
A K hash table maps each distinct visit to its first ordinal. A second
view returns the original ids by ordinal for the caller's map. The
session harness compared 2,356 calls through the overlay and matched
both the byte stream and all map entries. Routes passed 5/5 and state
passed 2/2. Session replay passed 189/189 on both targets and Lean
certified 1,495/2,241 sites. The previous joined evidence covers the
snapshot through op 59.

Ops 61 and 62 move the canonical scene walk into CpSession. The host
provides borrowed reader rows, ids and text. K retains the traversal
stack, chooses each request and encodes the node. The extra 25 visits
used 50 additional site queries in the encoder and the test harness.
The adapter matched 2,395/2,395 operations. Native and wasm32 passed
193/193. All ten joined steps passed with 4,909/9,704 helper sites
certified, including the previous routing change.

Op 63 serializes resource and mutation cells. The mounted graph
supplies Value bytes and page flags. K emits the data presence marker,
counts, selected cache contents, resource state and mutation flags.
The exact-core-data book still supplies its internal history and
ticket map. The overlay matched 2,748 operations. All 194 session cases
passed on both targets and all ten new seeds were detected. Lean
approved 1,613/2,404 trace sites and 4,943/9,764 joined helper sites.
All ten joined stages passed.

The longer combined run from 5f310b60b used compiler 9d7587d8 and
disabled debug symbols in Cargo dev and test profiles. Both plan
runs passed 457 and failed the census with the same candidate hash.
Both cost runs passed 25 and ignored six. The one-row measurements
were 149,508 bytes stock and 153,660 bytes adapted. The 10,000-row
measurements were 81,677,684 and 81,681,948 bytes respectively.

Op 64 implements the component use chain in K with the existing
cr_next and plan_utf8. The mounted adapter and the reference agree
on 2,764 operations. The 14 component queries include three from
failure_read_target. The overlay passed routes 5/5, state 2/2 and
regions 34/34. See session/research.md for the E0609 harness fix.

## Base 006

The lead moved its mixed 004 and 005 directory to vendor/base
and ran the published refresh.py with the 006 snapshot. It copied
18 dependencies and verified 27 files on the next pass. The library
and both owners now link with the new Unicode page classification
for base_whitespace. The unmodified index and session harvests
reproduced the checked-in inputs and outputs. The joined check passed
all ten stages with 4,971/9,828 approved helper sites. Both targets
passed 34/34 index and 197/197 session tests. The standalone projection
now covers 205 launches and modal queries.

All 21 group K copies matched at least one published snapshot.
Ten are older than 006, listed by writer in LEAD-NOTES.md. A scratch
copy with an appended newline was refused. The complete runner now
copies the published snapshots into the same relative position
beside engine/core-plan so group checks can resolve them there.

## Visible resource and mutation failures

The op 65 mounted adapter reproduced all 21 observed reads across
three failed requests and all 2,800 operations. The linked route,
state and regions suites passed 5/5, 2/2 and 34/34. The joined
build passed ten stages with 4,980 of 9,837 sites certified in
the helpers. All nine targeted faults changed at least one test.

The pre-006 full run completed the index and catalogue stages
before I retired its coordinator in favor of a full 006 run.
Catalogue caught 60 source mutations and 44 bypasses. Both stock
and adapted tests passed 457 plan and 25 cost cases, ignored six
cost cases and failed only the census. Both census files had hash
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The parent now accounts for the named bypass dictionary, grouped
counts and skipped entry lists. I checked the aggregation across
all ten stored evidence files. It counted 514 of 518 caught for
display and all recorded seeds for each other group.

## Nested expression guards

The reference guard fixture and observer are described in
session/research.md. At the 2,857-call snapshot the adapted
expressions consumed the same steps in all 14 entries. Routes
passed 5/5, state 2/2 and regions 34/34. The stock side of the
base 006 full run passed 457 plan tests and failed the census
at tests/census.rs:344. The cost package passed 25 and ignored
six. The one-row measurement held 149,396 bytes and the 10,000
row measurement held 81,677,684.

## Lists and paint at 49a000de2

The lists group brought two base 006 files and a complete margin
parser. Both native and wasm32 passed 2/2 on 96 vectors. The
generated Rust comparison agreed over 1,000,000 inputs with
851,256 rejections. Its third-length mutation failed one of the
two tests. The parent now selects base fields and number once
from 006 for links and lists. The links version differs by the
order of a single equality test. The paint group uses the same
base 006 whitespace tables as the parent. There are now 23
checked group copies, ten due for refresh.

Refreshed six files under vendor/plan, including one new format
source. All 434 K dependencies and the two regions adapter files
matched their published sources by byte comparison. The compiler
pin and instructions did not change.

The first eleven-group build retained the import of base_Decimal
and base_Width in the newly selected decimal reader. Verification
and native compilation both reported “K line 3485: imports require
a native K project or a script entry”. I routed the published reader
through the same import handling as the group fragments. This
checks that the graph defines both names. Verification of the
corrected source approved 5,100 of 10,091 sites.

The base 006 index overlay passed 457 plan tests and failed only
the same census. The stock and adapted candidates compared equal
by cmp with SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
Both cost suites passed 25 and ignored six. The adapted phase test
held 154,936 bytes for one row and 81,683,020 bytes for 10,000,
8,153 bytes per additional row. The one-row budget is 155,000.
This measurement predates the new failure observer and traversal.

## Index and mounted harvest at bf8535200

The full index stage caught all 146 mutations. The mounted adapter
matched every byte of the 2,764-operation session harvest on 006.
The paired package test outcomes and allocation counts above are
from this stage. The command returned 1 for the two census failures.
The retained index evidence now records this pass through the
workload. It does not include subsequent session features or lists.

## Sharing traversal storage

An attachment prefix in CpSession's traversal arena removed one
arena per owner. The one-row measurement dropped by 1,618 bytes.
The mounted replay matched 3,031 operations. See session/research.md
for the interleaving test and a mutation that required resetting a
word before reusing the message buffer.

## Action argument types and captures

The mounted adapter now gives canonical private value loans and
the plan's declared type rows to K. The shared core-eval checker
decides conformance and failure precedence. Native generation
covered 1,000,000 typed and 62,500 malformed loans, plus four
text-limit cases. Session replay passed 212/212 on each target.
The mounted replay matched 3,074 operations. See session/research.md
for the exact error counts. Evaluation of mixed action bodies and
host hooks and publication into the graph still depend on Rust.

## Canvas filters and static expression reading

The joined build passed all ten stages with the bytecode group's
scan.lsrk included once. The session compiled the same source
unchanged. One million drawer decisions and one million literal
calls matched Rust. See session/research.md for the stateless case.

The catalogue stage frozen on base 006 passed 89/89 on both targets
over 5,367 vectors and caught 60 source mutations and 44 disabled
entries. The unmodified and adapted tests both returned 101 with
457 passes and the same census mismatch. Both cost suites passed
25 and ignored six. Both candidate hashes remained
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.

## Host page and terminal demand selection

The standalone session now includes the host subscription reader
from core-data and runner source declarations from plan. The
whole build uses bytecode's identical source declarations. Every
selected declaration matches verbatim. The ten stages passed on
eleven groups. Session replay passed 223/223 on both targets and the
adapter observed all 3,206 operations. Two new sets of a million
generated page and source comparisons matched the reference.

## Lists through 74a884c05

The original 006 declarations and the existing shared providers
sufficed. The integrated helper graph verified 5,754 of 11,341
sites and all ten joined checks passed. The aggregate collector
checked all eleven evidence formats and preserves each lists
mutation batch's file and equivalent count. There are 173 detected
changes and three equivalents among 176 samples. The lists results
raise two more files to rung 2. Three refreshed plan kernel helpers
match the new upstream sources. All 434 K dependencies and both
regions adapter files compare byte for byte.

## Settlement conformance

The type checker now serves authored writes and both derive passes
before commit, as well as the door's live replies. One million
values passed through each of the three modes. K also accounts
for visited list elements, including the first failed element.
All 3,270 mounted operations matched, including repeated use of
a capability after four invalid values. The session-only change
joined on the pre-lists snapshot in all ten stages with 5,248
certified sites of 10,371. joined-evidence.json instead records
the later lists graph through op 74. Recheck both together at
the next stage.

## Last-write selection with the expanded lists graph

The joint graph through op 76 passed ten stages including the
forced link and certified 5,784 of 11,403 sites. The parent uses
the published 006 index sort alongside the evaluator and clock
providers. The ABI returns indices, leaving Rust ownership of Value
objects unchanged. The session comparison checked 248 mounted
batches and another 1,000,004 generated inputs. All five targeted
mutants differed from Rust. The repository gate passed 22/22 test
cases and checked 1,978 references in 299 LLP documents.

## Ticket spend and route-dependent settlement

The session replays all 233 cases in both native and wasm32 builds.
The before-guard reader distinguishes the absent slot sentinel from
slot 0 and the maximum u32 slot. A write mask stages an admitted
router first, followed by any hold change and guard resource reset.
Five disposition mutations and eight scheduling mutations were
detected. The joined graph passed ten steps with 5,786 of 11,405
sites certified. The original session overlay through op 76 remains
the last mounted result while the new adapter runs.

## Callback admission, demand merging and mixed stores

The mounted run through op 82 matched all 3,738 operations. The
session results include a million generated demand batches, six
three-write scalar actions and the previous ticket and guard changes.
The joined build passed all ten stages with 5,800 of 11,434 sites
certified. The projected scope and result containers still cross
the adapter. The Rust evaluator handles unsupported bodies.

## Work observed across multiple indices

The test adapter now keeps only a thread-local native handle. Op 52
adds the charge in K to a dedicated owner's entries field. The first
two pushes need no reads. The prepend, search and prefix then cost
24, three and one entries. A charge of 4,294,967,295 and a second
search leave 4,294,967,330 entries. A second thread starts at zero
and repeats the same nine observations without changing the first.
All 18 matched. All four targeted mutations were detected, including
a changed guard that charged a live index. The index trace passed
35/35 natively and under wasm32, and the eleven-group build passed
all ten stages with 5,802 of 11,437 sites certified.

## Matching the original test fingerprint

The earlier adapter compared a lossless diagnostic tuple but changed
the text and work. K now walks the actual position table, orders it
by UTF-8 key using a heap and copies every visible row and tree cell.
The adapter supplies Debug spelling. All seven original strings and
work readings match exactly, including embedded zero and newline,
equal prefixes, non-ASCII text, stale measurements, both growth
buffers, armed replacement and rollback. K compares all words and
checks the required size without changing a short buffer.

Native and wasm32 passed 36/36 across 2,198 operations. All ten
targeted changes failed replay. The full graph passed ten steps,
with 5,825 of 11,527 sites certified. The fingerprint decoder first
failed Lean checking. Moving message comparisons to a helper restored
verification. The session mutation runner now allows 120 CPU seconds
because building the unchanged 238-case suite takes about 21 wall
seconds on this machine.

## Peak temporary disk use

The combined run on base 006 had retained about 4.7 GB from index
and 6.1 GB from catalogue by the time bytecode used another 6.4 GB.
These targets are private to each group and cannot be shared with
later calls. The runner now removes disposable Cargo debug and release
profiles after collecting each completed group's evidence. It leaves
the full profiles after an early failure with no integration results.
The logs, overlays, vector files, evidence and Laser cache survive.
A scratch test checked both profiles, a nested build, a sibling group,
a symlink, an unmarked directory, a log and a wrong target path.

## Graph reads and derive aliases

The mounted run now includes both index diagnostics and the K data
source decisions for evaluator Image callbacks. All 3,866 operations
matched. The mounted calls observed the common graph path. A separate
fixture covers the other owner, change and alias combinations.
The session replay passed 240 cases per target, with 11 targeted
and eight sampled mutations detected. All ten joined stages passed
with 5,826 of 11,528 sites certified.

## Bytecode in the combined 006 run

The bytecode stage on the original pin passed 463 cases over 3,358
vectors and 467 expanded cases on native and wasm32. It detected
141 mutations. Stock and adapter each passed 457 plan tests and 25
cost tests with six ignored. Both failed only app_and_declared_fixture_plans
and produced the same census hash as the index and catalogue runs.
The stage exited 1 with “Integration did not pass. See rung 3.”
The compiler changed during clocks. The combined run cannot serve
as a single-pin result beyond the completed bytecode stage.

## Time staging and Update 5

The mounted comparison through op 85 passed 4,107 operations, routes
5/5, state 2/2, regions 34/34 and eight selected tests including the
midnight rounding case. The cost phases passed four with one ignored.
The retained readings were 153,788 and 81,681,964 bytes. The clocks
adapter supplies live-time staging from the group source in this
build. Rust still owns the core publication and settings callbacks.

I refreshed 440 dependency files and adjusted the callback widths.
With compiler 91ed8193 the new eleven-group join passed 10/10 and
certified 5,856/11,548 sites. The index trace certified 662/1,323 and
passed 36 tests on each target. See BLOCKERS.md for the failed
owner check during the switch.

## Settings mounted at op 86

K now selects persistent root loads in mount and saves after install.
The store remains a host callback. The 4,623-operation comparison
matched including all requests from the original settings fixture.
Both targets passed 246 replays and seven targeted faults failed as
expected. The shared build approved 5,858/11,551 sites and passed all
ten stages. See session/research.md for the failed checker assertion.

The previous clocks stage saw the same census mismatch in the stock
test and overlay. The dependent examples failed to link after the
device filled. My manual retry missed CLOCK_ABI and the build script
failed. Retrying in the original scratch overlay with its ABI path
passed all 25 dependent tests with six ignored.

## Repository gate in a frozen run

At 17:34 UTC the coordinator ref was still 0b618a2e6. All 440 K
files and the two regions adapter files matched upstream. The sites
check invokes npm five parents above its directory. The old replica
had only three levels inside its scratch root. I restored the full
examples/exact3 path there and linked the real package and check.mjs
entry point. Node resolves that entry point back to the checkout for
the repository checks. The group sources, coverage and base snapshots
are still isolated copies. A run from the replica passed in 13.56 s
with 22 budget tests, issue checks and 2,028 references in 299 LLP
documents across 45,957 files. The new combined run uses compiler
91ed8193 through the settings slice and all eleven landed groups.

## Initial and replacement viewport samples

The K boot path now supplies the router width and combines solver
units, host points, layout environment and preferences. The adapter
passes samples through the core-data ABI for replacement and rollback.
Phase ordering and layout publication remain in Rust. Both targets
passed all 258 cases. The native overlay matched all 5,103 operations.
See session/research.md for generated checks and both setup errors.
The eleven-group build passed 10/10 and certified 5,910/11,603 sites.

## Display, paint and sites at 513a16a27

Display reports 122 tests and 1,356 packets on both targets, with
535 observed calls and 40 entry bypasses. Its 499/503 sample has
four explained survivors. The mode switch regression and both
guard probes support restoring the two downgraded rows. Paint
reports 76 tests on both targets, 670 Rust vectors, 30 private
observations, 91 named mutations detected and two equivalent changes
among 60 sampled. It exercised 57 exports and ten additional callers.
Sites updated four descriptions and the standalone fault tests.
These are group results. The eleven-group combined run that started
before this merge uses the frozen sources through settings.

## Graph layout and initializer dispatch

Ops 89 and 90 matched 608 graph and initialization inputs. The
mounted adapter checked 170 graph layouts and 374 initialization
visits. All 5,711 operations matched. The replay passed 268 cases
on both targets. The graph still uses Rust storage and callback
execution. The 513a16a27 provider refresh overlapped this replay.
The next run will use a fresh graph for all stages.

The joined graph rebuilt at 513a16a27 with the new wire checks and
regions adapter through op 88. It passed the ten steps, including the
two owner archives and whole-archive link. Lean approved 5,910 of
11,602 sites. The previous projection at op 88 had one extra site.

## Guarded graph initialization

The boot partition passed a million differential comparisons and
the refreshed session matched all 6,073 operations. See session/research.md.
In the concurrent full run frozen at op 86, the million-row list
case exposed the cost of the new parameter and write projections.
Encoding the whole value twice on a supplied end edit breaks the
allocation bound. The index work counts stayed within their limits.

The shared geometry provider now replaces the local point conversion.
A million pairs matched the pinned layout constraints, including
612,035 rejections. See session/research.md for the input mix.

## Bounded parameter and candidate checks

The original allocation regression is reproduced and fixed on the
targeted run. The two supplied million-row edits now take 47,140
and 67,392 bytes. Only numeric list projections have this bound.
The direct resource comparison uses the evaluator's ce_equal for
nested values. The session also joins the list group's local
binding predicate for windowed parents. Details and the failed
generated assertion are in session/research.md.

## Hook inputs

The snapshot for a marked action now uses the same K pending
slot enumeration as the scalar fast path. The harness includes a
refused turn, retry, commit and read after commit. See session/research.md.

## Framed calls and AppKit dependency rebuild

Refreshing the unchanged mounted regions source in the disposable
tree fixed the E0463 failure under the reused AppKit wrapper. The
op 93 portable and AppKit outputs together matched 6,275 operations.
The next session adds the original K plan readers and framed call
resolution. The session research log records the six outcomes and
remaining Context and argument responsibilities.

The op 93 full plan retest removed the extra allocation failure.
All 458 named outcomes match stock, including the census failure.
The repeat retained the exact end-edit counts and allocation costs.
At op 95 the joined eleven-group link passed all ten steps. The
plan frame readers introduce no duplicate declarations.

The op 93 cost suite matched all 31 outcomes, including six ignored
cases. First-revision storage was 153,880 bytes at one row and
81,681,964 at ten thousand. The stock run in the same comparison
measured 149,600 and 81,677,684 bytes. The reused debug target had
debug symbols enabled and the isolated stock profile omitted them.
Both had debug assertions enabled.

The settlement journal now distinguishes the graph's bit-sensitive
change flag from the public written root list. Signed zero, NaN and
cross-page comparisons are exercised through the checks described
in session/research.md. The million generated cases matched.

## Route declarations

The URL projection borrows the upstream core-route declaration
reader, its 171-line Rust wire adapter and twenty K modules from
location. The current location reader factors table indexing, byte
input and suspended callbacks into three additional modules beyond
the snapshot that core-route used. All 461 vendor K files and three
adapter inputs were checked byte for byte at 513a16a27. The joined
source removes provider export attributes and normalizes leading
indentation. The first attempt failed on mixed indentation as
recorded in BLOCKERS.md.

The settlement adapter now sends both window command decisions
and URL canonicalization to K. The route wire table is a borrowed
projection of the mounted plan. The harness compares the actual
URL bytes, including redirects, before filtering the command on
guarded reset. The stock and mounted scenarios are described in
session/research.md.

## The final generation

A test-only frame starts at u64::MAX and at the preceding value.
The original Rust calls then produce the answers for both runs.
The first K replay passed 36/38. Both new traces returned 697
because K reported generation exhaustion before a repeated c.
Completing the hash table restores the required ordering of
duplicate validation, anchor retargeting and generation refusal.
An exhausted four-row replacement charges 16 entries, including
the retarget from position 1 to 2. Indexed replacement charges
six. The armed splice charges 26. The accepted reorder needs no
new generation. All four targeted mutations were detected.

## Mixed index operations

The generated test uses independent Rust and K indices. The seed
4914d6d3cc1ef891 selects 10,000 batches of 100 mixed operations.
It checks the response and charge, then the membership, total and
complete fingerprint after every call. The keys include equal
FNV hashes, nul, newline, different UTF-8 widths and empty strings.
The first run compared fingerprints periodically and on refusals.
Checking each one localized a mismatch to batch 49, step 73.
Resize kept a row whose old height was smaller than the gap.
The requested negative zero survived as the clamp operand. K now
uses the same normalized gap for kept rows and the stored estimate.

The next difference was in batch 768, step 83. A same-capacity
splice overflowed and the old order survived. Rust refilled the
previous heights at the centre of the tree. K had restored the old
head, preserving the total but changing future sum grouping. K now
reuses the provisional nodes, resets the buckets and reconstructs
the surviving leaves at their new offsets. The rejected keys are
discarded. An armed operation retains the original tree until
rollback or disarm. Both fixes have small native and wasm32 cases.

At 7ed7c602af bytecode lowered code.rs to partial at rung 1
while auditing optional arm equality, Call decoding and guard
and callback depth. The aggregate follows the group's ledger.
Links and bytecode refreshed their base projections. Three
older copies remain with native and clocks. The vendor refresh
added plan/account/classify and units and replaced the two
launch readers debug and derive. The standalone session source
compared identical to the op 102 replay.

Settlement now orders ready bindings and delays dependent readers
inside the K session. The graph API still takes a BTreeSet to emit
wakeups. A stack loan moves them across the boundary after each
callback. K chooses what runs next, including earlier id wakeups
and readers held for the second pass. See session/research.md.

The region gate must run twice. Window preparation may remove
writes from the outer region. K chooses the callbacks both before
and after this step and merges the clock with the candidate keys.
The plain reader probe borrows at most 32 ids at a time. The
retained row reader and all rendering remain provider callbacks.

The op 112 value interpreter shares lowering and most instruction
handling with the numeric path. It requests operands on demand and
returns canonical writes with their source PCs. Input and output
conversion use the same tag walker in opposite directions. Rust
still supplies snapshot storage and the fallback for unsupported
instructions, local contexts and requests exceeding the bounds.

## Compiler 335a4d45

The native owner now imports the frozen shared records through
oracle/schema.py. One index declaration and three session declarations
are used in their standalone builds. Listing all 90 everywhere
failed the unused import check. The separate schema exchange uses
all of them. A second three-file test checks a nested record, a
mutable argument and a borrowed arena containing the measurement
token. The native three-arm test and Node agree. An owner entry
still needs its executable helpers in the same file.

The running action id has moved out of the Rust state into
CpSessionMeta. The native store inputs now omit it. The original
write-site case still checks the retained action and PC through two
writes to one slot, preflight refusal and clearing. The harness
also sends inactive writes and checks that the sites survive.

Sparse rows now retain primitive direct writes and their kinds.
First submission fixes the validation position even if a write site
already existed. The Rust borrowed view no longer stores slot ids.
K provides the ordered prefix used by both data mutations and
the final write fold. Arbitrary nested values still arrive on loan.

The bounded interpreter can now construct nested records using
the vendored evaluator. It requests a type width before consuming
children on the stack. The width is an integer reply and consumes
no value bytes. An input read following construction therefore
resumes at the previous byte offset.

CpSession now retains plan value slots and cells for direct writes.
The reader, writer and release operations come from unchanged
vendor/plan definitions. Aggregate values outside the wire and
depth bounds still require opaque loans. K owns the loan indices.

The original retained-order list test exposes a distinction between
equal bytes and shared row identity. Op 112 now reports exactly
which request supplied each unmodified input, allowing the host
view to preserve the original shared children.

The session owner now holds ordinary command names and argument
lists until the host acknowledges delivery. The host can inspect
name and arity without materializing the full list. Exceptional
payloads need a host loan. The bounded action evaluator checks
the name against the plan string table and consumes its arguments
in stack order. The integrated adapter reads all effects before
publishing either stores or commands. The queue and instruction
comparisons use different seeds. See session/research.md.

The first command interpreter overlay matches all 458 plan outcomes
including the known census failure. It retains 156,056 bytes at one
row, 1,056 above the cost test limit. The generated owner reserves
1,024 inline bytes plus its descriptor per arena. The two plan
value arenas raised the count to six. Reuse an existing u64 arena
for the drained frames, taking care to preserve all attached rows,
a suspended traversal and any queued binding work.

The five-arena version combines delivery with traversal storage and
checks the independent agenda and anchor boundaries. A batch that
commits modal changes stages the next order privately before growing
the shared word arena. Reload reads the K modal view. The Rust host
keeps only on-demand views and arguments outside the wire bounds.

On 1d196be1f4 the unmodified cost suite passed 25 and ignored
six. The counting allocator reported 154,968 and 81,683,052 bytes,
a reduction of 1,088 bytes at both sizes. All four seeded delivery
changes were refused. There are only 32 spare bytes in the one-row
case. Do not add a per-session arena without measuring that case.

Pending writes now keep only exceptional values in Rust on submission.
Op 31 projects a value into the borrowed view on first use. Both the
primitive and pooled comparisons check the four lookup words after
each step. The mounted trace distinguishes first use from publication.

## Calls in bounded actions

The session reuses the vendored core-eval call roster, UTF-16
length, substring search and rounding functions. It projects
each stack value directly from the K heap. The input byte range
ends at the string's own length even if another operand follows.
A helper returns an index before the number writer borrows the
heap exclusively. Keeping both string slices alive through the
write produced LSR1003. A list's count needs no element walk.
Unsupported calls leave every effect provisional.

The lowering comparison used seed da7a55c01506 and checked one
million calls against exact_core_eval::run, including 100,000
list operations. The two indexOf batches found 138,075 matches
and 61,925 misses. One batch requires an astral prefix. Comparing
result bytes preserved 95,383 negative zeros. The mounted check
also requires the provider's action id, executed reads, ordered
stores and last-write PCs for all 28 additional actions.

## Root settings across the session boundary

The five callers cover 4,818 physical lines. A mounted session has
one store, so its K owner can keep a single cursor. A load borrows
one declaration because an initializer can read the previous result.
Saves borrow the accepted write order. A scalar callback selected in
K tests the packed persistence and ownership flags. A stored tag
dispatches either a load or a save. Reply matching checks the store,
slot and outstanding bit before any change. An invalid reply leaves
the request pending. No borrow survives the host call.

The first installed version lost registration when the mount rewrite
replaced a longer source span. The unchanged Rust test observed 12
instead of 13. Installing registration after graph sizing fixed that
failure. The adapter now has four test-only fault switches. Skipping
registration, skipping load and ignoring the accepted reply each
restore 12. Skipping save leaves the observed write list empty.
The control passes and all four fail the original assertions.

The shared module tests use real sibling imports. The native owner
build still requires executable helpers in its entry file, so the
join removes the import and includes the same declarations once.
The schema remains unchanged. The native, wasm32 and Node checks
also exercise invalid public preconditions. On wasm32 an invalid call
returns status 4 and preserves the output sentinel. The sole surviving
shared mutation is the redundant internal bound in
`mutation-survivors.tsv`.

## Pairing an admission with a boot

The original boot row has three provider requests. It transfers a
plan, inspects it through the selected links, then checks support on
the returned admission. The last two calls can refuse. A linked
launch must reject a bad clock or absent column before transferring
the plan. Direct construction of an admission has no clock gate.
The K cursor retains the pairing and issues each request once. The
adapter exposes one heterogeneous table of provider loans per
admission. Getting a loan first asks K for the handle. The five
backing words have no interpretation in the Rust shim. The separate
provider implementations remain charged to links.rs, lib.rs,
admission_support.rs and the external exact-core and exact-plan
interfaces. The initial setting is absent, and the settings hook
updates the K pairing before the next mount.

The fixture compiles the unchanged Rust module with a capture
function in place of mount. The first 512 launches reuse the same
plan for every option mask at eight widths, including i32::MIN and
i32::MAX. The other 42 exercise the three linked entry points,
seven clock bit patterns and both states of the style column.
A second invocation exercises the public package itself. It checks
that the count map is the one returned by admission, measures actual
IntoPlan conversions and compares failures to the original. The
mounted check reads the option mask and delivered geometry for all
seven successful calls. No call to a host provider is used to
compute a K answer. The provider returns only its own typed result.

The initial private error buffer test used 60 bytes. The original
launch clock message has 61 UTF-8 bytes. The revised test supplies
60 and 61, checks the short loan remains untouched and compares
the complete error with the original on both targets.

## Graph reads during evaluation

Image asks three separate questions. A component slot requires a
context owner. An ordinary slot must be in the graph even if a new
value is available. Given a real cell, a staged value wins over an
earlier direct write. The original scalar projection gave staged and
committed values the same identity. The added 256 cases distinguish
all four successes, both traps and every read-set key. They exercise
the original Image::slot with the real Bindings::read over scalar
identities, including a candidate on a missing cell. The fixture
preloads odd keys, a high word and usize::MAX. No source chosen by K
is used to construct the reference.

The K set owns a sorted prefix. A binary search locates candidate
loans and handles insertion without duplicate subscriptions. The
provider lends sorted changes once per Image. Pending direct writes
stay in the existing session owner. A public Scope::reads loan can
be cleared or replaced, so the bridge drains the prefix before a
loan, imports the keys at its next K edit and converts once on graph
handoff. No K loan spans a callback. The Rust holder still supplies
capacity, typed values and external ordered-set conversion. That
prevents an ownership claim for the whole graph.

The first skip fault bypassed every committed subscription. That
removed the entire binding and the original test panicked indexing
an empty binding list at state_work_tests.rs:636. Skipping only key
1 preserves the binding and exposes [0] in place of [0, 1].
Discarding a staged lookup or replacing its source leaves [0, 1]
after a switch that should subscribe to [0, 2]. The original reverse
subscription assertions run unchanged in the control.

The first direct module sweep required terminating five looping
mutants by PID. With a 12-second timeout the same five failed to
terminate. Four mutations prevent the search from reducing its
interval. The fifth turns the decrement in the shift loop into a
no-op. Timeouts are reported separately from refused mutations.

## Evaluator requests

A product can supply an arbitrary function pointer. Session K retains
its loan number for a call. A marked action must bypass both bounded
interpreters. For an ordinary action only an unsupported result goes
to the next interpreter. If the linked provider traps, the same trap
returns to the caller. A successful marked action also transfers the
extra writes and journal. The K sum CpRunTarget and cp_run_answer
govern this ordering. The adapter supplies the slot snapshot, scope,
plan, arguments and callback itself. It never casts addresses to K
integers.

The reference includes the unchanged eval function and observes the
callback through a scope with a counter. A missing link traps at pc
zero without touching the scope. A refused provider traps at pc 41.
The hook fixture records the call and distinguishes refusal from an
applied extra write by reading the actual session. Live logging pairs
each of the eight entry modes and every accepted reply, including
fallback to the linked provider. The first adapter build failed
E0277 because the state derives Default. Deriving it for the provider
correctly constructs the absent callback.

The first sweep of the run cursor exposed two untested upper bounds.
The wasm32 contract probe now calls sites 4 and 5, replies 2 and 3
and an invalid marked expression. Each rejected precondition returns
4 without modifying the result word. The three boundary mutations
are detected. The surviving initialization is dead before first use.

The mount and intent sweeps exposed missing tests for an invalid
access kind, exact-sized output and order buffers, the largest node
byte and the first larger value, irrelevant invalid spans and a
zero-length span at the end of the code pool. The added assertions
refuse all eight changes. The remaining equivalent mutations have
individual entries in mutation-survivors.tsv. The inner-loop change
from incrementing by one to zero timed out.

## Committed and pending timer storage

A slot now has a fixed index and a variable key. Each image starts
with eight words per slot. The last word carries the key byte count
and a relative offset, so a forward copy of a sealed image publishes
it without allocating or translating any pointers. An edit appends
the preceding unchanged slots and their keys to the candidate first.
Sealing fills in the suffix before the enclosing turn can commit.
An abandoned batch truncates the arena to the last committed end.
This copies every slot on a gated turn, including turns with no key
changes. A dirty-index representation could reduce that cost. It
would need to retain both old and pending text without invalidating
the callbacks that read the committed slots.

The original frame timer test rewrites its plan and calls init on
the same session. A one-time open was insufficient. Reset now
secures any extra space before replacing the old image. Reduced
views of armed and next_ms stay on the Rust side for borrowed
readers and the unmodified tests. Lowered gate and key code still
uses the evaluator's Step type. The session join scopes arena
helpers locally to keep the table inside one wasm32 invocation.
See BLOCKERS.md for the failed direct export.

## Optional timer storage

A sixth arena in the main native owner made the original first
revision test fail at 155,844 bytes for one row. The revised
CpSession issues a request for a separate, lazily allocated
CpTimerStore. The caller retains only the optional owner handle.
The request and forward path also run inside the portable trace.
The original phases test then measured 154,892 bytes for one row
and 81,683,068 for 10,000. The five-arena main owner and the timer
owner share the same session lifetime. Timer workloads pay for an
extra host call on each read and edit. The measured one-row case
uses no timer storage.

## Computed style selection

The stock mount condition calls the literal scanner before a provider
is required. The reference harness compiles that condition, the
scanner and the original StyleUnit::prepare. Its two binders report
which callback ran and can decline an alternative. The public K
entry point passes the bytecode group's literal scan as a named
function. CpStyleCall retains the selected provider across publication.
A separate mounted plan binds minimum width, text color and paint,
then toggles them twice. Live declaration bodies, parser and the turn
still come from Rust. This is a callback transfer, with four partial
rows and no new whole-file credit.

## Mounted regions

The native reference compiles the original windows, program and
install_region methods with erased payloads and an observable
patch callback. The eight combinations of forest, kept rows and
index reads produce 580 operations, including launches. A whole
replacement exchanges the reader set, instances and optional row
loan. A patch mutates the selected provider in place. The candidate
can lose or regain the row loan independently of the program.
K retains the handle set inside CpSession. The host resolves the
program, live tree and row provider, including a loan removed by
the original list tests. Typed instance storage still belongs to
the core provider. There is no second declaration of its types.

## Live clock storage

The original BTreeMap is ordered by slot and generation. The
clocks provider already offers its compact word and byte layout.
CpLiveStore holds those arrays and a separate key in three arenas
and caches the earliest deadline selected by the provider. A lookup
uses the provider's ordering. Host clones share the sealed version.
Transient copies are needed for the provider's slice ABI during a
stage. A successful stage creates a separate sealed version. The
outer transaction still controls acceptance.

The reference varies every subset of five ids, including two
generations at one slot, four deadline patterns and six lookups.
This yields 768 observations from the original due and has_text
methods. A mounted countdown checks five changes or repetitions
of the context through the public API. The core Turn and Names
loans and public host context remain Rust. No coverage promotion.

## CLI admission loans

An opened plan already owns the table descriptors and their backing
storage. The K projection keeps the provider's table types, reads
the enclosing region through the node's optional arm and keeps
a handler's event wire distinct from its action id. The node output
matches the first three columns consumed by xcli_admit_requests.
Locale names remain PlanText loans. The caller picks the source
or owned string arena according to the provider's lent bit.

The CLI iterates the missing map separately from the map of sets.
Using only site triples drops empty sets and can accidentally enable
a fallback. CpRefusal stores the membership bit and occurrence count
even if no site was supplied. The caller interns the union of keys
in byte order. Lower bound insertion keeps that order across edits.
Site rows use the derived order of AdmissionSite and deduplicate
both ids. The contiguous representation trades linear insertion
and offset updates for one ordered loan per diagnostic. There is
no second plan decoder or local replacement for provider records.

## Mounted state

The original product pins the stateful and root font bits at compile
time. The installed value can still lack a font because no root
command occurred. The K descriptor separates those cases. The new
probe keeps the pinned downcasts and resize code with observable
identities for nested state. It covers five selections, five erased
payloads and both resize outcomes. The disposable Rust bridge keeps
typed payloads while K chooses layout and accepts or refuses loans.

## Stored executable programs and value lifetimes

The plan order is dense for action bodies and sparse for unsettled
derives. A table needs append during mount, search after publication
and release at last use. Separate spans and evaluator words avoid
retaining transient lowering buffers. The K table retains a whole
snapshot during a nested executable call. The original Rust clone
can retain one body. This lifetime difference trades space for
stable offsets and a single release path. The provider test lowers
a load and return, overwrites scratch with a rejected duplicate,
copies a sealed program, releases its storage and resumes a slot
request against the copied program.

Exact-plan now publishes a generational compound value store. A
nonfinite child cannot use the persisted wire encoding. The loan
table keeps the same heap descriptor and increments its reference
count. The caller can hold the clone across replacement and clear.
This lets K preserve a NaN payload and negative zero together in
a list. Mixing store generations or taking the last reference
through a borrowed descriptor would violate the loan contract.

## ActionHook lifetime and the index handoff

The hook's marker reference expires before mutable evaluation. The
adapter asks for marker presence while borrowing the provider and then
releases that borrow. K chooses the dispatch mode and returns a single
conclusion notice for the settlement result. The host still calls the
provider. The stock probe records three independent notifications to
catch lost conclusions when the same provider survives a refused turn.

The index writer inherits the K implementation and the existing root
oracle. A separate observer accumulates per-call charges across owners.
The allocation plan checks the reference array bound and the remaining
K arena space before growth. This leaves real allocation failure
injection and Rust Debug spelling with the index integration. The
published key spans index a borrowed ordered snapshot. They do not
refer to tree slots that could move on replacement.

## Full-width resource demand keys

An earlier adapter converted each usize to u32 and packed the demand
tag into the same word. A resource numbered 2^32 could never reach
that function. The action path now borrows u64 keys, sorts the
permutation with base_sort64 and folds equal keys with the upstream
ce_merge. Native generated cases put bits in the high word while
keeping the low word zero or one. The replay includes the original
25 tag pairs and a second 25 over the wide boundary. A separate
reference uses Demand::merge in a Rust BTreeMap.

## Queue reply views

The journal and command APIs return typed borrowed slices. Reading
the packed body only needs a K cursor with a checked next offset.
Borrowed names and wire values use independent lengths so neither
padding nor an exceptional value id becomes payload. The tests
include a truncated command, an invalid pair of value sources and
a name spanning two words. The session replay now reads actual
CpSession replies for two ordinary lists and an exceptional loan.
The caller still constructs Rust strings and Value lists.

## Installation after a core turn

The original work tests count allocations inside install. Staging
may fail before publication, but installation has no failure path.
The session therefore materializes the nine possible requests on
the stack. A separate K caller can retain descriptors in arenas
across a core turn and decide them on its result. Both paths use
the same ordering function. The typed adapter compiles against the
generated owner and the actual Exact3 provider rlibs. The new
private replay checks all 256 feature and presence combinations.

## Staging live context

The locale and zone pairs ("a", "b/c") and ("a/b", "c") give
the same presentation key. TimeContext equality distinguishes them.
Use the metadata offset when reading the image. Compare floating
point values after decoding to preserve the pin's signed zero and
NaN behavior. The session adapter uses K to decide whether to enter
the provider. A tick and an explicit time change take distinct paths.

## Action sends

A mutation send is checked after executing the entire body. Feed its
pc and arity, then each borrowed argument in plan encoding. The K
cursor holds one send index and argument index across the loans. The
vendor core-data cd_finite already reads the nested plan tags. A trap
returns the original full-width pc and first offending index. The
harness extracts the DATA branch from actions.rs and runs it against
the pinned Send implementation. The 180 vectors cover disabled data,
empty sends, nested options and collections, mixed good and bad sends,
nonfinite numbers and a pc at usize::MAX. No other validation is used
as an oracle.

## Invocation and lifetime

The parameter cursor pins the row and holds separate indices for the
plan table and argument loan. A failing parameter cannot start a
settlement. The writer is entered inside settle because a missing
router can refuse it before activation. Both marked and ordinary
evaluation signal a reply. Even a trap must clear the active site
before it propagates. Send validation only runs on success. A stale
action, parameter index or phase cannot advance the cursor. The
adapter substitutes the entire actions module and lends the typed
Image from the state provider. Tests cover each failure point and
the final legal parameter id.

## Presentation and fault providers

The clock provider expands effects in the order required by Rust.
The shared presentation cursor binds that sequence to a Turn and
Names pair. In particular a role lookup on a retired generation
cannot authorize show on its replacement. Restoring an empty span
on clear prevents reuse of a preceding reservation. Core supplies
the typed writes and retains the fault object through rejection.

The vendored core action provider selects the three checked-value
errors at both argument and slot boundaries. Join its declaration
blocks unchanged and retain only the output name bytes. Region
SlotValue traps supply typedness directly. The Rust probe calls
ActionError::argument and ActionError::write with empty, ASCII,
multibyte and embedded-NUL names. The K replay compares tags and
both byte spans. The remaining typed Image and evaluator loans still
require Rust for general action execution.

## Region dispatch

The links provider already distinguishes an absent rows result from
a malformed program. Reuse cp_links_forest for all four operations
and keep zero as the default per-operation entry. The Rust adapter
loans the downcast result and receives the operation status from K.
Inspection checks bound edges only for width or style border sides.
A byte loan of the u16 ids covers all 65,536 values without assuming
alignment. For Repeated fields a semantic description precedes the
ordinary publication. A host style instead asks for a declaration
before requiring paint. The tests cover all combinations of those
flags, including both absent and explicitly empty values.

## Timer startup refusal

The pin's gate_step can return MissingRouter or an evaluator trap.
The public Rust harness projects the trap tree without formatting
it. It takes the format expression directly from timers.rs for the
reference. The K side uses the core-eval debug writer with the
original code and opcode tables and the provider's Unicode escape
ranges. All 112 cases compare an exact fit and a buffer one byte too
short. Cases include all admitted opcode discriminants, all leaf
forms, both forms of optional pc, all six questions and four readers.

## Action output

The action branch now enters the shared write producer and fills
the ordered lists in a K arena. A successful answer seals the lists,
retains the reset bit and leaves the queue head absent. An allocation
failure discards the candidate. Resource ids and mutation indices
keep all 64 bits. Payload ids refer to the caller's typed projection
of an Image. The Rust probe uses the original ActionIntents initializer
and enumerates sequences of up to four entries across all five lists.
The package fault checks discard the whole reply or its final row
and require different assertions from the original settings test.

## Marked action output

The provider can write through Scope and return another set of
writes for the same slots. The K writer assigns hook payloads to
the same lists after ordinary entries and tags each loan from its
source arena position. The mounted fixture stages 222 through Scope
and 444 through the hook, first for the same slot and then for the
last public slot. A refusal line and an extra journal line expose
ordering. A trap after both writes must leave the session unchanged.
The stock probe also records the number of marker queries and the
length passed to an installed provider returning an empty slice.

## Reply preflight

The stock harness extracts the state and DATA gates, target lookup,
type and reservation block, account match and destination split
from settlement.rs. It lends a book with controlled replies and
records the exact order of provider visits. The 972 traces cover
missing state, absent data, invalid identity, all three destinations,
failed answers, typed and rejected values, failure reservation and
near matches for the case-sensitive account source. The adapter
passes actual book loans, counts debug table visits and passes
the original value to the K type checker. The book provider still
owns the ticket and its reserved storage.

## Turn conclusion

The post-commit path uses nine stack words. A refusal restores
the pane styles before the optional hook runs and stops before
installation. If the operation supplied a more specific refusal
it takes precedence. On success, pending writes are cleared before
the account answer is supplied. The guard set and reset bit are
published before installation. The settings cursor runs after the
typed products have been installed. The oracle keeps the pin's
branches and substitutes recording steps for assignments and
provider calls, with separate flags for the font and staged size.

## Wide hook sites and refusal text

The direct interpreters use offsets into plan bytecode. The public
marked provider also receives a Scope and can supply arbitrary
usize positions. Converting its pc with u32::try_from lost that
domain. The mounted reference confirms that upper bits participate
in the OR with the action id, including when both bits are set.
The active writer now splits the packed result for storage. The
private pair of u32 inputs for explicit write attribution keeps its
original range check. The new provider also exercises every available
action parameter and misses at arity and u16::MAX. K now formats
the router refusal before the borrowed journal line is published.

## Data reads from the evaluator

The oracle extracts all four Image methods from the pin. The
substitute graph, data book, failure lookup and slot provider record
calls. Thirteen queries cross all 256 combinations of data support,
book, address, width, aggregate, read, option and question flags.
The graph method in exact-core/src/demand/bindings.rs checks that
the slot exists before subscribing. The existing K image selection
and read set implement that order. Resource reads must use the
lexical slot path instead. A successful Value read may be replaced
by an aggregate after subscribing. K controls both paths and their
failure precedence. The Rust book and graph still supply typed loans.

The standalone clocks adapter imports the same Image methods through
its own ABI. It still uses its own derived TimeContext equality,
effect driver and boot diagnostic. In the complete session the
shared clock cursor and nested evaluator diagnostics take those
roles. The combined overlay now installs the clocks group's long
key loan provider as well.

## Clock key pages

The previous integration kept a vector of handles to independent
live images for a long locale/zone pair. The combined owner now
requests one bank. K computes the count, seals each page at its
ordinal and stores the previous key length alongside the compact
clock table. The bank is shared by clones. Scratch buffers for
one pair of pages remain in the Rust ABI driver. The compiler's
u32 owner index permits at most 4,294,967,294 continuation pages.
A larger request is refused before allocation.

The integration probe runs the same clock cases against the
stock live_time module and the generated module with both K
libraries linked. Only the probe adds cases. The new locale puts
the first byte of é or ê at the end of one page. A changed
second byte, an unchanged pair, a slash suffix and a return to
compact storage exercise retained names across settlement.

## Curried action frames

The original action loop prepends each caller's arguments to
a growing vector. One dispatch can walk sixteen component uses.
K now keeps the end of each nonempty group on a fixed stack.
It issues the lower and evaluator requests in the original order
and projects outer groups first, with each group's local order
preserved. The provider holds typed Values and moves each one
once into the final result. The pin's combination loop runs with
instrumented lower and eval providers for 27 arrangements of
three ranges, three payload widths and thirteen failure choices.
The mounted forward_bound case checks the actual evaluator.

## Guard settlement across messages

The fixed shared guard interface operates on slices. The native
session retains both sets in u64 arenas. The compiler only lends
bytes from a local arena, so the owner uses binary search and a
backward move for insertion into the borrowed arena. Duplicate
insertion precedes growth. A full destination during copy rolls
back the partial prefix. Only the flag selecting the live bank
changes on publication. CpGuardSet is reconstructed locally since
the native owner cannot retain nested records on this compiler.

The reference extracts the set copy, optional reset, insertion,
redirect and publication statements from pinned settlement.rs.
Each of sixteen runs starts with an actual mounted plan, then
uses controlled membership requests and three staged turns.
The first turn crosses the reset, guard-presence, redirect and
acceptance bits. An accepted turn and an abandoned turn follow
each case. The sorted sets include repeated ids and usize::MAX.
The external provider still evaluates route expressions and
traverses the router.

## Mounted derives

The state table now uses the published CpDerived arena. The
reference extracts Derived, Alias and alias_cell from state.rs
and the pagination branch from state/mount.rs. Eight plans and
slot count combinations exercise out-of-order installation,
misses, cell zero, a repeated cell and usize::MAX. K chooses
the next retained cell and advances the cursor before the
provider calls Turn::retain. The production overlay removes
the old Vec. Two pinned tests require field access, so test
builds project the K rows into that field. Existing graph
construction, lowering and typed candidate values remain Rust.

## Binding refusals

The mounted session uses core_field_unsets_on_refusal from the
core fields port and ce_refused from the evaluator. A wrapped
PathParameter or StringTooLong differs from its bare cause. The
adapter therefore lends only the outer tag, including Reader and
Question, and keeps the original trap available for attribution.
An existing Reader and a SlotValue retain the original fault.
The stock probe extracts the matching and attribution branches
from settlement.rs and supplies a scalar theme callback and field
fixtures. Its outcome includes whether the callback ran. It tests
all 27 outer trap tags, skips impossible successful evaluation of
a resource question and leaves actual style and graph work to
the mounted comparison. Rust still supplies both providers.

## Action write ranges

A separate per-invocation vector had given the callback gate a
copy of the plan's declarations. The K owner now validates the
ranges and stores both tables once. A failed transfer truncates
to the start of its page. Only the complete image grants access.
The stock traces use both actions from the scalar swap fixture
and nine WritesRange values sharing 60 WritesRow entries. The
same extracted Rust callback branches check all four verbs, every
combination of provider flags and declaration absence. The
private tests also force a short arena and malformed transfers.
Rust still projects at most 48 plan words per input call. Two
existing journal mutation patterns gained adjacent context to
distinguish their loops from the new table code.

## Text and list calls

The K action path can lend an argument vector directly to ce_items
and ce_call_text. The append-only heap has 2,310 bytes. The call
uses the current suffix to pack inputs and reclaims it before
copying the result. ce_write_call reconstructs split pieces and
checks the aggregate. Calls that share existing row identities
still need a typed provider. The session and combined builds draw
the same mapping tables from the vendored base text module.
The generated Rust comparison uses the unmodified evaluator,
including its refusal for an empty or dot path segment. A first
build moved the text before constructing a possible search key.
Cloning the join separator fixed E0382 in the generator.

## Packing the mounted tables

An empty native arena reserves 1,024 inline bytes plus its
descriptor. Adding three such arenas for optional tables broke
the original one-row budget. The write declarations would add
another. The owner now partitions one existing arena instead.
Moving a guard candidate also moves the suspended document or
agenda suffix. The interleaving test installs tables out of order,
adds an attachment, stages and abandons or commits a guard set,
resumes a nonempty heap and reads declarations after detaching.
The initial owner build reported LSR1003 when the same call took
an exclusive session loan and read the row count from it. Taking
the two counts before borrowing the session fixed the conflict.

## Dense and sparse evaluator bodies

A product can supply a typed lowerer. A function pointer cannot be
recovered from the opcode alone. The mount therefore transfers only
the two data fields per instruction and keeps the original callbacks
in order. K owns both indexes and the relation between the two spaces
of callback ordinals. Missing derives, empty bodies and the terminal
page of a nonempty body have distinct results. The shared ordering
predicate applies to both evaluator layouts. CpStepSpan.first counts
words even though the externally visible page positions count steps.
The typed projection allocates on lookup. Repeated Rust Rc lookups
can no longer rely on pointer identity. None of the pinned evaluator
callers compares those allocation addresses. The marked callback
checks the step function addresses as well as pc and operand pairs.

## Product-defined action semantics

Interpreting the original wire is valid only when both the lowerer
and evaluator use the standard semantics. A product can replace a
store handler or the result of the evaluator. The reference uses
a different full-width pc for each refusal and checks that no slot
changes. A marked hook still takes priority. The adapter compares
typed function addresses to the standard providers. A duplicated
function with a distinct address can conservatively select the
linked evaluator. The test also checks the standard product still
uses K on the pinned build.

## Resize staging

The same K request order serves both point and environment changes.
The full sample can install geometry in an empty slot and must
preserve even an unusual caller-supplied hinge. A point update
requires old geometry and invokes route_hinge from the unmodified
route/geometry.lsrk to normalize it. A zero-width crease at a
positive x is valid only when it lies strictly inside the viewport.
The reference harness compiles the original resize methods with
recording providers for the turn, data and pane style calls. It
keeps the original core-data sample and route geometry operations.
Trace 182 includes every prefix ending in a refusal and successful
runs with and without a sampled refresh. A plain turn restores
saved styles itself. A settlement delegates their rollback.

## Resize mutation sweep

The initial callbacks and rollback probes did not distinguish an
unrequested restore of an unchanged optional field. The protocol
test now checks exact masks even when the previous and next values
compare equal. It also exercises absent geometry and absent hinge
fields backed by nonzero words. The public Rust projection always
zeros these words. The two remaining equivalent changes are listed
in mutation-survivors.tsv.

## Host book updates

A page exchange can return None even when its new value has
been installed. A surface or facts exchange returns None when
there was no change. K distinguishes these outcomes. A facts
exchange that changes no data can still update the live clock.
On a refused settlement the original data image must be restored
before restoring the clock. The observer retains the exact order
of book calls, demand ids, staged time and post-turn state.
Its first page fixture changed bit 2, which did not change the
declared focus field. Flipping bit 16 exercises both insertion
and withdrawal. The existing public page suite retains the
unsubscribed changes. The first private test named a variable
`fail`, which is reserved. The corrected test uses `refused`.

## Saved modal bounds

The optional pair in turns.rs is only part of the transaction.
apply_column_styles can remove stale groups and change the saved
styles. Reversing a single edit on refusal would lose those changes
to the old image. The adapter lends the complete ordered partition
to shared/panes.lsrk and retains the original provider snapshot until
K consumes the reply. The oracle compiles the original method with
a recording projection to observe the trial map before any filtering.
The public modal calls still use the real projection.

## Live-time commit versus text change

A successful stage with an unchanged label can still advance a
deadline or change the locale. The publication decision must use
the core verdict alone. The recording turn increments separate names
and live generation counters even for unchanged text. Refusals
occur after both images have been staged. The original methods
determine which generation remains visible. A public countdown
checks the real provider and deadlines separately.

## Router reset precedence

A missing router write allows an ordinary action to proceed even if
the router link is absent. A proposed write requires that link. A
failed decode after successful admission only suppresses reset.
The new harness records the original admits helper and reset block
against a recording link and decoder. Each callback appends a digit
so the result checks order as well as the final verdict. The cases
include a stale visit in a second tab and an advancing counter at
the u64 boundary. Public route tests also exercise the mounted path.

## Mutation effects and write order

The mutation callback sees the original submitted write count.
Its optional write joins the tail. Validation runs over the entire
sequence, including values later overwritten by a duplicate slot.
For demands the reference uses map replacement. Refresh dominates
all other tags in the vendored evaluator, so appending refresh rows
and calling the shared stable merge gives the same result. The
scratch destination must have space for every input pair even
when duplicate collapse leaves only three output pairs.

## Numerical calls in value actions

The motion provider and core-eval both use libm 0.2.16. Including
the base angle reduction, scaling and trigonometric kernels with
ce_math gives byte agreement even at the largest finite binary64
arguments. Choosing nonzero initial graph values makes the sign
of a stored zero observable. The bounded range writer uses the
same charge and error path as the provider. The integration check
now requires 201 value calls and 365 stores, up by 33 calls and
61 stores. The six command observations remain mandatory.

## Decimal action results

The two precision bounds differ. A noninteger count of minor units
yields empty text. An invalid precision instead causes a typed
evaluator trap. The generated comparison checks both branches
and forces negative or fractional precision, a digit above each
maximum and the exact boundary. Replaying a text input through
toString also verifies that the original loan survives. A fresh
equal byte string would fail that identity check.

## Refusing malformed turn replies

The price of an independently callable continuation is testing
states the normal provider never emits. The clock request now
separates a busy phase from a nonzero timestamp. The modal tests
use a six-word loan, an exact seven-word loan, the first invalid
group, a no-op retaining its original row count and a rejected
pane edit before staging. The host checks withhold each Book or
DATA flag independently on outstanding calls. The mutation checks
also isolate each control word, width and phase mismatch.

A successful command used to visit Image::command while building
the route /i/7. With decimal formatting available it takes five
K loans and emits the same two arguments directly. A separate
oversized action is needed to continue testing Image::command.

## Loans for canonical plan values

The former size pass traversed an entire Rust Value recursively,
then Value::to_bytes traversed it again. The new walk asks for
one typed loan at a time. It keeps depth, sibling count and
the next index in K. The provider retains the parent references
until K asks for a different path. Capacity is checked before
advancing the cursor. Growth retries the same node. Rejecting a
deep value leaves the caller's preceding bytes intact. This is
the plan encoding, where lists and records are 6 and 7. The
evaluation heap uses 14 and 13, so its retag step still matters.
The new bridge also accepts up to the evaluator's 256 instructions
worth of requests. The value workspace remains 2,304 bytes.

## Revision acknowledgements

The state belongs to the HostPublication supplied by the caller.
It can outlive one session operation, so a private mirror stored
by Session would not work. The upstream core owner is a nine-word
loan. The core adapter in the disposable build uses the upstream
view with two session continuations. The ordinary session ABI
can use the same operations on the same nine words. Distinct
symbol prefixes allow the generated host and session libraries
to coexist. The actual tests use Session::taken and settle_receipt
with zero, one, seven and the maximum revision, a blocking external
reader and both presentation and whole recovery. They compare
every intermediate public flag and the exact acknowledged id.

## Staging the sorted writes

The input to staging is already the sorted final-write map. Retaining
the one-based previous id permits slot zero as the first entry and
catches accidental replay after an accepted write. The reference
probe extracts the original staging loop and clock comparison from
settlement.rs. Two recording providers expose the selected call,
the id, the moved value and the first refusal. Reversing the original
insertion order tests the distinction between submission and staging.
The clock probes include both signs of zero and an unordered pair.

## Shared math kernels

The native table provider imports the same angle reduction,
scaling and trigonometric routines used by the evaluator. The
standalone units need both projections. In the combined unit the
native public declarations satisfy both consumers. The comparison
is by declaration body with only the pub prefix normalized. It
rejects differing constants, records or function bodies.

## Root font before URL validation

The root font loan may remove a command before routing. The stock
probe exercises every combination of product selection, installed
font, font refusal, font retention and route availability. Pairs
of commands surround a removable entry and precede a valid URL.
The result includes the exact remaining commands, which ones were
canonicalized, whether the font staged, its returned size and
every canonicalization attempt through the first failing URL.

## Guard read precedence

The reference extracts the exact candidate and committed reads
from settlement.rs. It records both the value and the ordered
lookup sequence. Each slot can be absent, false, true or unit.
The router and hold index may also alias or either can be absent.
When a candidate contains false or unit it hides a committed true.
A missing router suppresses the hold lookup entirely.

## Design replacement and refusal

The stock probe extracts the two loops from state/hooks.rs at the
pin. The first compares overlapping occurrence, fixed and fallback
ids including the list viewport. The second uses a recording Turn
and typed stand-ins for styles and fields. It compares each call,
the table visible during the turn, the exact fault string in Rust,
and the plan, styles and theme visible afterwards. Cases include
first and second style or field refusal, final core rejection and
successful removal. K chooses the edit order and publication mask.
The host still materializes typed edits and formats errors.

## Root slots on terminal reload

The oracle extracts the CARRY branch of mount.rs. Its test plan
records eligibility, name lookup, structural compatibility and
conformance in order. A non-ASCII query can match several old rows.
The rows include same-width and prefix misses. The first match
wins even if its type or value forces a reset. Cases distinguish
a missing seed, an absent boot entry, a recorded initializer,
an unreported fresh slot and a reported reset. The adapter takes
the data group's existing type projection and the two K checks
from data/terminal_reload.lsrk. The host still lends plan rows and
owns the final old and new values and the public report buffers.

## Guarded and unguarded root execution

The reference runs the entire guarded and ordinary dispatch branch
from mount.rs. Real instruction decoding detects a read of the router.
Recording providers capture the ordered derive, guard, question and
resource calls, the first failure, each final graph value and the
number of carried values. Questions can skip or ask. Kept values
apply in both plans. Only an unguarded boot can overwrite one with
a carried value. The K executor consumes the existing partition and
issues the guard once even with zero vertices.

## Terminal source batches

The adapter previously copied every filter and its end offsets
once per resource. It now projects both lists once. K validates
the complete UTF-8 pool before overwriting any endpoints. The
filter prefix is read-only throughout the pass. Each output goes
at or behind the current resource, whose end was already read.
The reference runs the pinned refresh method with both data flags
on 256 ordered filters including duplicate names, proper prefixes,
Unicode and runner-owned sources. Two resources use the same source.

## Persistent modal bounds

The Rust projection previously rebuilt the sorted bounds map around
each call. The session now keeps the map in its own arena. Positions
are word counts and all valid counts are even. The odd u32 maximum
marks an absent trial so an empty trial can clear every group.
Bounds edits, resize and settlement share this transaction. The
disposable layout adapter reads the selected K map directly. K
prunes stale entries even when the outlet is unmounted. The projection
still supplies the list of active group ids and saves typed properties.

The probe uses the pinned modal turn and extracts the pruning branch
from splits.rs. It observes both the callback view and the final view,
including aborted insertions, replacements, deletions and pruning.
An additional state test places both guard sets and an active agenda
after the map. It checks every suffix word and the agenda position
after rollback. The original standalone map probes stay in the suite.

## Root font selection across turns

The session ABI extracts the same K functions used in the styles
group and the decimal and range checks they call. The joined graph
uses the provider files directly. The layout callback keeps the
root slot handles and the forward flag. The disposable Rust overlay
calls the provider's command adapter with the current K host size.
The settlement cursor requests publication only on success. A later
resize first resolves against its proposed host and publishes just
the host if the transaction succeeds. A share retains its original
f64 bits through repeated host changes.

The Rust fixture extracts Size parsing and resolution, the stage
method, and the host update from the pin. A recording turn captures
the applied body. Two offers around an unrelated command test the
last accepted value, forwarding and refusal order. The probe checks
dispositions and counts. Rust still renders the journal strings.

## Staged split geometry

Once the K pane map was installed, the direct geometry setter still
called column layout with no trial for pruning modal groups. A direct
geometry change now opens the same pane transaction as resize. If
layout fails, K discards both trials and the style provider restores
the typed property snapshot. This also removes the persistent Rust
geometry field. The pinned setter leaves equal geometry alone. The
resize methods still run the edit on equal samples. Their distinct
entry points keep that difference visible.

The probe extracts the original setter and repeats each offer after
a refusal and after acceptance. A recording layout callback checks
which geometry was visible during the turn. The original point and
environment resize methods use a second probe that keeps the same
state over a series of edits. It exercises missing router and state,
missing offers, zero width creases, and the full signed width range.
The outer resize method has its own probe for bitwise point conversion,
core verdicts, and two non-core action errors.

## Modal bank mutation review

The first sweep missed both message and storage invariants. The
expanded suite checks truncated messages and arenas, guard and
agenda movement, and both retained pairs after compaction. Reserving
the trial as a separate step allows the test to supply a nearly
full word count before allocation. The remaining cases concern
pivot choice, even word counts, overwritten initialization, the
equivalence of override presence to nonzero valid dimensions, and
the saturated group boundary. Their source locations and reasons
are in the session survivor ledger.

## Measurement and route header batches

Measurements arrive as an arbitrary IntoIterator. Collecting the
items in the adapter would consume too many on refusal. K requests
one at a time and waits for the edit result before advancing. The
same cursor traverses leaving and entering headers with separate
ordinals, so an id in both lists receives both edits. The harness
uses the pinned public methods and a recording core turn. It counts
iterator pulls, including the final empty reply, and verifies that
even the empty batch opens exactly one turn. Slot generations and
explicitly absent measurements survive the projection.

## Dispatch argument and refusal order

The Rust fixture extracts the pinned dispatch methods and clock
sampling wrapper and lends them a recording handler resolver and
action sink. The comparison records the argument sequence and
whether the handler saw the optional value. Each failure point
includes an argument trap and a distinct ordinary error. Only
dispatch unwraps an event argument error. The fixture also asserts
the sampled time on return. The existing public session tests
exercise the same calls with compiled handlers, including the
AppKit pointer paths. The adapter now holds one typed argument
iterator and a single result loan across all five paths.

## Region position

The mounted loan table already carried a position handle. The
session owns its parent and cut and supplies a typed copy to
the adapter at registration. Core name and text providers still own
the strings. The session requests the two identifier iterators in
order. Name lookup and placement use the same parent generation.
The fixture extracts position and for_each_test_identifier from
the pin. It supplies names with a duplicate across the two sources
and observes the callbacks before and after both kinds of change.

The feedback adapter holds a mutable loan of the window program.
Reading position through a method borrowing the whole region failed
E0502. Reading from the disjoint port field works for this path.

## Layout iterator faults

The first independent sweep changed an uncover request into a
measurement application. Both use a zero selection flag, so the
original projection could not distinguish them for a first header.
The replay now rejects a request to the wrong provider. It also
checks the terminal phase after every refusal and exhaustion.

## MountedRegion layout requirement

The integration test the_window_payload_keeps_the_region_and_prepared_sizes
requires an exact layout on 64-bit hosts. Removing RegionPosition
shrunk the debug MountedRegion by 16 bytes. The field now holds a
typed projection from K op 217 immediately after registration. The
provider uses that immutable projection for placement, feedback and
row updates. Name lookups read the authoritative K position directly.
The restored field also avoids borrowing the mutable window program
to read its parent. The unmodified layout test will check the result.

## Reusing the styles pane provider

The session overlay reuses the styles group's adapter with the
joined ABI namespace. The original operands stay in SavedPane
and the core turn. A probe extracts the pinned apply method and
compares 192 input sets with all eight refusal positions and
success, including the partially updated saved and live operands.
The same probe covers detent token boundaries and saturating
conversion of pixel widths to units. This replaces the Rust
property loop in the overlay. It leaves the allocation and layout
callbacks in Rust and gives no additional rung credit.

## Snapshot reads

Mutation cells use the data group's offset from a zero start plus
the full host start, with an overflow check. This preserves the
host address width. The page case has its own gate. A mounted book
can supply a tail even with DATA disabled. Mutation reads need no
book. Missing failure cells return Value::NONE. The standalone
probe borrows the three original functions, a book with shuffled
page declarations and a graph logging every slot read. Truncated
tables exercise mutation fallback and are excluded from the page
case because the original takes direct indices for all five cells.

## Resource failure messages

The failure reader table is sorted. cp_data_failure_cell from
the data group resolves the graph address. A missing reader,
a nonrecord value and a nonstring detail each fall through to
the book for head failures. Page failures use only their own
detail or the default. The probe extracts the original lookup,
failure_cell and failed_resources methods. It compares all
three resource indices independently, both pagination choices,
multiple malformed messages and the order of returned names.
The Rust callback keeps references to the original strings.

## Book loan ordering

Five extracted public methods run against a book that logs every
request. The raw read can use the graph without a book. On a
settled read a failed head ends the query before a pending or
value read. A pending value requires the comparison with the
stand-in from op 51. The account probe checks an absent seal
and an existing seal before and after the enabling call.
The adapter forwards the mutable borrow only during enable.
The data provider still holds the typed values and seals.

## Visible failure reads

One K continuation holds the chosen target across missing sites
and each node's binding and enclosing region walk. Resource lookup
wins even if the mutation would have succeeded. Each row request
uses the existing failure_visit logic. The pinned probe records
resource calls, mutation addresses, missing occurrences and
evaluation order for direct bindings and conditional subjects.
Typed code, values, contexts and evaluator errors stay in the
adapter. The real component cases also exercise op 68.

## Nested failure observation

A component argument lowers before entering. A derive consumes
its budget before lowering even if it then uses the inner scope.
The delegate's result can replace a successful evaluation only
for settled derives. A refusal from that delegate preserves the
evaluated value. The probe borrows all three original methods,
observes the chain and budget seen in the evaluator and simulates
a child consuming one more step. The caller regains the chain
and depth while retaining that budget charge. The outer query
maps depth and iteration errors to the original bound error and
other errors to a miss.

## Canonical section sequence

The original canonical_encode omits the cached value read when
pagination or a seed requests that omission. The old bridge still
encoded the entire value before asking K to skip it. The new
cursor borrows only the selected cells. The graph probe extracts
the original data block and records each indexed access along
with the actual bytes, work count and book call. A skipped value
uses an empty span while the other cell spans remain mandatory.
The host supplies typed route, timer, book and scene callbacks.

## Action hook lifetime

All six-step installation and clearing sequences run both mounted
and unmounted. A drop probe observes whether a new callback
remains live and whether the old one was retired. An inspection
after every change checks needs_geometry. The adapter holds the
Rc across calls. It retires or accepts it only on a K instruction.
The owner also selects the hook for the evaluator and settlement
notifications. Reading a reused reply buffer must clear both
lifetime flags even when the caller inspects without writing.

### Mounted design edit ordering

Replacing the style decision alone left the adapter in charge of which
binding could trigger a lookup. Op 226 checks the sequence of borrowed
nodes and bindings, lowering, static and dynamic changes and the first
failure. The K cursor reuses cp_style_replay. Constructing the next
typed plan still requires the plan crate's private structure parts.

### Direct slot storage beyond the command budget

The previous packer conflated the command fast path budget and the
persistence depth. K now reports the needed byte capacity independently
of the parent cursor. In the nine new pinned calls, a depth-65 live
value survives set_slots_direct but cannot be reloaded by the plan
persistence reader. This requires a separate live transfer path.

### Live values at the persistence boundary

A live Value can carry a NaN child with a specific payload, either
infinity or more than 64 parents. Refusing any of those changes
the immediate read. K now decodes live bytes iteratively using the
plan pool's existing allocation and release functions. Postorder
instructions also let the adapter rebuild the borrowed public
view without applying persistence policy to it. The original
strict plan decoder and command budget are unchanged.

### Stable pending write positions

Op 229 uses the original Rust method twice, once on the entire
batch and once on each successive prefix. This exposes the view
invalidation sequence, including writes that replace the same id
in one call. The replay compares those positions and a digest over
the final ordered prefix, including all retained tree bytes.

### Live queue and borrowed command views

The special loan map retained complete Rust arguments beyond the
action interpreter budget and on nonfinite input. Op 230 shares the
direct writer's live decoder and stores all argument lists in K.
The existing persistence caller and its exceptional loan tests remain.
The integration check requires zero external loans and a 70,010-byte
argument list read, in addition to the oversized evaluator callback.

### Action result acceptance

Keeping live values in K exposed a separate persistence check for
computed action stores. The plan reader still decides whether to
admit a computed result. Reusing the live view only after that check
preserves the fallback. The adapter now has no Value::from_bytes or
Value::to_bytes calls. The pinned Rust oracle still uses both.

### Omitted slot reads

The emitter skipped a seeded first slot but the adapter previously
fetched it anyway. K now enumerates the requested graph values before
serializing. Op 232 extracts the original slot loop and observes
indexing on the borrowed table separately from output bytes and work.
It covers empty tables and each possible router position through
fourteen slots for every flag combination.

### Action width

The adapter previously conflated plan width with the evaluator's
instruction workspace. A short action on the last slot of a large
plan fell back before K could check any instruction. Dynamic loans
now match the plan. K selects the numeric or mixed implementation
on the final tags and the original program counter is checked on
both sides of the old width limit.

### Initializer ordering and allocation

The first mount pass can carry a checked candidate. The late pass
publishes directly into a reserved cell. The oracle extracts both loops
and records callback order as well as graph, boot and journal effects.
The first integrated run of the wider action path found a one-cell
allocation regression. The adapter now holds the common parent frames,
walk cursor and short write list on the stack. Larger live loans and
write lists still grow on demand.

### Program installation

A failed derive or guard leaves a prefix of the sparse executable
and guard tables. A late failure can leave completed actions.
The probe extracts the original loops and records all attempted
lowering calls, the sparse slot mask, completed counts and timer result.
The K cursor controls the two passes. The adapter lends typed steps,
route metadata and the timer callback. The first K test used |= on
a slice element and failed with “invalid assignment target”. Explicit
read, bitwise OR and assignment compiled.

### Window and keyed setup

The pin asks a kept program for its index before filtering out a
windowed parent. It asks for the contextual fallback only after
finding a windowed parent. The bridge preserves this order, including
the rows callback for a discarded index. The test extracts the
original decisions with typed callbacks recording their invocations.
It uses the original NodeType value and includes independent switches
for the product and property masks.

### Initial binding order

A found rule with no field terminates lookup. Only an absent rule can
reach another provider. A static paint literal terminates before any
evaluator request. The original loop supplied 8,192 combinations
of provider and product flags, including lower, evaluation and style
failures. The Rust probe lends the individual provider replies.

### Publication during layout

The original publication block supplies a theme only for a present
property. A style publication with a missing value must report type
mismatch without a provider call. The control mask can excuse a
malformed property but never a failed style. The harness records
the provider calls, journal, final error, graph target and view.

### Region owner across callbacks

The parent can coincide with the cut. In that case the newly
captured site must be visible to attachment immediately. The parent
can also reappear later. The probe preserves the exact initial
attachment block and stops at the installation provider choice.
It observes the attached owner separately from the final owner and
uses all 64 bits of a slot and generation pair.

### Acceptance between preparation and installation

Live time can stage successfully before the book refuses. A completed
pair can also be discarded at turn acceptance. Op 240 observes the
callback order, the two installed flags and what the delivered-name
provider sees. The original data group provides the DELIVERED bit.

### Launch router

The optional location callback must never run after router refusal.
The probe compares every combination of declaration, link, override,
launch failure, router result, optional location result and warning.
One existing declaration mutation also matched the new router branch.
The extended anchor in mutations.py produces the same change to the
original action writer. All 1,169 anchors match once.

### Presence in the admission map

A count of zero still denotes a present key. A local package may
require data even when the displayed widget declares no resource.
The probe extracts the original needs_data and uses_data functions
and links the public root-font predicate. The K reader and clock
checks compare the full name, including its byte width.

### Candidate initialization order

A kept image can be present without an active work book. A clock
can use host facts even on a product without data. The provider
for account enablement can return an error that the original caller
discards. The harness combines all three cases with initial lowering
failure and records callback order and the private candidate fields.

### Modal carry

The data group filter consumes integer ids. K now performs the
byte comparisons for the session, preserving empty strings, UTF-8
and repeated names. The bridge borrows only the selected literals.
The probe compares 5,488 combinations of semantic tags, style
bindings, ids, dynamic values and node boundaries. Duplicate
entries are checked before the session applies its normal show rule.

### Initial root derives

The root projection and direct instruction return different encodings.
Keep the optional resource offset until cp_rows_alias and preserve slot
zero as a valid destination. The replay compares the original derive
closure with K requests, including the point where journal effects become
visible even if graph source creation fails.

### Launch setup

The actual launch can supply a layout environment without an inset
link. That path skips both inset callbacks. Keep the environment
choice inside the inset gate and exercise all link combinations.
Use the same admission K for session detection and driver selection
as the admission writer. The adapter retains the typed layout engine.

### Work observed during rollback

A rollback takes the journal before it walks the reverse stream. The
pinned push-back example sets a leading inset and leaves exactly one
read available. Checked failure in the next read must leave the new
inset visible. The new loan distinguishes one atomic clone from several
unit reads and makes failure sticky through the last pop. Separate
wide references avoid expanding any previously published record.

### Avoiding incorrect page lengths

A forward LoadDerive must remain a wait. A length call at the end of
an enclosing map measures the map result. Use the rows decoder's
nested end positions and its field bias. The launch comparison checks
a direct resource and its flattened field in one body, then changes
ownership, settlement and the derived element type independently.

### Compiled products

Apple selects link metrics before overriding host typography on iOS.
Keep the full Column variant independent of the metric ramp index.
The latter collapses Material and Terminal into Web. Generic Android
and Apple builds can also admit a different set of features from the
generic engine selection. Preserve the actual masks and compiled key
through support, row matching and lifetime checks. A separate holder
survives the admission cursor clearing its private fields on refusal.

### RootSettings snapshots

The host installs its Arc on the admission. A mounted session keeps
its own reference. The test replaces the admission reference between
mounts and verifies the previous store still serves slot zero, rejects
a reply from the new provider, suppresses failed saves and releases
the two references separately.

### Carried resource selection

The stock iterator stops at the first key match before testing the
payload. The comparison uses the extracted match_carried_resource and
records the four callback counts as well as the chosen row. Include
signed zero, NaN payloads, unequal UTF-8 bytes and names that are
prefixes, absent rows and repeated matching keys.
