# Access on Linux x86_64

The native comparison uses the pinned Rust modules and test cases.
Driver-facing calls in the differential run use a recording Raw, encoder
and mapped byte loans. The adapter run links the actual Vulkan crate in a
scratch copy. The unchanged Rust tree supplies the stock control. The
Linux loader cannot provide the requested validation layer and the
dependent finds no GPU. The corpus build also needs the pinned validator.
See [BLOCKERS.md](BLOCKERS.md) for the diagnostic output.

The private K helpers in access.lsrk and transfer.lsrk implement
checked round-up, size classes and timestamp conversion. There is no
new Exact3 crate implementation or vendored Rust code. This boundary
consumes the admitted device wire tags and native masks. The lead supplies
the device provider for the combined build. The K scaling primitive is
round to nearest with ties away from zero, as required by f64::round.
No transcendentals are used.

The first oracle run found that checked_next_multiple_of(0) abandons the
tail. The new chunk can still succeed. Tests cover both device limits.
For an infinite timestamp period a nonzero delta can hide a missing
finiteness check behind the overflow check. A zero delta distinguishes
the two. Scaling uses round-to-nearest conversion of u64 with a sticky
low bit above the signed range. Refused periods return no duration.

## Linux baseline

Workload chosen before collecting the samples below is 500,000 convert_ticks
calls per arm with wrapping starts, 32/36/64 valid bits and four periods.
Measure elapsed nanoseconds including input formation, the generated ABI on
the K side, and a checked rolling digest. Alternate which arm goes first.
Rust uses rustc -O and the exact conversion function from the pin. K uses
the release build with Lean. Each uses one 40-byte input/output array on
the stack, constant scalar scratch and zero heap allocations in the kernel.
This is a storage bound for the loan. The first trial measured no process RSS. A repeat below adds it.
Shared-host noise is substantial and this gives no shipping parity result.

~~~
convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum
14114720 11958613 4664883232730283245
17194044 8881043 4664883232730283245
15905450 14877295 4664883232730283245
16156886 13342912 4664883232730283245
9420844 8785910 4664883232730283245
11201067 8000581 4664883232730283245
15372159 17519162 4664883232730283245
16359420 13779157 4664883232730283245
13952947 17033693 4664883232730283245
15743216 15579069 4664883232730283245

~~~

## Query pools and legacy calls

A recording Raw receives calls from the pinned query FFI. Compare first-fit
swap removal, reserved pass capacity, reset count, paired indices, reply
order, read errors, free-list clear and the fourth pool release. A separate
recording encoder captures the original legacy_barriers command. A row
index preserves the entire descriptor including both queue families, handle,
range, offsets and layouts. K orders the indices and emits both lowered
masks. The first sweep exposed missing coverage of the exact two-word empty
batch. A zero-count test now checks the output even when initialized dirty.
The two clamp mutations at equality are identical assignments.

The group runner stages join.txt and reuses the lead's comparison and
three-arm replay. A generated C object replays every committed word and
all K guards for each mutation. This avoids compiling the large byte
literals for every mutant. An initial slower in-progress sweep was
stopped when the guard set changed.

## Submission snapshots and the staging belt

The recording holds a private copy of committed state. This removes
per-key aliasing but copies the whole live prefix and makes each lookup
linear. It is an experimental cost regression relative to the original
BTreeMap overlay. K reserves table and event capacity before mutating.
The comparisons retain all eleven stage masks and the undefined bit. A
discarded define is retried against the prior snapshot. A recording
encoder passes reference barriers to the original Trace. Coverage of
trace.rs is limited to this instrumentation.

The belt keeps 44 possible power-of-two classes as counters and compacts
live rows before the release list. Reuse is last-in first-out for each
class. The adapter holds native objects by handle and owns mapping and the
Rust reply allocations. A mutation accepted any idle size. A two-class
minimum case now distinguishes that from a matching reuse. Other new
cases cover empty lists, exact capacity and a zero-width range beginning
above the largest valid index.

The first belt oracle build returned E0308 (expected Error, found Result)
at two fake query failure returns. Restoring the raw Vulkan result alias
at the mock dispatch boundary fixed the harness. Rust source bodies were
unchanged. The host limits remain independent of this build correction.

## Before the shared owner integration

The expanded native binary ran 22 cases, including a Rust-only timestamp
control. Each of the 23 individual ABI bypasses produced a differential
failure. The 960 captured calls replay in groups of up to twelve, with
private tests for short inputs, traps, order and cancellation. The 110
tests passed under optimized native, forced ASan/UBSan, Pilot and wasm32.
A separate four-test consumer stages the eight modules requested in
LEAD-NOTES plus shared.lsrk. It checks ordered completion, staging abort,
publication and loss. This tests the representation across modules. It
does not exercise the graphics queue on a device.

The release library had 442 of 758 sites approved by Lean, leaving 316
residual. Replay wasm including tests had 1,067 of 1,436 approved and
the import trial had 507 of 841. The combined build after the branch
merge had 1,840 of 2,458 on both targets. Its numbers include other
groups. The lead's linked check reads the smaller case list under
native. An initial run before the new evidence was written failed its
case-list assertion even though all 494 vector rows matched byte for byte.
The rerun with the original case list restored passed all ten cases.

The initial six-file campaign used 40 seeded changes in each of six files. Of 240
changes, 236 were refused. Two equality clamps, a redundant short-header
return and an already-handled metadata opcode survive. The exact reasons
are in mutation-survivors.tsv. The first run also let a full-duration
reply be refused when the measured count equalled the room. A one-row
reply now verifies duration, identifier and pool return together.
A private staging error test initially failed with
`test_gv_access_error_room 0 0` on both native arms and `Ok(0)` in Pilot.
It expected a 50-byte message. The pinned string has 51 bytes and is
compared with Rust in the belt test.

## Earlier adapter limitations

The adapter changes only a scratch tree. The 85 external test source
files match the originals byte for byte. The original hazard test module
and timestamp test body are retained. The projection in tests still uses
a Rust State struct to present the original method signature. Runtime
calls edit the K words. A scratch-only Cargo feature separates the build
script for the native library from the stock build script. Reusing the
same cached link configuration had produced
`undefined symbol: laser_gv_access_enter` on a repeat run. The runner
also checks the linked symbol list for stock, overlay, surface and frames.

K selects pool capacities, slots, query flags and reply validity. The
host retains device references, native buffers, mapping lifetimes, pool
handles and flight payloads. Raw effects are synchronous in the adapter.
Stale completions and cancellation during allocation are private K
protocol tests. Actual queue loss, resource destruction across uncertain
submission and traces of injected GPU faults remain unverified. The
transfer adapter preserves a Rust list of read descriptors because its
callers push Rust Read variants directly. Byte copying and result Vec
allocation are still in the host. A release queue needs K-owned read
and result arenas, an accepted-only snapshot commit, and the same
generation and serial as its native owners.

## Earlier repeat with process memory

The same ten pairs below include one unusually slow first K sample. The
idle, Rust and K memory runs each start a new process of the same
executable. VmHWM includes startup and the binary. This single process
measurement cannot resolve kernel storage at the scale of a 40-byte loan.
The checksum is identical on every pair. These samples do not establish
performance for a frame, a GPU or a general replacement.

~~~
convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum
7294260 12700496 4664883232730283245
7367880 6424164 4664883232730283245
7283865 6332897 4664883232730283245
7304024 6309282 4664883232730283245
7294711 6349672 4664883232730283245
7288672 6336693 4664883232730283245
7302463 6360198 4664883232730283245
7289913 6339637 4664883232730283245
7277935 6381349 4664883232730283245
7279719 6341600 4664883232730283245

idle 0 VmHWM:	    2176 kB
rust 4664883232730283245 VmHWM:	    2244 kB
k 4664883232730283245 VmHWM:	    2244 kB
~~~

## Shared owner follow-up

This version assembled owner/order.txt with join.txt in scratch and
imported the published modules by name. At the time the aggregate
linked the kernels from join.txt. Publication and dispatch use the original
GvHazardEntry and GvObjectEntry tables. The adapter supplies a serialized
snapshot to K and the queue's commit callback supplies the acceptance
event. K chooses the merged state, visibility spans, table growth and
whether to defer a barrier behind a pending clear. The expensive full
snapshot transport remains. Each Context scopes its own generation.
The negative controls also flip a returned status after K runs, for each
entry. These calls operate on typed word loans. They parse no text or
byte grammar, so the R11 parser campaign does not apply.

The first publication build accidentally staged the owner twice in the
lease consumer (LSR0102 duplicate function gv_access_decode). Hoisting
imports from the original kernel list once fixed that. C replay needed
laser_rt.h beside the generated unit.h. A stale scratch binding also
reported E0425 for gv_access_dispatch until the new library and bindings
were built together. The rerun passed the surface-feature library. The
first publication sweep missed the stale generation on a discarded
snapshot. A rejected overlay now preserves its original base even across
a generation mismatch. A growth test exercises allocation beyond eight
rows, exact room, event relocation and the final u32 size clamp.

## Transfer owner

The scratch adapter converts each pushed Read into the K-owned ordered
descriptor loan. It keeps full u64 readback IDs in their slots. The
published GvRead.readback is a u32 slot index. The adapter binds a native
buffer to each returned handle and materializes the exact byte window as
the Rust reply Vec. K selects the window, order, format tag, quota and
release list. The original staging code supplies the transfer barrier
masks, independent of an image layout. Native memory is still managed by
the Vulkan allocator.

The retained Context result loan now drives loss observation and the
pending-idle release decision. A complete_front callback supplies evidence
for its head only. K validates ordered flights, finds the completed prefix
and releases the corresponding encoder leases. A mock completion provider
feeds all eight readiness masks for lengths zero through three to the
pinned reap loop. Its observation control executes the pinned observe
method and native error classifier. The scratch queue keeps physical
objects through the returned release and maps them to its generic pool
destructor. Device teardown and indirect or uncertain driver outcomes
still need live execution.

The first adapter build returned E0599 because the Android surface tests
inspect reads.len(). The projection now reads K's count. The rerun passed
118 library tests. The first fault trials masked a duplicate serial behind
a duplicate command handle and an invalid size behind a duplicate buffer.
Independent cases now refuse both mutations.

## Query lease owner

GvQueryPoolLease, gv_query_pool_needed and gv_query_pool_take now select
the usable entry for the live adapter. The returned words include the
slot capacity, top and bottom stage arguments and number of results.
The separate Rust vector of end slots has been removed. The ordered
flight and Context operations are shared with transfer. The host supplies
the native pool, query result bytes and its reference to the device.
The count-four guard originally used four identical pool handles, which
masked an omitted size check. Distinct handles now expose that fault.

## Legacy encoder

The adapter now lends native descriptors to gv_access_legacy and receives
the encoder target, descriptor namespace, local index and exclusive batch
end for each ordered barrier. It forwards the queue family, layout, range
and native handle unchanged. The earlier guard did not distinguish an
exact empty five-word command from a short loan. That boundary now checks
the target and clears a dirty count. Two mutations also identified unused
source-mask copies in the hazard index. The index now stores only descriptor
identity and location. The existing lowering kernel reads the masks.
Removing the two reads changed the group Lean result from 652/1155 to
650/1150. The number of residual sites decreased by three.

## Final group baseline

Repeating the same optimized conversion benchmark with all owner
modules linked produced the following samples. The digest remained
identical. The timing reversals and process peaks do not establish a
significant difference on this shared host.

~~~
convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum
14946377 8717997 4664883232730283245
6482682 8246500 4664883232730283245
9298569 5292705 4664883232730283245
6256983 5613246 4664883232730283245
6514840 5609090 4664883232730283245
8023585 5519917 4664883232730283245
6702142 5690312 4664883232730283245
11214375 5818465 4664883232730283245
10542557 9658610 4664883232730283245
16684346 8914212 4664883232730283245

idle 0 VmHWM:	    2208 kB
rust 4664883232730283245 VmHWM:	    2272 kB
k 4664883232730283245 VmHWM:	    2252 kB
~~~

## Final evidence after shared imports

That capture had 1,254 rows. There were 24 cases reaching K and
one Rust-only control. The separate bypass child and changed-answer
child both failed for all 32 exports. All 149 replay and guard tests
and the four shared-record tests passed on native O3, native ASan/UBSan,
Pilot and wasm32. Lean approved 650/1150 for the owner library, 1590/2165
for the wasm replay and 693/1201 for the wasm lease tests. The default
command checks the v2 report path, status and complete test list.

The original six campaigns remain bound to their exact source and
vector projection. New per-file campaigns compile the owner with its
actual dependencies and compare the affected vectors and private guards.
Across 480 changes, 467 were rejected and 13 are equivalent. The new
barrier owner rejected all 40 in its final run. The separate combined
kernel check continued to approve 1840/2458. The aggregate needs the
extra imports in NOTES.md before it can expose the owner calls as well.

The callers use checked u32 slice lengths. The growth plan handles the
last representable loan and does not impose a smaller doubling ceiling.
The largest dimensions are tested by arithmetic without allocating a
multi-gigabyte array. Mapping and copying the native results, full
queue resource retention and behavior under driver loss remain untested
at device scale. The nested K arenas can also make repeated frame
processing more expensive than the original BTreeMap representation.

## Presentation test compatibility

An initial full build failed in the presentation test. Its mock Context
also compiles src/generation.rs, which had been changed in the scratch
tree to query a new method.

    error[E0599]: no method named `access_lost` found for struct `std::rc::Rc<ffi::Context>` in the current scope

The adapter now exposes the existing native_loss.get() through a wrapper
over K's observation words. It leaves generation.rs and the mock intact.

## Combined library experiment

I ran the lead's joined build and then `python3 oracle/joined.py` from the
access directory with the expanded comparison workspace still in scratch.
The latter appends the owner files and combines their imports with those
of the joined unit. The native production library built with 2,043 of
2,842 sites approved. The uninstrumented archive reproduced the exact
1,254 captured rows in 25 passing tests. The wasm32 test program included
the expanded cases and guards. Lean approved 2,983 of 3,857 sites and
Node ran 149 passing tests. This was a trial of the extra imports in scratch.
The normal joined archive still exposes only the access kernels.

## Archive symbol accounting

The first full run with all eight imports reached a final AssertionError
in the overlay symbol check. It expected only the 32 group ABI names.
The native archive and each of the three adapted targets also contain
29 public functions defined by the shared modules. The stock control
contains zero. The check now reads the public function declarations from
the imported modules and requires an exact match to the union. Testing
the assertion against the captured lists rejected every single omission
and one extra name per target, 186 failures in total. The bypass and
replacement controls continue to cover the 32 group calls.

## Trace and return-value controls

The baseline rerun on the lane pin 3214567e reproduced the committed
evidence. The header of COMPILER.md named a different revision. Both
the actual binary and the environment selected Update 7. The schema
consumers already use the cross-module records and borrowed arenas of
Updates 6 and 7. Trace and indirect readback are Rust test fixtures under
PLAN.md. There is no production callback to port from either file.

The trace comparison builds two encoders with the same original Rust
trace.rs, one using the pinned legacy implementation and one using the
actual adapter. A recording sink receives the command buffer, masks,
handles, ranges and layouts in order. With 1,024 seeded samples under
seven filter settings it compared 7,168 inputs and 29,267 batches. On
4,118 inputs the filter removed at least one barrier. Skipping the
adapter call was rejected. The separate K example in repro/trace.lsrk
ends at a request whose live observation needs the headless driver.
The additional consumer brought the lease suite to five tests and
702/1210 Lean approvals on wasm32.

All 32 binding calls rejected the original Rust answer in the marked
comparison, including the 25 used by the integration shim. The positive
control first verifies that tagging and untagging the K outputs leaves
the comparison unchanged. The check separately keeps the skipped calls
and flipped status faults. No production binding carries these controls.

For each of gv_access_ticks and gv_timestamp_finish, 1,000,000 seeded
inputs compared with the original convert_ticks. There were 354,558
durations and 645,442 absent values per path. The generator passes
binary32 by bits, including signed zeros, both infinities, multiple NaNs
and signed subnormals. The result is an optional integer. No floating
min or max, parser, byte grammar or vendored base file is involved.

## Indirect draws and the readback counter

The fixture check uses the two original helpers and the original pair
construction loop from indirect_readback.rs. The loop delivers both
frames of each pair to a comparison closure in the Rust oracle. The
closure uses their readback IDs, sizes and formats to exercise the
original and adapted reserve, write, accept, finish and read operations.
It supplies known bytes in place of device output. All 17 pairs and
34 windows matched in 526,600 bytes. Skipping the read descriptor push,
reply conversion or mapped range operation failed this comparison.
This evidence covers staging. It cannot certify shader execution or
the ignored cross-executor test.

The first overflow experiment failed with the following output.

    assertion `left == right` failed: charge 18446744073709551608 0 8
      left: (true, 0)
     right: (false, 18446744073709551608)

The counter in the Rust surface trace wraps when overflow checks are
disabled. The old K addition trapped. gv_access_window now returns both
the wrapped total and the carry, with mode 3 indicating a carry. Before
publishing, the Rust shim adds the carry to u64::MAX. This operation
uses the current build's overflow checks directly. A checked panic leaves
the previous charge visible. An unchecked read publishes the K total.
The comparison covers 20 combinations of counter, offset and length in
each of two builds. One enables overflow checks and disables debug
assertions. The other does the reverse. It compares panic versus return
and the resulting caller-visible counter, including out-of-range reads.

Only transfer.lsrk changed among the production files. Its sweep tried
40 faults with two jobs. The fast stage links a C replay object for the
file's fixed Rust vectors. It refused 33. The full comparison ran on
seven and refused six, with no timeouts. Both branches assign discard
before use at line 113. Changing its initial value is equivalent.
All other results retain their original compiler identities. The group
check verifies the recorded kernel inputs, per-file vector and guard
projections, shared sources, driver generator and sweep compiler pin.
The timestamp and fixture runs supplement the fixed-vector campaigns.

## Timing after the counter change

The same optimized conversion workload and checksum were used for this
repeat. Measurements include process startup for the separate memory
runs and have shared-host noise.

~~~
convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum
8975723 6166115 4664883232730283245
6674058 6135920 4664883232730283245
8127459 8704155 4664883232730283245
6598345 6079265 4664883232730283245
6232215 5858755 4664883232730283245
7009411 5942010 4664883232730283245
6722421 5787778 4664883232730283245
6724113 5904964 4664883232730283245
7438876 5587337 4664883232730283245
7932778 7310644 4664883232730283245

idle 0 VmHWM:	    2204 kB
rust 4664883232730283245 VmHWM:	    2256 kB
k 4664883232730283245 VmHWM:	    2264 kB
~~~

## Counts before the independent audit

The updated library has 652/1151 Lean-approved sites. The replay has
1610/2184 on wasm32, with 150 tests including the new carry guard.
The shared consumer and the two minimal device requests passed six tests
on all four builds, with 713/1220 on wasm32. The standard joined build
approved 1842/2459 and reproduced the 494-row linked subset. With the six
extra owners the scratch library approved 2045/2843 and reproduced 1,254
native rows. Its wasm32 test program approved 3003/3876 and ran all 150
tests. The earlier totals above describe the sources before this change.

## Independent audit follow-up on Update 7

The compiler is 3214567e49a7c269f30b969994aa3e2fde1541a2. Exact3 is
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The clean Linux run used
rustc 1.100.1, Cargo offline and locked, and the published sibling
modules. With RUST_TREE unset a separate K-only build of the same
source succeeded. Production Lean approved 655/1163, with 508 residual
sites. The 1,292-row replay passed 154 tests on each of native O3,
ASan/UBSan, Pilot and wasm32. The wasm32 replay approved 1653/2236.
Six shared and device-request tests passed on those four builds with
716/1232 on wasm32.

The current join manifest includes the six owner implementations.
The parent builder now infers imports from the schema and the joined
interfaces module. The normal parent run stopped at the workers inventory.
A scratch export of the manifest inputs excluded the nine undeclared
paths listed in NOTES.md. The combined build then joined 51 sources in
15 groups and 30 shared modules. Native64 and wasm32 each approved
2836/4308. The archive passed 26 expanded Rust cases including one
Rust control and matched 1,292 rows byte for byte. Its wasm32 test
build approved 3834/5381 and passed 154 tests. The lead's separate
linked comparison for access matched 494 rows in ten cases.

### Fault reproduction and campaign boundaries

The three direct audit mutations were built individually. The positive
control and results are described in AUDIT-RESPONSE.md. The fixed Rust
capture grew by 38 entries, including 14 table calls and 24 inner
visibility transitions. That changed the access and hazards projections.
The carry guard and sorted-read change affect transfer. These sweeps
used the per-file fixed comparison first, two jobs and 40 trials per
file. The final runs had no timeouts.

| File | Fast refusals | Additional refusals | Equivalent |
|---|---:|---:|---:|
| hazards.lsrk | 28 | 12 | 0 |
| access.lsrk | 38 | 2 | 0 |
| transfer.lsrk | 33 | 6 | 1 |

The first hazard pass refused 36. The follow-up spare-slot guard
detected both reserve mutations, a stale row entering the matching
prefix and a missed state reset. The dispatch sweep links only the
constants and flush body from hazards.lsrk. I compared those exact bytes
before and after the edit, checked the original stamp, and keyed the
dependency on the linked fragment. Its SHA-256 is
249608edbdd63932b9643806e143975c20adcc4af790dd5cd3baac2c835439b9.
An extra newline following the last timestamp guard initially scheduled
a timestamp run. I stopped it, removed that whitespace change and kept
the original timestamp result. The final check verifies the 12 saved
projections and all 14 equivalences.

### Scaling

The hazard preflight verifies a prefix in request order. Each earlier
matching key in that prefix is distinct. A later key outside the prefix
keeps the original first-match lookup. Only existing rows need searching
because each mip/layer pair occurs once per request. A new table thus
appends without scanning previous appends. No extra storage is required
and all capacity refusals still precede the first edit. Read indices
insert from the end of the sorted output. This favors increasing chunk
numbers. Arbitrarily scattered hazard rows can still require two scans
per key, and reverse-order reads still move the entire sorted prefix.
Removal remains a linear compaction.

I ran a scratch C comparison against the archived pre-change K build.
An xorshift stream seeded with 0x488b75aa362e842b supplied 16,000
tables with dense prefixes, gaps, stale capacity, duplicate keys and
varying event space. It also supplied 16,000 read lists of length 0
through 128. The status and loan bytes matched in all 65,474,064 bytes.
This checks preservation of the prior behavior. The Rust comparisons
remain the correctness evidence.

`./check.sh bench` times single calls on preallocated loans with 12
levels and 128, 512 or 2,048 layers. Read lists have as many distinct
ascending chunk IDs as the table has rows. These are elapsed nanoseconds
on a shared host. They exclude queue publication and snapshot transport.

| Rows | Version | Initialize | Revisit | Remove | Ascending reads |
|---:|---|---:|---:|---:|---:|
| 1,536 | Before | 1,834,664 | 3,323,048 | 12,850 | 512,639 |
| 1,536 | After | 380,261 | 77,006 | 22,373 | 6,129 |
| 6,144 | Before | 26,755,026 | 56,268,934 | 53,280 | 8,113,871 |
| 6,144 | After | 1,479,841 | 292,509 | 68,913 | 18,759 |
| 24,576 | Before | 705,968,002 | 1,410,955,664 | 395,073 | 150,193,727 |
| 24,576 | After | 6,182,642 | 1,240,041 | 342,163 | 237,967 |

Ten alternating conversion pairs again matched. The separate peak
memory runs measure the conversion process alone.

~~~
convert_ticks 500000 pairs, 40-byte loan, rust_ns k_ns checksum
8287842 5487087 4664883232730283245
6459277 5573577 4664883232730283245
6387449 5501399 4664883232730283245
6711927 5479306 4664883232730283245
6353538 5566697 4664883232730283245
6277354 5617813 4664883232730283245
6352597 5559627 4664883232730283245
6220489 5444864 4664883232730283245
6351985 5522941 4664883232730283245
6278986 5591724 4664883232730283245
idle 0 VmHWM:	    2204 kB
rust 4664883232730283245 VmHWM:	    2268 kB
k 4664883232730283245 VmHWM:	    2264 kB
~~~

## Transfer retirement with shared flight loans

At 2eb275736a the command pool may be shared or owned by the submitted
encoder. Reading only the command buffer loses that distinction.
The scratch adapter obtains both native identities from the retained
owner and supplies them at submission and completion. A queue-local
position would change when a previous flight was popped. A flight-local
encoder index stays stable. K selects the index from the held command
buffer and checks the pool and dedicated bit with gv_loan_retire.

The transfer owner retains slot pairs until reply materialization.
The new comparisons include full-width IDs with matching low bits,
nonzero slot bases, adjacent serials and invalid last slots. A refusal
leaves earlier descriptors unchanged. The shim also exercises uncertain
submission, stale completion and duplicate delivery. The 40 mutations
targeted owner/loans.lsrk only. Replacing >= by > on the local index
leaves the equality case to the published gv_loan_slot bounds check.

The first adapted suite failed to compile presentation.rs with E0277.
That test includes generation.rs directly and supplies a unit-returning
complete_front mock. The scratch device includes a separate copy of the
module to propagate the fallible completion without changing that test.

With the two parent path aliases described in BLOCKERS.md, 105 sources
from 15 manifests built with 32 shared modules. Lean approved 5,045 of
7,807 sites. The joined trial ran 27 native cases, 1,458 rows and 171
wasm32 tests. This was a diagnostic build. The parent still fails its
unmodified inventory check.

The latest ten alternating 500,000-pair conversion samples took
7.87–8.29 ms for Rust and 6.93–7.45 ms for K. All checksums were
4664883232730283245. Peak RSS was 2,184 kB idle, 2,244 kB for Rust
and 2,264 kB for K. The 24,576-row ordered revisit took 1,451,810 ns.
These samples do not measure native GPU completion.

## Timestamp retirement on the same flight

The transfer and timestamp payloads share one completion. Calling
gv_loan_retire twice would make the second claimant lose every valid
receipt. The transfer owner performs the one retirement. The query
owner receives the same header before submission ownership moves and
again after retirement. Its retained busy state covers the original
serial, encoder, command buffer and pool, dedicated bit, acceptance,
readback range and query lease. An unaccepted flight cannot be made
eligible by changing the completion copy. Failure keeps both payloads
on the queue. The host can pop the front only after both checks pass.

The paired query count comes from the successful K claim. The Rust
comparison gets its reference count from the read recorded during the
pinned Timestamps::finish, including a failed query read. Each run
also compares the actual reply order with overflow and the free pool
state. The tests exercise zero measured passes, 2,048 measured passes,
the maximum u32 slot fields, oversized fields, wrong pool and command
identities, unretired loans, uncertain submission and duplicate claims.
The fixture test drives the same ticket adapter over real transfer
headers and injects both timestamp bypasses.

The first sweep allowed a change from > to >= at the u32 limit in
owner/timed.lsrk. Testing both slot fields at exactly 4,294,967,295
closed that gap. The second sweep refused all 40 changes. Fixed vectors
caught 27 and the full comparison caught the other 13. Neither sweep
reran unchanged files. The check compares all 36 exported statuses,
edits and answer provenance. The two new operations consume typed
numeric fields, with no text or byte grammar. The generated float
campaign still checks one million period and counter inputs per path.

The second joined trial used the same two path aliases at 600692d865.
All 106 sources from 15 manifests built with 32 shared modules on
native64 and wasm32. Lean approved 5,122 of 7,888 sites. All 27 native
cases passed and reproduced 1,610 captured rows byte for byte. All 188
wasm32 tests passed. The unmodified parent check still stops at the
workers inventory.
