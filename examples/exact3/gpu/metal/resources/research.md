# Resource ownership study

## Frame observation and hashing

The unmodified debug tests ran on Apple hardware. In a separate scratch copy,
an entry probe before validation calls the original private draw counter on
each frame. It records the command projection and every index size, including
the otherwise unreachable inputs in refused frames. [Frames](oracle/frames.tsv)
retain the submitting test name. Full payloads, native side effects and
pixel assertions stay with the unmodified integration tests. The projection
collapses unrelated commands and does not test rendering by itself.

[Raw pairs](oracle/baseline.csv) alternate order on 11 seeds. Median elapsed
time for 100,000 128-byte key updates was 24.15 ms in optimized Rust and
35.92 ms in K including the generated binding. Results agreed. Both used one
borrowed 128-byte input and an eight-byte accumulator. The counting Rust
allocator observed no allocations in the loops. It cannot see direct C
allocations. K uses scalar operations and slice reads here. Shared-host
noise and a single microbenchmark prevent a performance claim. A
[second run](oracle/repeat.csv) on the same seeds reversed the ordering.
Its medians were 36.09 ms Rust and 20.69 ms K. All eleven words agreed
with the first run and the Rust allocator again saw zero bytes.

K uses fixed-width counts and byte lengths (LLP 0041.004, Conversions).
The directory and layout graph examples guided the split of retained values
from slots and the reserve-before-publish rule. No private copies of those
algorithms replace the shared Metal directory. See LLP 0041, Parallel handoff,
and LLP 0037, Results and decisions, for the case for separate output oracles.

## Indirect passes

A five-word K loan holds three lengths, the live count and the lazy pipeline
flag. A successful removal moves the last length just as the retain loan
moves the last native buffer. A release clears idle storage without
invalidating a loaded pipeline. The resources owner needs no pointer or
stored closure. The dispatch scan has six words. Its two output words match
the repr(C) parameters observed by a spy on the original command loop.
The standalone oracle substitutes load success and retained identities
for the SDK. The native suite also checks actual readback, bypass, pool
reuse and timing. The first integrated slice passed all 15 assigned cases,
247 Metal and 60 painter tests in total with 5 and 7 ignored respectively.

## Descriptor decisions and staging

A scratch unit in the original module reads the numeric SDK values from all
six conversion functions and inspects real sampler descriptors. For
SampleCount the Rust discriminant is the ordinal. The wire values are 1, 2
and 4. [SDK observations](oracle/sdk.txt) keep these separate. The oracle
also isolates the original flush and allocation-fault logic, mask conversion,
depth condition and binding sort. K sorts a permutation of the validated
unique bindings. This uses two additional u32 arrays. Library selection
lends a sorted key projection to the shared exact and fallback searches.
It adds a linear scan and a temporary 64 bytes per registered variant.
No claim of parity with the original BTreeMap lookup.

One intermediate overlay removed appended bindings while replacing enum
functions. Rustdoc reported E0433 for gm_owners. A shared Cargo target
also linked an observation build into pacing, where the unnamed thread
panicked at indirect.rs:197. Preserve the appended modules and use a
distinct target for each tree. Disregard all earlier integrated counts
until confirmed on the isolated targets.

## Retained slots and encoder sequencing

The K object row is published before disposing of a displaced retain.
Detachment returns the old token and invalidates the row before the host
takes the value. The token is slot plus one. Zero is reserved for nil and
the key still admits index zero. The command adapter holds a synchronous
encoder loan until K requests end. The request carries a device generation
and local ticket. The protocol discards a stale reply without advancing.
A driver error stops the sequence. Completed scratch reservations stay
with transfers even when pipeline or encoder creation fails.

The standalone release build and the joined graph share the frozen schema
by import. The first module passed 111 tests in wasm32. The separate
sweep in [mutations](oracle/mutations.tsv) rejected 39 of 40 edits. The
remaining tie cannot occur between distinct command positions. The sweep
includes syntactic rejections. The hand-selected semantic mutations must
each fail at least one test.

## Descriptor order

The second module owns vertex before optional fragment, sample count,
each color attachment in order, optional depth format and conditional
depth state creation. The scratch reference keeps the original Rust
iteration and filters and replaces the SDK setters with a trace. The
charge oracle counts allocation sites in each immediate creation arm.
The result depends on the current shape of the reference source. The
native counters in the original suites test actual allocation effects.

K does not hold the concrete pipeline descriptor, shader reflection or
per-stage Metal library. The shared Metal graph still expects device and
manifest values as native typed loans. In particular the manifest vendor
entry takes encoded records, while the queue supplies a borrowed
BakedMetalVariant with native libraries. The stage and digest calls and
the movement of the validation minimum tables remain upstream Rust calls.
No new base or dependency fork was introduced. The parent owns the device
and manifest snapshots, directory, visitors, counters and encoder scope.
The resource group consumes their published operations where they are
linked. See [handoff](NOTES.md).

## Verification failures retained

- During setup the frame workspace collided with the observed log
  (IsADirectoryError). The first benchmark build failed with E0433 at
  pub(super) in a standalone crate. The first SDK observer failed with
  E0277 for usize::from(i32). All three harness issues were corrected.
- An incomplete K edit failed LSR0202 for imports GmBound and GmPipeline.
  The finished functions use both types. Editing a shell driver in place
  during a run also caused “unexpected EOF while looking for matching
  double quote”. The next full run used the complete file.
- In the first run of the request loop the timing seed
  m3_seeded_poll_deadline_that_moves_with_the_clock_never_polls failed at
  m3_m4.rs line 491 with “16 waits”. It requires at least 20 in 200 ms.
  The unchanged case passed separately against both stock and K.
- With RUST_TEST_THREADS=1 the child measurement in
  transient_contents_stay_in_the_pass succeeded but the outer fixture
  panicked at lifecycle.rs line 287 with “called Option::unwrap() on a
  None value”. It searches for a line beginning with currentAllocatedSize.
  With a single test thread the test label precedes the value on that line.
  Use two threads for both observation and integration. Keep all assertions.
- After all 37 early-return controls ran, the reporter failed with
  `FileNotFoundError: [Errno 2] No such file or directory: 'oracle/plan.vectors'`.
  The parent overlay driver changes the current directory. Both vector
  paths in the report now resolve from the saved group directory.

## Pre-adoption limits on equivalence

The indirect command projector uses 256 stack entries. Rust still adds
the partial counts and lends each selected command to K. The frozen
request and result take u32 command and draw counts. A Rust slice longer
than u32::MAX can panic in the adapter at the checked conversion, even
on a bypass. A wider input would need a continuation agreed with the
owners of the pass and its transfers. No such slice was tested.
The reserve helper independently tests checked u64 multiplication.
For byte sizes above 0xfffffffffffff000 the pool reports rounding
overflow as in the overflow-checked Rust oracle. This does not model
unchecked release wrapping for that synthetic input. A u32 draw count
times 20 cannot reach this range.

The early-return control checks each distinct generated binding used
directly in the two overlaid modules. It verifies a passing baseline,
then the named failure and the injected error number. Its scope excludes
other groups' internal calls. The original directory no longer needs
the hash trait, so those two controls use a separate reference test.
The joined portable check runs without a GPU. Full SDK behavior is
tested only on Apple hardware.

## Results for the initial two providers

The standalone release builds recorded 80 of 118 sites approved by Lean
and 38 residual. The residual checks remain in the executable. A clean
build and replay also ran against an absent Rust tree. The two suites
contributed 50 submit traces and 29 index limits. The SDK observer
contributed 49 enum conversions and 24 sampler observations. These are
part of the 1,055 primary vectors. The descriptor harness contributed 70
additional vectors. In total 119 tests passed on native O3, native
ASan/UBSan, Pilot and wasm32. The optimized native differential checked
a million generated byte sequences and a million word updates. The
joined graph contained 34 modules and passed 17 thread product checks.

All 40 targeted faults failed a running test. The supplemental
[descriptor sweep](oracle/plan-mutations.tsv) rejected 40 of 40.
Together the sweeps rejected 79 of 80. The first sweep exited 1 for
the [documented tie](mutation-survivors.tsv). The source of both
sweeps is the pair of group modules. The one-file checks use the same
committed vectors as the default gate.

## Shared table adoption

The lead's gm_order functions now handle shader layout lookup, archive
descriptor order and coalescing the maximum reflected minimum across
stages. Library registration itself is device-owned. The current adapter
packs keys in registration order for one K call. The archive producer
supplies the SDK ordinals and borrowed entry names. K builds a full key,
returns a unique insertion position and chooses whether to publish a
staged descriptor. The Rust collection retains descriptors at those
positions. The group still pays a linear byte copy on each lookup and
archive insertion. The snapshots are copied only for individual calls.
The reflection producer lends a vector of GmMinimum values. K reduces
and orders the vector before validation or transfer to a pipeline.

The typed arenas check object identity, build ordered groups and pair
pipeline work with its prepared descriptor, stage and minimum indices.
A tag-4 signal governs native result delivery. Rust still owns the actual
receiver, dispatch of SDK calls, typed retains and diagnostic payloads.
The new graph uses the lead's published 007 digest and integral sources.
It builds without copying any declarations into the group.

During adoption, refusing gm_resources_borrow left the selected
parity_compute_written_indexed_indirect_buffer test passing. The old
lookup and new typed lookup were separate. Both get and staged reads
now enter gm_resources_object, which checks the stored kind and index
with gm_object_read before calling gm_resources_borrow. Retesting
refused all 43 distinct direct entries. The earlier interrupted gate
had completed Metal and painter but did not finish its controls or save
the report. It is superseded by the post-merge check.

## Indirect adoption and wider inputs

The window issue described above was resolved by a private scan record.
GmRequest carries one u32 window. GmResourceScan keeps the full count and
absolute command address. A draw on the last command of a window is
dispatched before the next window starts. The last window alone can end
the encoder. A u64 byte reservation covers the whole pass. K reports a
size error before any acquisition when multiplication overflows.
Synthetic state jumps exercise the rollover without allocating a
multi-billion-command frame. No hardware run of that size was attempted.

The GmTransferBatch cursor advances when reusing a buffer or after a
successful new acquisition. Pipeline failure still leaves the reservation
with the submission. Each cache, release and recycle projects GmClamp
and the pool lengths into the existing K pool algorithm. The encoder
packet selects SDK calls and arguments. A spy replays the original Rust
setup and draw statements. Both fixed diagnostics are compared against
the original literals. Native error payloads from the driver are passed
through unchanged.

The upper 4,095 byte counts now follow the compiler overflow setting.
At the K overflow status the adapter performs one overflowing integer
addition. With checks enabled, the panic precedes any pool edit. Without
checks it resumes with the K zero-length selection. The same boundary
follows the original post-dispatch u32 increment. The stand-alone harness
uses rustc -C overflow-checks=yes and no independently of debug assertions.
A million generated tag sequences per setting exercise the byte-domain
scan against the extracted count_indexed_indirect. Input lengths cover
zero through 257 and include every byte value.

The first flight test tried a nonexistent min function and was rejected
with LSR0102. Explicit width checks fixed the test. The first selector
spy accepted a value in place of a reference and rustc issued E0308.
Only the spy signature changed. The original call is still extracted.

## Verification after adoption

The first table-only integration passed 246 Metal tests with five
ignored. One timing seed, m3_seeded_poll_deadline_that_moves_with_the_clock_never_polls,
failed again at metal/tests/m3_m4.rs line 491 with “12 waits”.
Cargo exited 101. The same binary passed that exact seed separately in
0.25 s with 12 other tests filtered out. No test was edited. This
table-only run stopped before painter.

After merging, npm run check reported “Gate exceeded its 60-second
budget” and “4 check(s) failed in 60.03s.” The three timed-out children
printed ETIMEDOUT. The four prescribed individual commands succeeded.
Budget inspection covered seven categories, the cap tests passed 22/22,
issue format passed and ref-check reported 337 LLP documents with 2,371
references in 66,386 files, zero errors and zero unchecked.

The dedicated [flight sweep](oracle/flight-mutations.tsv) exited 1
with 35 of 40 refused. At the u32 boundary the two clamp expressions
agree. The general reservation path also gives the same answer on
positive narrow counts, and the earlier guards exclude a zero-work
result. The other two changes flip a flag which only matters for cache
loading, outside either mutated call. The [effect sweep](oracle/effects-mutations.tsv)
refused all 40 changes including edits to the selector packets. Both
tables of raw results include syntax and contract rejections.

## Pre-registry run and coverage

The pre-change check passed on macOS arm64. The joined graph had 38 listed
providers and 50 frozen records. Lean approved 729 of 1,258 sites across
the graph on both native and wasm32. Imported modules overlap across
the individual build reports, so their totals cannot be added. Release
builds and all 138 tests also ran with RUST_TREE pointing at an absent
directory. The live and scratch copies of all 24 Metal integration test
files and all 27 painter Rust files matched byte for byte.

All 1,211 vectors ran in 138 tests on O3, ASan/UBSan, Pilot and wasm32.
The native generator ran nine sets of 1,000,000 comparisons, including
both overflow modes. The 62 selected faults each failed a running test.
The refreshed [table sweep](oracle/tables-mutations.tsv) including 40
Rust lookup vectors again refused 39 of 40 changes. The remaining
change alters the result only if gm_resources_bind returns false, which
its equal-length contract and unconditional success exclude. The sweep
exited 1. The combined five sweeps rejected 193 of 200. The seven
survivors are listed individually in [the exception table](mutation-survivors.tsv).

The complete Metal run passed 247 tests with five ignored, including
the earlier deadline case and every indexed_indirect and spike test.
The dependent exact-gpu-painter passed 60 with seven ignored. All 45
distinct direct bindings failed their selected tests when disabled.
The diagnostic control uses the original Rust text. The hash control
uses the reference hasher. All other controls run upstream cases.

The 192-line indirect.rs is complete at rung 3 under the Metal host
boundary. K controls the transfer cursor, three-slot pool, cache, command
count, encoder request order, early returns, both fixed errors, overflow
policy and clamp arguments. The native group executes the SDK calls.
Rust lends retained handles, projects commands, supplies hardware results
and runs an overflow operation only at the boundary selected by K. The
host skips the capacity query on an empty scan or bypass. Hardware testing
of multi-billion-command passes remains impractical. The rollover tests
start immediately before the boundary.

## Registration and preparation on compiler 3214567e

The pre-change gate on the same pin reproduced the counts above. The
39th provider, [gm_resource_registry.lsrk](gm_resource_registry.lsrk),
takes registration windows, owns the selection state and issues a
one-based token for the host loan. An exact shader/layout pair wins
even if a previous window yielded a compute fallback. The two stage
passes preserve first-match order across both the baked slot list and
reflection. Entry spellings are byte strings. They may contain NULs or
span windows. Archive insertion compares pieces of two keys without
concatenating the collection.

The vertex digest has a 104-byte continuation. Its private round,
padding and constant definitions come from the lead's vendored
[manifest hash source](../vendor/manifest/hash.lsrk). That provider's
compression functions are private to a different textual build graph.
The new layout path feeds lengths, enum tags, offsets and locations
directly in little-endian order. The continuation holds the chaining
words, unfinished block and byte position. No packed layout allocation
is needed. The adapter borrows names in spans of at most 1,024 bytes
when encoding an archive key. K reuses the shared key encoder on
16-target windows. Comparisons lend at most 4,096 bytes per side.

The caller lends eight GmPipelineWork and GmPrepared rows and eight
slots for native loans. K fills and drains the prefix and pairs a
successful completion with the optional archive entry. The host uses
K's issue and completion indices to reach the descriptor and receiver.
It no longer builds a pending tuple list or maintains a second FIFO.
Incoming render and compute minimum maps are projected once, then
consumed through the lead's directory. K formats the twelve resource
errors and the private missing-vertex diagnostic. Driver messages still
come from the native API.

The new Rust oracle compiles the original manifest stage and hash
bodies and the archive comparison type. It takes message expressions
from resources.rs and checks both empty and nonempty layouts, all six
vertex formats, both step tags, mixed byte lengths, missing reflection,
invalid input bytes, exact and fallback queries, and long archive keys.
No new K parameter is floating point. Vertex formats are integer tags.
The reduced native comparison used 2,000 inputs per category. The full
run used a million per category. Fixed tests exercise offsets at and above
the 32-bit boundary via synthetic continuation state. Physical multi-GiB
registries and memory exhaustion have not been tested.

During initial fixture construction the K compiler reported LSR0102
for missing replay helpers, LSR0108 for unnamed arguments and LSR0203
for a shared-record import with a remainder precondition. The latter
check now runs inside gm_resources_choose. Reusing a mutable prefix
gave LSR0105 and LSR1003. A separate 65-byte input tests the malformed
key path. All reduced checks subsequently passed.

The [first sweep](oracle/registry-initial.tsv) exited 1. Four changes
weakened a requires clause on lines 14, 216 and 295. Eleven new wasm32
ABI vectors supply malformed job counts, digest lengths and tags, and
key windows. Each must return ContractViolation. The [second sweep](oracle/registry-mutations.tsv)
rejected 40 of 40 at its fast stage, with no timeouts. The current six
provider results total 233 of 240. The seven older equivalent changes
remain documented. The initial registry sweep is historical. The normal
gate verifies [input hashes](oracle/sweeps.json) for the pin, providers,
joined dependencies, tests, vectors, sweep results and vendor files.
The 62 targeted refusals are from the pre-change gate, preserved for
the five unchanged providers. A stale result stops the check.

For the negative controls a test must pass and show that its selected
binding returned from K. A second build runs the corresponding stock
Rust tests with no K instrumentation. The latter pass their own tests
and fail the binding check. The controls share an execution for entries
reached by the same case. The hash and error controls add private probes
for otherwise inaccessible branches. An injected early return must also
fail the named test with the selected diagnostic. The reviewed adapter
digests protect uses of a result after the call. A change to a sibling
overlay affecting either file requires another review.

The remaining 570-line resources.rs row is partial. It still holds typed
payloads from the device registration and stage descriptors across SDK
completion. A registry token must name data valid through retirement.
[NOTES.md](NOTES.md) specifies the interface requested from the lead.
The two upstream test files remain replayed and indirect.rs remains
complete. No row was promoted in this pass.

## Final registry check

On macOS arm64 the default gate passed with 39 providers from 11 groups
and 227 exports. Lean approved 860 of 1,447 checks on each joined target,
leaving 587 residual. The registry graph alone including imports approved
425 of 591. The portable smoke test checked 17 thread products. Native O3,
ASan/UBSan, Pilot and wasm32 passed 147 tests apiece on 1,247 vectors.
The optimized comparison ran 15 sets of one million inputs. Build and
replay passed with RUST_TREE pointing to an absent directory.

Metal passed 247 tests with five ignored. Painter passed 60 with seven
ignored. This includes all eight indexed_indirect and seven spike cases.
All 24 Metal integration sources and 27 Painter Rust files in the joined
tree matched the originals byte for byte. All 47 bindings rejected both
the injected early return and a passing stock result without a K return.
Nine simulated stale inputs covering source, tests, vectors, shared and
vendor dependencies, recorded output, the wasm32 runner and the pin
were rejected. Both base files matched snapshot 007 byte for byte.

The first repository gate stopped with
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` Its four components passed
separately. A zsh wrapper tried to assign the read-only variable
`status` after the component run. The captured output showed success,
and a separate ref-check confirmed exit zero, 337 LLP documents,
2,371 references and zero unchecked. All seven budget categories,
22 caps tests and the issue format check passed.

The complete `npm run check` retry passed in 18.92 seconds.

## Reusing the six unchanged replays after integration

The lead took this group at f1b2fa18e0 after its lane retired. The first
combined runs failed at oracle/sweeps.py line 80 with
`AssertionError: stale mutation vendor_sha256`. The original 46-file
inventory moved two device imports from base 003 to 007 without changing
their bytes. The device owner added three shared modules and updated
bindings and view. That accounts for all 49 current files. The lead
checked all 48 provider blobs against the source tree and Git blob IDs.
The other file is the unchanged libm license. None of the six fixed
replays imports the device provider.

For the comparison, export the Metal directories from 8e08fdaf01 and
f1b2fa18e0 into separate scratch trees. Give each a fresh TMPDIR and
run `python3 ../oracle/group.py replay` in its resources directory.
Both generated programs were 142,604 bytes with SHA-256
`003d7e57b9a203461f72caaa24d988fdc2bf28a98fdde4cbf1fba638fc0ba982`.
Both passed 111 tests on all three arms. The source hash of generate
changed because the lead added an archive-only branch. The remaining
five generators, all six transitive K inputs, vectors and raw fault
tables matched the original record.

The [replay lock](oracle/replay-lock.json) pins the unchanged sweep
record and separately checks the current generator, complete vendor
inventory and emitted resource replay. The inventory digest uses the
sorted path-to-SHA-256 dictionary encoded as compact JSON. Ordinary
checks never update the lock. Fourteen isolated changes were rejected.
They covered the historical record, three vendor files, the replay
template, two vector files, the registry, a shared row, the wasm32
driver, a raw result, the generator, the emitted program and compiler
pin. The original 62 targeted refusals and 233 of 240 broad refusals
remain recorded. The seven equivalences are in mutation-survivors.tsv.
No unchanged K module was swept again.

The standalone check at 54dc3c2eb5 matched 79 observations across
15 Rust cases and the SDK fixture. It passed 147 tests per arm and
on wasm32 across 1,247 inputs, plus 15 million generated cases.
The six wasm32 replay modules totalled 203,577 bytes. The joined
graph exported 389 functions on both targets. Metal passed 247 with
five ignored and painter passed 60 with seven ignored. For all 47
bindings the checker refused both the injected early return and a
passing stock result without a K return. No coverage rung changed.

## Standalone audit preparation

The pre-audit run from an archive of 8e08fdaf01 reproduced the previous
evidence byte for byte. The current machine and Update 7 both identify
compiler 3214567e. The check reads the full commit from the executable,
compares it with the environment pin and obtains the reference version
from rustc. The silent-findings list has no Metal resources entry.
There are no f32 literals in this group's K. The group uses the published
integer and digest providers from base snapshot 007.

The check now stages the entire Metal graph in scratch so the shared
driver can create its intermediate evidence there. After all checks
pass, the wrapper publishes the new report in the target directory.
The SDK comes from the environment or xcrun. Apple-only steps are named
in the non-Apple report. The live controls derive binding names from
the adapter, and the runtime inventory separates direct calls from
reachable K helpers. The original contiguous gm_resources_collect
retains differential coverage at rung 2. It has no role in the runtime
archive lookup. The two test rows still describe replayed Rust suites.

A single command index or row count above u32::MAX now returns a width
refusal. The K operation leaves its output unchanged. Its tests check
the two neighboring values and both endpoints of the source range.
Older work drains before a refusal, and a debug allocation failure takes
precedence over the width error. In the original a cast of a command
ordinal above u32::MAX can truncate. The new explicit refusal at that
boundary is a documented limit of the partial row. The indirect pass
still spans multiple windows. When K reports the draw counter rollover,
the adapter uses the result of Rust's increment. Checked arithmetic
panics at the same point and wrapping arithmetic starts again at zero.

The first width build reported LSR0002 because `out` is reserved.
Renaming the parameter to `narrow` fixed it. The reduced comparison
passed 2,000 inputs per category and all five registration tests passed
with the joined overlay. The [initial width sweep](oracle/registry-width-initial.tsv)
exited 1 with two survivors. Weakening the job and ready count contract
or the message buffer contract accepted malformed input. The wasm32
runner now checks 33 malformed loans. The [updated sweep](oracle/registry-mutations.tsv)
refused all 40 in the fast stage. The five other providers kept their
verified results on the original pin.

The new [hash benchmark](oracle/audit-bench.csv) had medians of
26.08 ms Rust and 28.63 ms K for 100,000 keys. All eleven words matched
the historical baseline. The allocator observed zero calls in either
timed loop. The reservation and registration changes do not run in the
hash benchmark.

## Audit run from the archive

I extracted `git archive HEAD | tar -x -C "$dest"` at f4dbe0db71.
On macOS arm64 the full check ran from the extracted Metal parent with
LANE, LANE_ROOT and SDKROOT unset and an external build cache. All 411
files under Metal matched their pre-run SHA-256 values. Across the
archive zero files were newer than the start marker. With a second,
empty target directory and RUST_TREE, EXACT3_BASE and lane variables
unset, build and replay succeeded from the extracted repository root.
All six suites ran, with 150 tests in total. No Linux x86-64 runtime
was available locally. Linux remains unverified.

The full check passed all 150 tests on each of O3, ASan/UBSan, Pilot
and wasm32 using 1,254 fixed vectors. The wasm32 ABI runner also
checked 33 invalid loans. Sixteen generated sets of one million
comparisons passed. The joined graph approved 863 of 1,450 sites on
each target, with 587 residual. The registry graph approved 428 of
594 sites including imports. The source inventory contains 60 local
exports. Of these, 37 were controlled directly, 22 were reachable via
those bindings and one has differential evidence only. The 37 direct
and 11 shared bindings rejected all 48 early returns and all 48 passing
stock answers without K receipts in nine cases.

Metal passed 247 tests with five ignored and Painter passed 60 with
seven ignored. All 15 assigned cases ran through the joined adapter.
The 24 original Metal integration files and 27 Painter Rust files
matched the pinned sources byte for byte. The current six sweeps
rejected 233 of 240 mutations, with seven unchanged equivalences.
The 62 targeted faults retain their recorded results and compiler pin.

The first npm run check reported
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`Gate exceeded its 60-second budget.` at 60.03 seconds. Reference
checking passed separately with 337 documents, 2,371 references, no
errors and zero unchecked. The complete retry passed in 40.82 seconds.

## Merge with 2eb275736a

The independent audit writes its report under the target directory.
The parent now clears both possible stale reports, passes the base
snapshot directory explicitly and copies the fresh result into its
scratch group directory. The published JSON is the unchanged output
of the audit at 1274e566b9. The six K providers are unchanged. The
registry record now includes integration's revised sweep. The shared
1,055-expression replay still generates identical K.

The audit replayed 1,254 observations in 150 tests per build and
verified 62 targeted refusals. All 48 early returns and 48 substitutions
of stock answers were caught. The joined Metal and painter runs passed
247 and 60 tests with five and seven ignored respectively.
