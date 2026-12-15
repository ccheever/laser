# Store web study

## CRC baseline

[observed] Commit the raw samples in [oracle/bench.txt](oracle/bench.txt).
One input allocation of 1,048,576 bytes feeds both implementations. Both
have scalar state and static tables, no heap work inside the checksum.
Nine alternating pairs of eight calls gave median K 17.91 ms (range
17.87–18.47), Rust 4.02 ms (4.01–4.04). Rust repeats ranged from 4.01
to 4.04 ms. The combined Linux process high-water mark was 10,752 KiB
including the harness and launcher. This cannot separate per-arm RSS.
Rust slices by eight here. K uses one byte per step via the generated
ABI. This baseline does not justify replacement.

[observed] The oracle takes SplitMix64 directly from native/crc_tests.rs.
The first 84 tests sample alignments and tails, the 13 and 512 split
points, and all ten splits of the CRC-32C check string in checks/run.rs.
The latter uses the test's literal expected CRC. Three out-of-band edits
swap the polynomials or lose the preceding prefix. K owns the ROM tables,
stream state and update. This slice does not establish hardware selection,
full alignment coverage, observation or persistence. Failed setups before
the first run were a Cargo path one level short and counting lines without
the brief's final empty field. Both were corrected.

[observed] The api and files K implementations were available locally.
No extra dependency port or base helper was needed. The joined module
uses fixed-width lengths and byte counts following LLP 0041.004. Lean
counts include both vendors. They cover checked sites, not CRC results.

## Headers, entries and projections

[observed] On compiler dc92ac9b the joined module verified on both
targets. Vectors now include the eight LATER pairs from checks/headers.rs,
cuts through the checksum, wrong identity and kind, six admission inputs,
empty and deleted values, overlong and reserved keys, dirty padding and
both manifest log orders. Private helpers use the original format.rs
and format/native.rs via scratch links. Public operations use the locked
crate. The 16-table Castagnoli update consumes one 16 KiB work area per
active builder, with scalar tails. No separate performance claim.
The compiler's integer field imports cannot transport SwSlot with its
nested references, boolean fields or the signatures of the providers.

## Slot selection and integration

[observed] The native root and head fixtures come directly from
heads_tests.rs and tests/native_parts/layout.rs. The differential checks
exercise all six named tests in those files, including the three defective
read rules, a damaged root and resealed count 137. Added cases cover
tie rejection, missing durable generations, equal-end classes, maximum
counters, unhydrated list references and two files for two segments.
The ABI exposes a seven-word decision and optionally all decoded slots.
An ordinary failure leaves output private. K checks the slot before
trusting the nested layout, preflights inline counts and emits the
little-endian fields and both sums. The list provider supplies sorted
overflow numbers. Cases with arbitrary malformed hydrated trees remain
outside the contract.

[observed] A combined sw_read_layout missed a Lean cutpoint. Moving
the three output regions into two helpers after the length tests
fixed verification. The narrow import trial cannot replace this join.
An unrelated probe for a CRC intrinsic exposed silent zero emission for
an undeclared call. The replay now checks bare calls against declarations
and the four builtins used here. Both issues are recorded in lane
BLOCKERS.md. No compiler files changed.

[observed] The integrated test overlay is a copy in scratch. The
adapter replaces selected bodies before Cargo compiles either target.
It allocates ABI loans and Rust result vectors, maps reason strings and
projects fields. The original directory and jobs still run. The same
350 web and 106 web-host checks passed before and after the first
codec substitution. The 141 ignored cases include hourly workloads.
These comparisons cannot certify the full store or production speed.

## Slicing and manifest recovery

[observed] The test join now checks 2,408 length and alignment pairs and
two 1 MiB inputs, the three-part update and the byte meter. The large
vectors generate the same seeded bytes in 1 KiB chunks. The native
Rust tests also issue contiguous loans. The architecture detection
check still uses Rust. On this x86-64 host IEEE CRC uses eight tables.
The [new samples](oracle/bench-eight.txt) put K at median 4.13 ms
(4.11–4.15), Rust at 4.04 ms (4.01–4.13) and Rust repeats at
4.01–4.05 ms. The combined peak stayed at 10,752 KiB. Only the CRC
workload changed implementation. This says little about end to end I/O.

[observed] The private manifest oracle now uses the original source
and the four format-1 fixture pairs. Checks compare requests, read
lengths, refusal causes, generation, run order and the full emitted
slot. Cases include failing either length or read, bad padding, repeated
generations, absent slots, future headers and reserved counts. A private
test submits an old token and a wrong reply length. In the first join
Rust reported `could not find write_span in the crate root` and K
reported `[LSR0105] binary operands have different integer types u64 and u32`.
Reexporting the original macro and widening the absent index repaired
the harness. All 331 cases passed on three arms and Wasm, 63 source
edits were refused and 506 of 830 sites approved on each target.

## Frames and certification

[observed] The open path now distinguishes losing a truncate of dirty
bytes from failing to certify the final length. For the former, NoSpace
is an open failure during repair. For the latter the verified prefix
is available without a writer. The differential tests compare both
requests and final fields. The new page and frame vectors include
counter exhaustion, an unsealed short unit, page splits inside prefix,
payload and trailer, a record spanning three units, and seeded byte
strings. The processor test now passes the feature bit to K to select
the IEEE form. No AArch64 instruction was executed on this machine.
455 checks passed on three arms and Wasm, 82 source edits rejected.
Both targets approved 611 sites of 963. The integrated suites passed
456 tests with 141 ignored, including all three active allocation tests.

## Replay reader

[observed] The adapter no longer compiles the original Reader, Record or
Prefix implementation. The K reader selects an aligned candidate first,
then an adjacent one, then looks for a broken chain. It checks continuation
padding, checksums the record, copies each edit directly to a row loan,
computes keep and probes later units for evidence of missing flushed
data. It bounds untrusted large records to a moving window. The adapter
implements K's resize, carry, read, table and row requests. Ordering
gathered rows remains a separate provider. Three window traces exercise
the 256 KiB span, retained suffix, growth and a short extent.

[observed] The first comparison of row bytes reported
`{"ok":false,"passed":506,"failed":3}`. The failing names on all arms
were test_sw_scan_41, test_sw_scan_43 and test_sw_scan_46. These three
upgrade fixtures all reused an earlier buffer after a large edit had
received its own. Flattening buffers in allocation order permuted the
edits. The oracle now records calls at the Rows::gather boundary before
delegating each to the original Rows implementation. It compares count
and a CRC-32C over delivered entries, including headers, in order.
This digest can miss collisions. The original integrated tests check
the recovered values and order independently. After correction all
512 cases passed on three arms and Wasm. Each target approved 783 of
1,306 sites, with 523 residual. All 98 seeded K changes were refused.

## Observation

[observed] The first integrations counted public CRC calls but omitted
the work inside a K codec. The new read-prefix predicates are shared
with the byte meter. The original host thread-local cell supplies its
previous count and stores the result. A corrupt checksum costs the full
enclosing scan. An invalid version or dirty padding costs none. These
counts are tested on 49 header, unit and slots inputs, plus totals by
read form, corrupted table entries and checksum finalization. Accounting
rechecks the small prefix in observation builds. No time comparison was
made on this path. Portable checksumming is used by K. Processor
instructions in format/native.rs, span timing and thread-local storage
remain platform concerns. The native adapter was tested on x86-64 only.

[observed] The observation join passed all 568 three-arm tests and
568 Wasm tests. It rejected 106 seeded changes. Both targets approved
799 of 1,330 sites. Integrated counts stayed at 456 passed, 141 ignored.

## Row storage and ordering

[observed] The nonempty row owner now follows the reference policy
for growing buffers, isolating large values, finding the insertion
leaf, and appending or bisecting a full leaf. The merge retains a
six-word handle until adjacent rising runs have been merged, then
publishes four-word handles. Equal prefixes request the two full keys.
The first eight bytes alone cannot distinguish short keys with zero
suffixes. Examples exercise nine and ten zero bytes, tombstones, equal
keys, a full leaf at both ends and on either side of the midpoint,
alternating front and back cursors, repeated overwrites, deletes,
and deterministic keys from tests/checks/rows.rs.

[observed] The initial integrated failure was
`checks::tree_law::opening_a_run_costs_the_same_at_every_size`.
Cargo printed `346 passed; 1 failed; 100 ignored` and
`"an open of a log with no record built a replay's checksum tables"`.
The two traces reported 8 allocations, 1072 and 1712 bytes held.
The limit is seven allocations. The extra allocation came from a
one-element key histogram on an empty open. K now returns the required
histogram length directly, including zero. The same suites then passed.
The pre-fix log is in lane scratch/failedtree.log.

[observed] Returning a borrowed key from the K test helper triggered
`[LSR1002] ... returns a second-class view without exactly one project
root parameter`. Adding project gave `expected parameter or edit
parameter`. Returning SwRange instead lets the caller take the loan.
The histogram loop used a division as its end and verify reported
`scan.function 181 failed Lean cutpoint check`. Binding the quotient
to a local worked. The check now also scans for duplicate definitions
and unresolved methods and reserves 1 MiB of stack for Wasm tests.

[observed] All 589 cases passed on all three execution arms and Wasm.
The 126 source edits include 20 in group B. On each target the joined
module had 1,003 approved sites out of 1,759. The unmodified ordered-map
suite applied the full 8,000-edit stream to both insertion paths,
including the 5,000-edit replay prefix. Laser test uses smaller windows
from its key generator and independent split, merge and cursor cases.
Four hourly open and replay workloads passed separately. The active
suite leaves them ignored in its own totals. No performance inference
is made from the scheduled tests on this shared machine.

## Native planning and cutting

[observed] The reference plan gathers connected components of
inclusive key intervals. Per-input start and end indices avoid sorting
a separate result list in K. The supplied key slices last for one
comparison. Plan vectors check every returned step, callback order,
pinned addresses, family fences, touching intervals and gaps. The
Rust oracle suspends and restores between steps. For cuts it suspends
after each row or move before draining the output. The cases include
the three pairs of original and repacked lengths from native_parts/jobs.rs
with one-byte keys retaining the same gap and family order. The original
test still supplies full keys in integration. In all, 25 plan traces,
12 family lookups, a limit check and 36 cutter traces passed the three
arms. The original integrated job and fill suites passed 19 cases.
No independent bound on callback latency or retained Rust queue capacity
was measured. K grows no private heap on this path. Its requests can
require host-side growth.

## Part pages and integration

[observed] The page oracle uses the memory provider and key generators
from tests/native_parts. It compares all bytes of pages built for one,
41 and 42 parts, checks decoded metadata and exercises both directions
at inclusive and exclusive bounds. The 42-part case needs a parent.
Five separate sums cover delete stretches crossing part boundaries.
The extraction first failed with `ValueError: substring not found`
because the marker did not match the model file. The corrected marker
selects the original key generator.

[observed] The depth mutation first survived with
`{"ok":true,"passed":6,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"]}`.
Changing a populated leaf to level 33 also gave it a malformed inner
payload. The new input is a checksummed level-33 page with zero entries.
The unmodified reader still rejects it. Only the depth check prevents
publication in this case.

[observed] The first 663-case Wasm build failed with
`error: wasm32 Lean certify gate failed (10440/12309 sites Lean-certified)`.
A separate scratch experiment overwrote the joined library during that
attempt. Its site totals were discarded. Verification of the test
source named sw_test_plan and sw_test_cut, then sw_test_table on
the 759-case input. Factoring inner loops into small helpers made all
three verify. The runner now checks source identity before verification
and again after integration. The joined code preserves the original
Rust table traversal, page cache, rewrite and I/O orchestration.

[observed] All 764 cases now pass on the three arms and on Wasm.
The 164 mutations include 16 table changes. The overdeep page catches
the depth change once. Both targets approved 1,340 of 2,445 sites.
The integrated store passed 347 unit and three allocation tests, the
dependent passed 106 and the four scheduled cases passed separately.
These include 12 original table tests, 11 header cases and four
reserved-count cases. Header and reserved-count replay counts here
come from the original Cargo suites. The differential harness uses
their header forms and count boundaries. It does not encode complete
directory operations. The native tables suite also compares 33,608
offset and length pairs against the selected checksum provider on
this host. Independent processor instruction coverage is limited.

## Native groups

[observed] The first private packet build failed with
`error[E0308]: mismatched types`, `expected original::Ids, found
exact_store_web::native::Ids`. The two modules use the same Rust
declaration. Passing the three fields explicitly resolves their
distinct nominal types. The first replay helper then failed with
`[LSR1003] aliasing conflict on s: cannot acquire Shared access while
Exclusive lock (from 195877..195896) is active (Law 1)`. Reading the
required data size before taking the exclusive loan made it legal.

[observed] Original test functions supply identities, engine pages
and record inputs. The packet oracle includes the private Rust reader
from the pin. It compares accepted tags, origin, session, logical
position, end, every payload byte, failure and CRC work. Other vectors
compare the two physical host frames, continuation and fill, covered
end, copy behavior around 65,536 bytes, reservation, debt before and
after a successful barrier and forced close. The largest record cases
also run through the unmodified Cargo tests. A direct vector for an
uncopied barrier starts at the end measured by Rust to avoid carrying
an extra 64 KiB of payload through every engine.

[observed] On dc92ac9b the writer and packet build reached 849
three-arm and Wasm cases and 206 rejected edits. The main integration
passed 456 tests and the scheduled cases printed
`4 passed; 0 failed; 0 ignored; 443 filtered out`. The compiler pin
changed during the latter. The runner stopped at
`oracle/extended.py, line 25, assert evidence["compiler_pin"]==(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip(), AssertionError`.
The provisional file was set aside in scratch/ninth-evidence-unpublished.json.
The runner now holds provisional evidence in scratch and publishes it
only after the final pin check. On 378c10b8 the unknown-call reproducer
gives `[LSR0102] Error line 3:2 (47..69): unknown K function sw_undefined`.

## Chain recovery

[observed] Keeping physical offsets in the copy probe avoids a heap
copy per candidate. The bridge supplies a bounded payload loan, a
cache pair per physical unit, up to 1,024 retained descriptors and one
output descriptor per possible frame. Each nonempty frame occupies
at least 65 physical bytes. This deliberately reserves for the worst
case. It can cost more memory than Rust for sparsely populated files.
The timing baseline is for checksums alone. Callers give K an immutable
log up to the portable slice bound and discard all temporary storage
on failure.

[observed] The first change to the FromOrigin refusal survived with
`{"ok":true,"passed":8,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"]}`.
The reduced log had a good group copy. Corrupting the corresponding
byte in both copies leaves the named segment untouched and causes
the seeded origin walk to fail as in the original 40,000-byte case.
The new vector checks the Rust refusal and catches the edit. The
original large case also runs intact through the integrated library.
The separate record projection case inserts an empty segment between
two populated segments.

[observed] On 378c10b8 the joined library passed all 873 cases on
the three execution arms and Wasm and rejected 227 changes. Each
target approved 1,723 of 3,114 sites with 1,391 residual. The original
347 store unit tests, three allocation tests, 106 web-host tests
and four separately scheduled tests passed. The original group file
contributes 11 tests. Digest-only comparisons are unnecessary for
the reduced chain cases. Each checks every logical record byte, the
engine pages, group starts, error or end, flags and amount summed.

## Pending parts and page traversal

[observed] Extracting the private table tests into the public vector
binary first produced `error[E0433]: cannot find module or crate
rawtable in this scope` and then `error[E0616]: field seed of struct
exact_store_web::native::parts::table::Table is private`. An integration
test built the benchmark too and failed with `error: linking with cc
failed: exit status: 1` and `rust-lld: error: undefined symbol:
laser_sw_crc_eight`. The library test now imports the pinned table
under cfg(test) and records its results separately. The public binary
keeps using the dependency. A joined name collision gave `K line 5086:
sw_test_merge mutates src. Use edit src: at the call`. The leaf test
now uses sw_test_tree_leaf. Logs are scratch/treetest2.log through
scratch/treetest5.log.

[observed] The focused run passed 49 cases and detected 33 edits.
Coverage for a replayed file now requires the original count of
test functions to agree with the union of active and separately
scheduled cases. The evidence records the names. This check covers
execution. It does not show that K owns every operation in a case.
The table adapter still recurses between pages and sums key capacity
before asking for the decoded page's charge.

[observed] The 922-case join passed the three arms, rejected 260
mutations, passed Wasm and ran 347 store, three allocation and 106
dependent tests. The compiler changed from 378c10b8 to 2f0700f0 during
the mutations. The run ended with
`assert proof["compiler_pin"]==pin.read_text().strip()`,
`AssertionError` in oracle/run.py line 273. The evidence file stays
at the earlier checkpoint pending a clean join.

## Run index, cache and pointer rows

[observed] The first 182 focused page, point and open cases passed on
378c10b8. Its scratch integration passed 347, three and 106 cases.
After the pin changed the compiler diagnosed
`[LSR0102] duplicate constant SW_RUN_HEADER`. The open error originally
shared the header length's name. Renaming that error to
SW_RUN_DAMAGED_HEADER removed the collision. The aggregate check also
rejects a repeated definition before running any vector.

[observed] With the cache and writer the first 211 cases passed natively.
The Wasm build reported `error: wasm32 Lean certify gate failed
(3639/5537 sites Lean-certified)` and `dtest.sw_test_index (function
357), declared on K line 5649: Lean cutpoint check failed. Function
not proved. See the loop on K line 5658.` Moving the same leaf loop to
sw_test_leaves allowed the build and all 211 cases ran on Wasm. With
the pointer cases the three arms passed 279 focused cases. Logs include
scratch/dprobe5.log, scratch/dwasm1.log and scratch/dwasm2.log.

[observed] K regained the reference-bit array and hand used by the
cache. It directs insertions and removals of Rust page pins. The
focused cache trace compares every bit, offset, charge and hand
after each operation, including trim to zero and failed admission.
The run opening vectors compare requested offsets, lengths, fields
and exact refusals from the pinned Rust module. The pointer replay
extracts the original two-row block fixture. The split writer cases
compare all emitted bytes. They use repeated keys to stress placement
alone. The original integrated writer tests supply ordered rows.

[observed] On 2f0700f0 the joined run passed 1,201 cases in all
three arms and Wasm, rejected 335 mutations and passed all 456
ordinary and six scheduled Cargo cases. Final publication failed
with `OSError: [Errno 18] Invalid cross-device link` from scratch/web
to the checkout (scratch/twelfthjoin.log). A first attempt to
repeat publication alone lacked the temporary process variable
(`NameError: name 'p' is not defined`). Checked the successful
Cargo result, source and vector hashes and replay inventory again.
The committed evidence matches the completed run byte for byte.
Publication now stages the final JSON beside its destination.

## Quota and maintenance

[observed] The first reservation vectors reported `[LSR0002]
expected binding name; found \`out\`` (scratch/gprobe2.log). Renamed
that binding. The level threshold compiled for native but failed
on Wasm with `undefined symbol: __multi3` (scratch/gprobe6.log).
The second adapter attempt stopped with `RuntimeError: see
gprobe6.log`. The lane blocker contains the reduced guarded product.
For a nonzero ratio and a length below u64::MAX the equivalent
comparison divides length by ratio. At u64::MAX the saturated
threshold always fits.

[observed] merge_deletes and route_held each survived their first
96 route cases with `"ok":true,"passed":96,"failed":0` in
scratch/gmut1.log. One new two-run case crosses the delete threshold.
A three-run case applies pressure with a merge reservation. Each
mutation now fails a case. All 215 unmutated focused cases passed
on the three arms and Wasm. The scratch integration with policy
passed 347 store, three allocation and 106 dependent cases,
with 141 ignored. The integrated passes exercise other Rust paths
as well. The maintenance state machine is still a separate task.

## Batches and scan merge

[observed] heap_stop survived the first eight inputs with
`"ok":true,"passed":8,"failed":0` (scratch/hmut1.log).
The last two remaining keys were equal. Two additional descending
inputs with distinct minima both reject early termination. One
has two items, the other seventeen. The range vectors include
126 pairs of bounds and limits and 180 forward or reverse
histories over live, frozen and two persisted generations.
The 538 combined policy and read cases passed in all arms and
Wasm. The first aggregate name check stopped with
`AssertionError: duplicate joined definition` in
scratch/thirteenthjoin.log. Both suites had a test_sw_bounds_0.
The read suites now use readbounds and readscan. The inventory
reports any duplicate names directly.

[observed] The H scratch adapter passed all 456 active tests.
Seven further scheduled cases passed in scratch/extra7.log.
The writer comparison reports differences through stdout and
does not assert byte equality. The upgrade results alone do
not establish it.

[observed] The 2f0700f0 join passed 1,739 cases in each arm and
Wasm, with 438 rejected mutations. Both targets approved 2,667 of
4,403 sites. The active integrated run passed 347 unit tests, three
allocation tests and 106 dependent tests. Thirteen of the 141
ignored cases were run separately and passed. The file inventory
matches 46 rows at rung 3, including eleven partial sources. See
scratch/fourteenthjoin.log and scratch/web/extended.log. Cargo
waited for the scratch target during concurrent development
and rebuilt the overlay before running the scheduled cases.

## Lease and commit histories

[observed] The 658 focused cases include the earlier policy and
read vectors. The three arms and Wasm passed, as did 347 store,
three allocation and 106 dependent tests. All 43 added seeds were
rejected. The recorder compares the guard counts and published
pairs after claims, failed claims, release and repeated records.
It asks Rust for the outcome of an append at the last two sequence
numbers. Other cases inject a lost writer and refused write or
flush, check event order, and repeat a commit after sticky failure.
See scratch/lprobe3.log, lmut1.log, lmut2.log and labi1.log.
The traces cover zero and one inline slice. The longer histories
in the real store also check a host allowance changing in flight.

## Native job and read cases

[observed] scratch/iprobe1.log reported 892/898 passed. The six
failures were test_sw_readbudget_11, 21, 22, 28, 77 and 84. The
first had one byte of credit. Rust admitted the byte and consumed
it, so a second admission failed. The original recorder compared
that second result against the first credit. It now captures both
admissions and the exact read count including the header. 907 cases
passed on all arms and Wasm in scratch/iprobe2.log.

[observed] After adding remaining-work fractions, decoded pins,
read windows and range bounds, 1,172 cases passed on all arms and
Wasm. The 81 added mutations failed their suites. The integrated
run passed 347, three and 106 cases, with 141 ignored. See
scratch/iprobe3.log, imut1.log, imut3.log and iabi1.log. The cache
test recorder uses the original page constructors. The native job
recorder attaches observers to private Rust modules in scratch and
uses a host with an initially empty native layout. Window probes
compare actual read cost and suffix reuse. They do not model a
crash in the host or cover every native maintenance path.

## Native block cache

[observed] The reference uses two trees. K uses an indexed hash
table and two links per pin for the eviction order. Ten histories
of 85 operations deliberately collide aligned keys and compare the
first and last addresses, hits and live counts at every step.
The other vectors use the Rust allocator rounding and the original
two-pointer fixture through its checked and raw cache transitions.
All 59 focused cases passed on the three arms and Wasm. All 17
mutants were refused. The active integrated run passed 347, three
and 106 cases including all six private block cache tests.
Logs are scratch/bprobe1.log, bmut1.log and babi1.log.

## Opening and destruction

[observed] The 26 focused traces passed on all three arms and
Wasm. The 20 changes to the decisions were refused. The two Rust
packages passed 347, three and 106 cases with 141 ignored. See
scratch/oprobe1.log, omut1.log and oabi1.log. A separate run
of eleven scheduled tests passed in scratch/extra11.log. These
exercise interruptions during maintenance, full disks, long
keys and the number of runs. The scheduled check now requests
24 cases in all.

## Joined directory and native cache check

[observed] At compiler 2f0700f0 the full check passed 2,458 cases
on native optimized, native with ASan and UBSan, Pilot and Wasm.
The 599 mutations all failed their corresponding suites. Lean
approved 2,976 sites and retained 1,902 checks on each target.
The ordinary Cargo run passed 347, three and 106 cases. Of the
141 ignored by default, 24 passed in a separate run. Coverage
at this point is eight complete and 16 partial sources and 34
replayed test files at rung 3. The other 39 remain at zero.

## Detached reads and part walks

[observed] LSR0102 caught a duplicate sw_test_gather in the
recorder (scratch/vprobe1.log). With the helper renamed,
detachedDeductions survived the first 50 plans. None exhausted
the budget after paying for one gap. Three 1,024-byte values
spaced 4,096 bytes apart under an 8,192-byte total made the
second gap unaffordable. The added trace refused this mutant.
See scratch/vmut1.log and vmut2.log.

[observed] The 74 detached cases and 174 walk and encoder cases
passed on all arms and Wasm. All 27 and 24 mutations respectively
were refused. The scratch join passed 347, three and 106 cases
including four private advice tests. See scratch/vprobe3.log,
xprobe1.log, xmut1.log and xabi1.log. The walk recorder builds
original encoder images and calls Chain::fill in both directions.
For the forwarding and read credit decisions it also checks
individual branches using the original bounds and budget helpers.

## Observer and run-file list

[observed] The deterministic recorder supplies a clock to the
original read and write observers. The first compilation omitted
std::mem in that namespace (E0433, scratch/yprobe1.log). A literal
backslash in generated format.rs:124 stopped the first profiling
build (scratch/yabi1.log). After correcting the imports and the
newline, the observer passed 26 cases on all arms and Wasm.
The 12 mutations were refused. The observe feature passed 348,
three and 106 cases, including the hardware checksum assertion.
See scratch/yprobe2.log, ymut1.log and yabi2.log.

[observed] The file-list recorder exercises the original page
encoder, validator, packing and regrouping at both capacities.
All 79 cases passed on the three arms and Wasm and all 21 changes
were refused. The ordinary suites passed 347, three and 106 cases.
See scratch/zprobe1.log, zmut1.log and zabi1.log. The earlier
scratch/extraV.log passed 28 further scheduled cases in 456.92 s.

## Cleaning and sliced merges

[observed] Calling tail directly on a byte literal in a generated
test gave LSR0107 in scratch/qprobe1.log. Named slice loans
compiled. The first 79 cleaning inputs did not distinguish the
absolute limit from the dead-byte ratio. A file with 1,000 used
and 750 live bytes under a seal of 100 refused cleanOver. See
scratch/qmut1.log and qmut2.log. The resulting 103 cases passed
on three arms and Wasm, the 20 mutants failed, and the normal
Cargo run passed 347, three and 106 cases in scratch/qabi1.log.

[observed] The 54 scheduled cases from churn, emptied, jobs and
owed passed in 251.45 s in scratch/extraZ.log. Six were also in
earlier runs. Together scratch/web/extended.log, extraV.log and
extraZ.log cover all 100 distinct ignored web cases. This is a
union of runs on successive overlays. The repeatable check now
requires a single run of all 100 on the same overlay.

## Write queue and movement

[observed] The original 69 vectors passed with two surviving
mutations. Omitting the completed part length from the next
admission and granting the light allowance to a bulk commit
were both missed. A 15-byte value followed by ten bytes of part
and another ten-byte value crosses the 30-byte stop. A file of
20 MiB referencing 1 MiB distinguishes the slack for the two
commit classes. These cases brought the focused set to 72,
passing all arms and Wasm and rejecting all 33 changes. See
scratch/rprobe1.log, rprobe2.log, rmut1.log and rmut2.log.

[observed] The integrated movement overlay passed 347, three and
106 ordinary cases and ignored 141, including the scheduled host
tests in a separate run. Native Lean approved 3,224 sites of
5,254. The aggregate inventory at this step maps all 97 files,
with eight complete sources, 28 partial sources and 61 test
files including seven helper modules. This is coverage of
paths through K. It does not show replacement of the crate.

## First evidence for the entire inventory

[observed] On compiler 2f0700f0 the joined run at 7bd37458 passed
2,986 vectors on the three arms and Wasm and rejected 736 mutations.
Native and Wasm Lean each approved 3,224 sites with 2,030 residual.
The ordinary Cargo run passed 347 store, three allocation and 106
host cases. The separate scheduled run passed all 100 ignored store
cases in 763.61 s. With observation enabled, the ordinary suites
passed 348, three and 106. The 41 host cases ignored by default
were outside this gate. Per-file evidence identifies the cases,
including the observation-only test and consumers of seven fixtures.
Of the 97 files at rung 3, 28 still have Rust implementation work.

## Staging, page pins and independent controls

[observed] The reference failed at budget.rs:97 on a repeated leaf
reference in the private job recorder. The first page used file 9,
offset 4096 and 4,160 bytes of credit. The second matched a pin.
Popping the stack required a mutable borrow inside the lifetime of
the immutable lookup. The result was `RefCell already borrowed`.
This establishes a failure on the constructed state. It leaves open
whether normal publication can produce that state. The recorder
checks the diagnostic, pin count, pending count and top reference.
The adapter preserves earlier checksum and level errors.

[observed] A loop in test_sw_jobpin_21 failed the Wasm Lean cutpoint
check on line 8670. Extracting sw_test_job_pages retained the same
trace and passed. See scratch/sprobe3.log and sprobe4.log. Sorted
page insertion would shift the preceding entries for each descending
key. The replacement uses collision chains with stable handles and
geometric growth. The recorder deliberately puts distinct pages in
one bucket. A broken chain and a broken rehash both fail. The final
focused run passed 289 cases and rejected 27 mutations in
scratch/sprobe6.log and smut4.log.

[observed] A separate scheduled host run passed 41 cases in 1,279.24 s
in scratch/extraHost.log. It used the preceding overlay. The joined
gate now discovers the scheduled inventory in both ordinary suites.
The isolated negative control in scratch/sunit2.log made the native
checksum parity case fail after 347 ordinary library tests passed.
A million generated codec trials passed in scratch/sgen1.log.
This optimized native pass covers more byte combinations than the
fixed replay and does not run on the other targets.

## Profiling, batch requests and inventory

[observed] The clock and write recorder passed 29 focused trials
and refused 31 mutations. The Rust projection of 67 jobs under
the deterministic clock agreed, including driver ordering,
published sizes, per-cause totals and row callback counts. The
first batch recorder triggered LSR0102 for duplicate names
test_sw_requests_0 through test_sw_requests_11. The requests
suite already belonged to the directory. Using pointbatch gave
198 passing trials and 12 rejected seeds. Seven opening traces
with different host layouts rejected six more. See scratch/tprobe1,
tmut1, tchecks1, treadprobe1, treadprobe2, treadmut2, tretireprobe1
and tretiremut1 logs. No implementation fallback was needed.

[observed] The integrated version in scratch/tabi1.log approved
3,424 of 5,567 sites on both targets and passed the ordinary and
observation-enabled Cargo runs with 456 and 457 cases respectively.
The scheduled suites and the joined replay are separate gates.

## Block charges, list placement and appends

[observed] The block cache replay passed 69 cases and refused 19
new mutations. Charges use the Rust ABI's slot widths supplied by
the host. These logical charges do not measure actual resident
memory. The hash table retains capacity after eviction.

[observed] The overflow cases compare files listed by the actual
publication, membership probes, callback order, page reuse and
the boundary at a quarter leaf. They include 600-file reads and
a tree with a correct checksum and incorrect child separator.
The first 56 cases rejected 24 mutations. The additional four
separator and six live-byte cases rejected two more.

[observed] The first 31 append cases missed changing the fresh
file predicate from at most 4,096 to less than 4,096. A 5,000-byte
append at 4,096 under a seal at 8,192 distinguishes the cases.
All four spare combinations reject the change. The revised 35
append traces and ten extra list cases passed all three arms.
See scratch/uprobe1, umut1, mprobe1, mmut1, nprobe1, nmut1, nprobe2
and nmut2 logs. Native and Wasm verification approved 3,583 sites
of 5,794. Cargo check passed against both observed and ordinary
test targets in scratch/nabi1.log. The full replay runs separately.

[observed] The first full join at 5c6f9068 stopped before the
compiler with `AssertionError: ['sw_test_members']`. The two
recorders for part planning and file-list membership had given
their helpers the same name. The list helper is now named
sw_test_list_members. Both recorders stay in the join.

## Combined scheduled suites

[observed] The 172df6c3 scratch copy passed the full scheduled run
of both packages for the first time in one command. The 100 store
cases took 396.69 s and the 41 dependent host cases took 724.63 s.
The profiling run passed 348 store cases, three allocation tests
and 106 host cases. The ordinary run passed 347, three and 106.
The extra observed test checks the processor checksum span.
The trace is in scratch/seventeenthjoin.log and scratch/web-check.
This copy passed 3,058 three-arm and Wasm cases and one million
generated inputs, with 763 mutations rejected and 3,315 of 5,404
sites approved on each target. Its proof stays in scratch/latest
because the checkout subsequently added more K sources.

[observed] After the helper rename the 5fbd3e78 join passed
3,202 cases on each arm and Wasm and rejected all 864 changes.
The ordinary Cargo cases passed. The skipped-K control made the
checksum case fail as intended. Scheduled and profiling results
for this version are tracked independently.

## Cleaning turns and publication

[observed] On 2f0700f0 the first ledger declaration wrote
`edit pins, bytes: Slice[u64]`. Only the first loan was writable.
The replay rejected the second with LSR0107 and LSR1003. Repeating
`edit` on both parameters passed. See scratch/aprobe1.log.

[observed] One mutation survived the first 48 cleaning slices.
Four-kibibyte parts under the chosen seals reached the exact byte
boundary only at the end of a run. With two 3,072-byte parts and
a 6,144-byte stop, an incorrect inclusive comparison copies a third
part. One of the six new inputs rejected it. The revised 97 cases
rejected all 44 mutations. The publication fixtures used the real
reference table writer and checked partial charges on refusal,
the order of files to sync and the committed sequence. They passed
50 cases and rejected 17 changes. The 147 focused cases passed
on Wasm. See scratch/aprobe3.log, amut2.log, pubprobe1.log,
pubmut1.log and pubwasm1.log.

[observed] The profiled multipart adapter had been returning the
right sum without counting individual spans. The new comparison
checks every accumulator and byte category against the observed
reference. An unavailable processor path can still be tested with
a recorded accumulator. The combined overlay passed the 456
ordinary and 457 profiling tests with 3,696 approvals of 5,944
sites on both targets in scratch/pubabi1.log.

## Detached value accounting and delivery

[observed] The reference host records scatter widths and individual
retry positions. The cases include singletons, six-value extents,
host failures, short reads and reverse request order. They check
the remaining loan count, the last borrower and the cutoff for
applying signed charges from the published prefix. Limits include
the smallest signed delta and the largest unsigned running total.

[observed] The 179 additional cases passed all three arms and
Wasm and rejected 27 mutations. See scratch/valprobe1.log,
valwasm1.log and valmut1.log. The ordinary and profiling tests
passed 456 and 457 cases respectively in scratch/valabi1.log.
This run spanned a compiler rollout. The recorded 3,717 native
and 3,716 Wasm approvals of 5,970 are provisional. A new complete
run checks the whole program on one pin.

## Suspended merge edits and compiler update 4

[observed] The first merge recorder inferred entry reuse from
root address reuse. Even an empty edit to a single leaf writes
a root. All arms disagreed with that inference in 12 of 40
cases (scratch/slprobe1.log). A forwarding table now captures
the original remove and insert loans, then invokes Rust's actual
rewrite. Replay also compares the readers still cached after
the splice and the new interval of the suspended merge.

[observed] An input count mutation survived when the shorter
slice never exhausted its inputs before the starts vector. A
non-crossing case with two lists and three starts catches it.
The mutation selector also dropped calls to the job map declared
later in the join, giving LSR0102 in slmut2.log. It now takes
transitive callees in both directions. All 40 cases passed
on the three native arms and all 18 mutations produced failing
tests (slprobe2.log and slmut3.log). On 9d7587d8 both targets
approved 3,721 sites of 5,984. Full integration is separate.

[observed] The 5fbd3e78 run on 2f0700f0 crossed a pin change
during the scheduled suite. It cannot publish a proof on the
new pin. The gate now puts each compiler's logs in a different
scratch directory. The local integration ref still pointed to
75f76676 and did not contain 9d7587d8 at the time of this run.

## Combined run on 9d7587d8

[observed] At ebd8b12c the gate passed 3,568 native comparisons
on all three builds and on Wasm. One million generated trials
and all 970 seeded changes passed their respective checks. Each
target approved 3,721 sites and kept 2,263 residual checks. The
ordinary run passed 347 library, three allocation and 106 dependent
cases. The separate scheduled run passed all 100 store and 41 host
cases. The feature run passed 457 cases. The negative control
failed the checksum comparison as required. The branch now has
a single evidence file for these results. The 61 replayed sources
include seven helper modules whose consumers ran in these suites.
Integrated coverage reflects only the paths named for each of the
20 partial sources. It does not show replacement of every Rust body.

## Range reads and block ownership

[observed] The path tests missed an incorrect reverse exclusion
step because the replay accepted any response as a lateral step.
Checking the operation caught cursorLateral. The first block tests
also missed rejection of a key at the maximum. Replaying equality
caught readRowLimit. The new reader passed 73 cursor and 132 block
cases on three arms and Wasm, refusing 21 and 25 mutations. The
ordinary and profiling tests passed 456 and 457 cases in rdabi1.log.

[observed] The page recorder initially exposed only 35 bytes to a
4,096-byte read, panicking at journal.rs:45. Supplying the entire
invalid image fixed the fixture. The second version failed to
count a repeated read, so pageIoTwice survived. Counting all reads
caught it. The 74 cases rejected 23 changes and passed on Wasm
and all three arms. See hitprobe3.log, hitmut3.log and hitwasm3.log.

[observed] Block replay needed parentheses around the packed width
comparison, the new file in the explicit join and take_mut for a
short writable loan. The earlier attempts reported LSR0010,
LSR0102 and LSR0105 with LSR1003 in blprobe1 through blprobe3.
The block tests passed 72 cases and rejected 22 changes on retry.
The integrated overlay passed 456 ordinary and 457 profiling
tests. The recorder filenames now distinguish run blocks from
the preexisting native block map. The two suites use separate
Rust executables in the full join.

## Nested table edits

[observed] The tree recorder first took a one-byte key after the
removal or insertion list was exhausted. All 21 writes trapped
while all ten group cases passed (trprobe1.log). A zero-width
loan at exhaustion corrected the replay. On the next run all
31 traces passed on three arms and Wasm and rejected 23 mutations.
The ordinary and profiling tests passed 456 and 457 cases
(trabi1.log). The stack stores only indexes and key ranges. Page
references remain valid for the duration of a request and are
released as K returns to the parent. The focused traces use an
inner page with three leaves. Deeper trees are exercised through
the integration adapter.

## Extent and first-use trace

[observed] The recorder varies allocated bytes independently of file
length. It captures a second call after each kind mismatch, truncated
read, bad checksum and identity failure as well as after valid reads.
A checked file can still owe a measurement. The deferred scan includes
63, 64, 65, 128 and 129 descriptors and gaps between numbers. The
tests compare the exact order of host queries and the number of
headers read. All 209 cases passed on the three builds and Wasm,
rejecting 22 mutations. The scratch overlay approved 3,860 sites of
6,238 on both targets and passed 456 ordinary and 457 profiling tests.

## Native work selection

[observed] The first worker recorder set a frozen log only in
memory and failed the live writer check in wkprobe1.log. Creating
an empty candidate file and calling the reference freeze first
made the on-disk manifest and writer agree. The corrected recorder
passed 125 worker, record-count, debt and point cases on three arms
and Wasm and rejected 16 mutations. The focused worker traces
exercise tail priority, file return, freeze, staging and idle.
Integrated maintenance cases also drive held jobs and cleaning.

[observed] The six table packing and resident-charge cases passed
on all arms and Wasm, refusing five more mutations. New comparisons
reuse the original page vectors. They do not add six to the joined
case count.

## Held native writes

[observed] The recorder calls the private holder on a file layer
that captures writes and flushes and can fail a selected operation.
The traces check cancellation, continuation, before-root and
after-root flushes, dirty spares and the visible slot. All 167 cases
passed on the three builds and Wasm. The initial rootManifest edit
matched two sites. After qualifying the intended site, all 23 changes
were refused. The focused build verified 3,915 of 6,305 sites and
passed 456 ordinary tests and 457 profiling tests.

[observed] A second capture compares the reservation list, lengths,
allocation high-water marks and unfinished copy credit, including
a read limit shared across writes to different destinations. All
114 traces passed on three arms and Wasm. All 21 changes were
refused. The focused build verified 3,958 of 6,376 sites on each
target and passed the same two Cargo suites.

## Format 1 maintenance

[observed] The first maintenance harness used the reserved K word
out and failed LSR0002. The next run passed 193 of 204 traces.
A constructed ready merge still had its initial header pending,
and the recorder grouped freeze and merge space refusals together.
Clearing the completed header in the fixture and recording which
route refused corrected all eleven. All 204 traces passed on the
three builds and Wasm. The 27 refused changes include taking a
stale route, dropping the wrong retired file and skipping the
file-number limit. The focused build verified 3,997 of 6,429 sites
on each target. All 456 ordinary and 457 profiling tests passed.

[observed] The first slice replay consumed an unwritten header on
a zero-budget call, failing four of 252 cases. The original slice
does no work in that case. Keeping the loan intact in the replay
corrected all four. All 252 comparisons passed on the three builds
and Wasm, rejecting 30 mutations. Forced partial writes, pending
footers, one-block image loads, ties and overlapping deletes occur
in these traces. The buffered bytes are compared through the
integrated reader. These traces concentrate on budget, progress,
winning keys and the visible cursor set.

[observed] The freeze recorder observes the actual flush and write
order for the log and manifest under short space and missing files.
The publication recorder supplies the old slot to the real writer
check. It compares all seven candidate descriptors, the positions
of the other job, the counted and inherited delete streaks and the
eight retirement slots. The reason recorder enables the reference
observe_job method in the private harness. All 240 comparisons
passed on the three builds and Wasm, rejecting 31 mutations.
The combined scratch overlay verified 4,164 out of 6,644 sites
on both targets with 2,480 residual. All 456 ordinary tests and
457 profiling tests passed.

## Job turns and part reads

[observed] The first turn and cleaning replays used the reserved
parameter fail (LSR0002 in tuprobe1 and clprobe1). Renaming it to
faulted let both run. The combined 76 turn, 174 cleaning and 96
chain comparisons passed on all three builds and Wasm. Of those,
134 extend existing comparisons. All 41 mutations were refused,
including an early block release and a lost retry. The combined
build verified 4,221 of 6,706 sites on both targets.
The scratch integration passed 456 ordinary cases and 457 profiling
cases, including the dependent host.

## Generated slot files

[observed] All 1,000,000 seeded comparisons passed in
scratch/geprobe1.log on 9d7587d8. A separate stream derived from
two trial words keeps the prior format inputs stable. The generator
includes the last slot with and without a list root, three frozen
log shapes, empty and full table arrays, mixed identities, duplicate
generations, short files, truncations and byte damage. Some damaged
fields receive a fresh CRC so the semantic checks run. The generator
uses the ordinary sound rule. The diagnostic alternatives are still
covered by the fixed and integrated tests. This run covers native
slot and layout parsing. It does not generate a million complete
log recoveries, table traversals or compactions.

## Relocation, point reads and range reads (session 3)

[observed] The previous session left four scratch overlays
(iqdev, radev, mvdev, mcdev) with I/query, I/range, J/victim and
J/transfer. Their focused vectors passed, but no join had run them
together and five transfer mutations had not run. Joining them
exposed a generator defect: `query_vectors.rs` printed the header of
an `iqbatch` case, then all `rascan` cases, then the batch body, so
`test_sw_iqbatch_0` had no body (`K line 45585: function requires an
executable body`). radev had hidden this by taking the batch cases
from the older iqdev output. The range cases now print after the
batch case. The joined 763 cases passed on three builds and all 70
new seeds were refused. Join a0fde53e passed 6,236 cases, 1,370
refused mutations, a million generated trials, Wasm and 456 ordinary
plus 141 scheduled tests.

## Which tests reach the native store

[observed] A traced copy of the reference walk recorded no walk in
the 350 active store tests. exact-store-web-host never builds
`Native`. Only exact-store-file-host does (`file-host/src/lib.rs:223`).
Every rung-3 claim for `native/runs/*` before this session therefore
rested on the vectors and on the few native unit tests in the crate.
The ordinary suites never ran those adapters end to end. Running
the 1,007 active file-host tests on the joined adapter failed four
`native::handles_tests` cases at `read.rs:737` (`unreachable!()`).
The delete-probe adapter had no arm for request 6, the probe's hit.
The K and its vectors were right. The vectors test K alone, and no
ordinary test reached the adapter. With the arm added, all 1,007
pass. From this version the check runs the file host as a second
integrated dependent. Its 117 ignored cases are not yet run.
[inferred] Other adapters on paths that only the file host reaches
were never exercised before this run. This run now exercises them,
and they pass. It does not show that their ignored cases would.

## Walk sequencing

[observed] `walk_on` is the loop that drives a job's walk. It holds
eight exits and three checks each of drain, stop and pause. K now
makes every decision: J/walking is a 23-position state machine that
returns one request per turn and keeps three flags across calls in
the walk. The vectors are traces of the reference itself. A Python
patch adds only trace calls to a copy of the unmodified walk.rs. It
records the request made, the reply received, each call's start and
each failed call. The file host's tests then run on that copy. They
recorded 6,351 walks, 792 distinct, and 775 of the distinct ones are
at most 16,000 trace bytes. The first replay failed 1 of 600. That
walk ended in a refusal after the cutter finished and left the call
open. The recorder now marks a failed call (253). K also clears the
pending flags when it asks the host to write or drop the row. The
host takes the row before it can fail, so after a refusal both sides
agree that no row is pending. No traced walk yields at its last
drain, so the seed that drops the finishing flag survived the traces.
One K test, derived from the reference's `while !*finishing` head,
now covers it. The stop decision has 72 grid cases from the
reference's own `stopped`. Of 25 seeds, all are refused.

Friction: `s[1]|=flag` is rejected (`invalid assignment target`),
so each flag update reads `s[1]=s[1]|flag`.

[observed] The join of this version ran under compiler 91ed8193,
which replaced 9d7587d8 during the session. It passed 7,089 cases on
three builds and Wasm, refused all 1,395 seeds and passed a million
generated trials. Lean approved 4,468 of 6,980 sites on both targets,
leaving 2,512 residual. The integrated runs passed 347 store,
3 allocation, 106 web-host and 1,007 file-host tests, plus 141
scheduled and 457 profiling cases. The negative control failed as
required. Its evidence was not published: compiler 335a4d45 replaced
91ed8193 four minutes before the final pin assertion. The log is
scratch/join22.log and the results are in scratch/web-91ed8193.
Separately, the file host's ignored cases ran on the joined adapter
for 74 minutes. 26 passed and none failed. The run was stopped
there because these are long crash-cut explorations. No claim
covers the remaining 91.

[observed] Rerun under compiler 335a4d45 after merging port/exact3.
No K source changed. The run passed the same 7,089 cases on three
builds and Wasm and refused all 1,395 seeds. It passed a million
generated trials. Lean approved 4,468 of 6,980 sites on both targets,
the same as under 91ed8193. The integrated runs passed 1,463 tests:
347 store, 3 allocation, 106 web-host and 1,007 file-host. They also
passed 141 scheduled and 457 profiling cases, and the negative
control failed as required. evidence.json records this run.
