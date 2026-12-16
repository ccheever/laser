# Android hybrid research

## Field traits

The first graph imports AhDecodedFieldHints from the frozen sibling
declarations. Both targets build directly. Lean approved 10 of 10 sites
on each. The 87 vectors combine the unit case, walking bits, field
boundaries and a deterministic generator. All three K execution modes
agreed on the packed word and every unpacked field. A short destination
retains a sentinel. No host work occurs during packing. The unpacker
writes nine caller-owned words. At that checkpoint Rust still owned the other
field operations.

For the baseline use the same million argument tuples in both optimized
packers, sum the output words and alternate execution order. Report raw
elapsed nanoseconds and heap allocations after a warm-up, without claiming
whole-session speed. Keep Rust in place.

[Raw pairs](oracle/bench.tsv) use that rule, with K called through the
generated ABI. Median time per million packs was 5.096 ms for Rust and
14.409 ms for K on the shared Linux host. The Rust allocator counted
zero bytes in each loop. The K packer uses only scalars and the ABI
output word. The counter cannot see allocations made outside Rust.
The host was busy and the comparison includes the ABI. This baseline
does not qualify adoption. The first attempt to run the test-profile
binary gave `debug/examples/compare: No such file or directory`. The
measurement uses the dev example with exact-android optimized at 3.

## Strict UTF-16

The decoder accepts little-endian pairs and stages a complete size and
validity pass before calling base_encode_scalar from base 006. An invalid
stream and a short output leave the entire loan untouched. Sixteen-bit
code units use byte pairs since K has no u16 slice. The two passes
avoid allocating an extra copy. Native, forced checks, Pilot and wasm32
agree on the 85 additional cases, including all samples in jni_measure.
The combined graph retained 51 runtime checks out of 132. An entry
consisting of unused imports failed with LSR0202. The archive joins
leaf bodies and still imports records and base text. Standalone replay
exercises the original sibling graph. See the lead blocker log.

The ad hoc flags exact_native, exact_canvas_images and exact_dynamic_colours
omitted prerequisite selections. Cargo reported

```text
error[E0425]: cannot find type `Entry` in this scope
```
at scene/src/entry_index.rs:58
and `could not compile exact-scene (lib) due to 167 previous errors`.
Use the complete android-hybrid-images unit selection. A separate direct
rustc experiment gave E0463 for exact_android. Cargo examples resolve
the pinned dependencies and are used for all reported results.

## Scene row projection

The scene port has neither a FieldHints catalogue nor the typed
Snapshot::row implementation. The local ah_fields_row uses a binary
search on a sorted loan of eleven-word records. The adapter lends the
entire table, leaving lookup and absence to K. Use the scene provider
when available. The unchanged scene/bytes.lsrk supplies the private
little-endian writer by a scratch join. Its types file is vendored
unchanged. The delta group now supplies the shared colour rotation
ah_delta_rgba_to_argb. The probe covered actual search, decimal,
captured-submit and reveal/conceal plans plus a recoloured scene
through Producer::walked. Rust still constructs the scene and owns the
session object. Projecting the whole table per node in the adapter
can cost quadratic work per frame. A production integration should
lend a single retained row array per revision.

## Reconciliation

The field owns four independent buffers. Empty pending text needs its
own presence flag. A copied header lets K postpone publishing the
saturating post decrement and the composing/queued flags until after
checking every affected loan. The adapter maps those prefixes to the
public Rust strings. It currently copies and validates the old strings
on each step. The native generator additionally carries the buffers
across a million steps, comparing the entire visible state at each one.
An all-ones count refuses increment and retains the old contents. This
is a K ABI refusal outside the nonoverflowing Rust counter domain.

The first UTF-16 sweep had 12 survivors among 100 edits. Some mistakes
were masked by errors from the scalar emitter. Prefixing boundary scalars
with ASCII exposes a partial write on a one-byte-short destination.
A zero-sized output on malformed input checks error precedence. Repeated
with these vectors, 102 of 108 edits failed. The remaining six are
equivalent on valid loans and listed in mutation-survivors.tsv.

## Selection and integration

The stock image unit in loop/tables/units/android-hybrid-images.toml ran
39 library tests and failed one of six fields_1246 cases at line 468.
The Shop fixture returned the following boot errors in succession.

```
plan uses node.NativeView, which requires --cfg exact_native --cfg exact_native_views on android/hybrid
Android app-owned operations require exact_local_calls
```

The second failure was in the harvest after enabling native views alone.
Shop imports local/item-code and local/item-entry. The package now gets
the two additional cfgs and app-modules selected by android/hybrid/build.sh
lines 329–340. The scratch build script announces them for both the
unmodified library and the adapter. The Rust source, plans and all tests
remain identical between those selections except for replacing the field
implementation in the adapter run. The reference then passed 41 library
and six fields_1246 cases. The first integrated corpus had 95 frame encodings, 99
UTF-16 streams, 87 trait pairs and 377 transitions. The native stress
runner compares a million inputs in each of the latter three categories.
Its memory counter measures Rust allocator traffic only.

## Adapter check

The full hostless Cargo run passed 178 tests with 12 Android and JVM
cases ignored by the reference. Eight separate missing-call mutations
in the scratch adapter each failed a real Rust assertion. All 17 directed
K faults failed a named replay test. The first 60-edit hints sweep left
three changes alive. The fixture plans had too few rows to force a
successful search on the right of the midpoint. A seven-row fixture caught both
wrong search decisions. A 124-edit repeat showed five survivors,
including the previous equivalent edit. A ten-row fixture forces a
bad stride to read beyond the final row. An explicit clear light colour
and a dark word with odd alpha separate the colour flag from the
payload and expose dropping the low bit. The first unbounded search
mutation failed to terminate at m35. The driver now bounds each child
to 15 seconds of CPU. Such a failure counts as refused in kmutate,
which also counts compile failures. Directed seeds require a named
failed test, and each adapter bypass must fail an actual Rust test.

## Timing after integration

[The joined library samples](oracle/bench-final.tsv) used the same
inputs and order as the first pack comparison. The medians for nine
pairs were 2.061 ms Rust and 7.000 ms K per million. Both loops again
recorded zero Rust allocator bytes, and all checksums were 262143508704.
The roughly 3.4-fold time ratio includes generated ABI overhead. Host
load varied. The difference between sessions is too noisy to attribute
to a code change. Keep shipping Rust. This measures neither the cost of
transferring whole scene tables nor editor string allocation.

## Dependencies and scope

The compiler's shared declarations remove the need to concatenate
types.lsrk. The graph imports two flat records. The unmodified base
text file matches snapshots 005 and 006. The two unchanged scene files
match the merged upstream revision. The field group uses no platform
float operations. No OS request is needed for this group. See PLAN.md
for the request, reply and cleanup sequence for writers that need one.
The only native text access here is borrowed bytes. K cannot use the
test adapter to satisfy a compile-time Rust call. Constant masks are
copied from K and the two trait functions are forwarded at runtime.

Cargo's inverse tree at depth one contains only exact-android.
An Android emulator and SDK are outside this run, and the reference
keeps twelve platform tests ignored. Two field integration cases
never exercise a field operation. The hostless suite tests the adapter
in a largely Rust session. That first field-only run supplies no evidence about the other groups
or a real downstream package. The joint trial below adds navigation.

## Mechanical mutation results

Each file was exercised with kmutate and the committed replay for that
behavior. The four final reports contain 577 edits. The 569 refusals
include compile checks, assertion failures and nontermination stopped
by a per-process CPU cap. The tool reported no wall timeouts. Its
nonzero exit on UTF-16 and hints reports eight survivors. The six UTF-16
changes affect unreachable branches after preflight. The lookup changes
alter the pivot and compare for equality after equality has returned.
See [mutation-survivors.tsv](mutation-survivors.tsv) for each argument.

| Source | Tried | Refused | Equivalent |
|---|---:|---:|---:|
| [Traits](oracle/traits.tsv) | 107 | 107 | 0 |
| [UTF-16](oracle/utf16.tsv) | 108 | 102 | 6 |
| [Frame projection](oracle/hints.tsv) | 114 | 112 | 2 |
| [Reconciliation](oracle/reconcile.tsv) | 248 | 248 | 0 |

Rerun the whole set with `./check.sh audit`. The usual `./check.sh`
checks all four reports against current source lines and the exact
survivor list, and seeds its own directed faults afresh. The archived
runs used the same module inputs as the final corpus. The first traits
run predated the other modules. The frame suite grew from 95 to 205
vectors. UTF-16 and reconciliation each retained their own expanded
inputs when the frame vectors changed.

## Final differential and boundaries

The 768-vector corpus passed all nine tests under Native -O3, forced
checks with ASan/UBSan and Pilot, then passed direct wasm32 execution.
Both Lean builds approved 172 of 252 sites with 80 residual sites.
With fresh caches and RUST_TREE pointing at a nonexistent path, both
builds and three-arm replay passed. The two wasm32 binaries were byte
identical. The external test host ran all 768 cases on the cold binary.

[The native comparison](oracle/compare.rs) also exercises 257 rows
with gaps and independently generated trait and colour words. Four
million native comparisons found no difference. Of the million frames
432,440 carried a field. Of the million UTF-16 inputs 503,163 were
malformed. The million edit operations returned true 293,533 times.
The remaining million comparisons covered both packing and unpacking.
These inputs are deterministic and the timings measure packing alone.

The scratch adapter kept the original inline test module and the 73
other Rust files byte for byte. Its 178 tests passed with 12 ignored
again. Bypassing any of the eight forwarding entries failed exactly
one selected assertion. The operating system, Kotlin host and real
device are outside that measurement. No independent review is claimed.

The [final evidence](evidence.json) adds six directed probes for a total
of 23. Every one caused a named three-arm replay failure. All eight
missing-call probes again failed their selected Rust test.

[The confirmation run](oracle/bench-confirm.tsv) used the same workload
with Cargo verbose output. Despite the profile-wide dev summary, both
the exact_android and compare rustc invocations carried `-C opt-level=3`.
The nine-pair medians were 1.783 ms for Rust and 8.781 ms for K.
Every pair again had the same checksum and zero Rust allocator bytes.

## Joining the groups

The generated reader in oracle/shared.py accepts each frozen record
by value. A second sibling imports both the record and that reader.
It builds the record with a distinct integer for each field. All 31
passed the three test arms. Native and wasm32 compiled the same graph.
The four sums independently produced LSR0101 and LSR0203 as imports.
Joining their consumers in scratch passed all four cases. Private
scene helpers and the single-library export rule still require joining
bodies. All original shared names and layouts remain intact.

## Integrated navigation

The lead also owns the navigation group. Both field and entry adapters
use the same generated library. The integrated run passed the 178
hostless tests with 12 ignored, plus 12 successes and one ignored in
the separate Back-to-first-tab configuration. All 15 bypasses triggered
a real Rust assertion. The additional seven are listed in evidence.json.
The navigation group keeps separate evidence for its own differential.

The initial combined graph and its rebuild on compiler update 4 each
had 466 Lean approvals of 785 sites on both targets. The 319 residual
sites retain their runtime checks. Compared with the original field
library, this graph also includes the two navigation implementations,
the private scene entry index and the scene record declarations. The
release composer takes the placeholder bit directly from the unchanged
route/project.lsrk file. It includes a single scene byte writer. The
scene and route providers still compare byte-for-byte after the merge.

## Indexed visit lookup on compiler update 4

The scene provider now supplies the visit index in addition to the
coverage walk. The navigation group reuses it before each coverage
pass and selects the last entry for a duplicate key. This corrected a
difference for repeated visits. The two-target joined graph has 507
approvals and 345 residual sites out of 852 on each target. Relative
to the earlier join, the index and its callers added 41 approved
and 26 runtime-checked sites. The [navigation notes](navigation/research.md)
give the failed cutpoints and the differential and mutation trials.

The joint check also calls every entry export directly from the
joined Wasm module. Its memory and imports are checked by the same
driver as the navigation-only graph. This catches conflicts between
groups in the release build. Host integration, the missing dependent
and the two field stand-ins remain the boundaries of this result.

## Effects

The capture reads the loader's resolved requests and the engine's opaque
capabilities. K chooses whether to publish a preload, owns queue order,
and returns handle IDs to the lender for dispatch or release. The bridge
uses Rust Plan and loader calls to obtain those requests. It keeps
opaque objects alive and performs Ibex promise completion and delivery.
This does not demonstrate K decoding an application plan or running
an engine. A pending request can be completed before it has left the
started queue. A third dispatch state retains such a request until take
while preventing double completion. The live clock receives monotonic
nanoseconds on suspend and resume, so the duration is subtracted before
conversion. A wake is an exchange of numbered operations with engine
verdicts. K decides pre-drain, early return, retry, pump and retirement.
Rust still samples Instant and formats verdicts using the engine's Debug.

The pinned comparison accepted 510,797 header inputs and refused 489,203.
It found 93,538 eligible preloads. Encoding headers and full requests
also matched a million generated inputs each. The 256 header limit
comes from the original decoder. Scratch for two spans per pair is
4,096 bytes. The paired median for 100,000 decodes was 17.64 ms in Rust
and 41.79 ms via K. Both include owned Vec and string materialization.
The adapter initializes scratch for every call. No shared-memory or
Android timing follows from the sample. The 32 edits per file sample
the space. They do not exhaust it. The check repeats directed edits and
validates each archived source line. Audit repeats the mechanical runs.

## Session measurement

The fixed measurer and span builder intentionally count different
units. A supplementary scalar is one character for natural width and
two UTF-16 code units for the span. Key construction preserves NUL
bytes and all run boundaries. Releasing the table before the external
measure call matters because another request can be issued before the
first returns. The new key is inserted at the current clock on return.

A seeded comparison found a negative-zero width at iteration 41. The
first clamp let that sign through. On the pinned Rust toolchain the
second operand wins a zero tie. Explicitly choosing the clamped bound
fixed both a negative zero offer and a negative zero natural width.
The shared base 006 ceiling implementation agrees at the wrapping
threshold and on ratios that overflow to infinity.

The cache uses FNV-1a only to select a chain. The strings costarring
and liquid hash to the same 32-bit value. Their different lengths and
bytes exercise the comparison after the hash. The failure of the first
mutation sample to distinguish these inputs motivated a collision test.
The format for incremental face delivery also needed a separate face
count. Missing shaper state preserves the old cursor. An existing shaper
can report fewer faces than the cursor after invalidation. In that case
a published removal must store the reduced count.

The separate Rust guard simulation records operations in order,
including pending exceptions, array reads and deletion of a local
reference. Eight wake and eight environment scenarios accompany
forty guarded measurements. The inline-text reference provides 102
keys. A second observer compares all 32,797 cache calls directly with
native K, including 12,303 hits, evictions and a forced clock rollover.
This complements the prefix replay on the other targets. The EXGL
capture holds 68 deltas. Face keys and glyph-line strings are inputs.
The outer tail writer does no shaping or interpretation of glyph bytes.
The three captured stack members use the original plan table, and the
three environment changes check the shaper clock after reset. The
session-scoped platform provider has no K implementation under
text/android at the integration pin. The Tier-2 bridge is partial.

For 100,000 fixed measurements at width cycling from 0 to 129 the
median elapsed times were 3.98 ms in Rust and 16.84 ms via the K
entry. Both loops consume the height bits and require equal checksums.
The host was busy and the nine paired samples vary considerably.
Fixed measurement has three output words and no cache allocation.
The cache fixture separately checks that the table remains unallocated
on a cold session. At first use K borrows 163,856 table bytes plus
variable length key storage. This is a cost for short sessions.
The generated ABI comparison also checked a million non-NaN binary32
inputs against libm 0.2.16 ceilf. The Rust platform implementation
differed on zero inputs.

## Motion

The upstream Exact Motion graph provides the engine, recognizer, DSL
and reorder algorithms through its own typed bridge. The Android layer
uses that graph unchanged. The separate symbol prefix lets both K
archives supply their own helper sets. The Wasm replay checks the Android
decisions with borrowed results. The native adapter also calls the K
engine. Frame and registration sequencing and the historical snapshot
maps still live in Rust. A complete replacement depends on delta and
session carrying those maps into the K owner.

The 64-slot frame generated from seed 0x75b3a80712aa355d occupies 1,520
bytes. Its K scratch loan is 6,080 bytes, including both merge runs.
Both adapters also allocate the returned descriptor lists and strings.
For 5,000 decodes per sample the median elapsed time on the shared Linux
host was 64.89 ms for Rust and 135.87 ms through the K bridge. The nine
paired elapsed times in nanoseconds were

```
50851458 108484969
53200064 145019525
76830930 167031318
78883831 190179549
106692949 196433658
64886488 135865683
79923972 129497983
51696908 131636984
50219600 111526214
```

The raw benchmark includes the K descriptor to provider conversion.
The command is `./motion/check.sh bench`. Signed zeros and infinities
compare by bits. Floating NaNs compare by class. During capture two
signaling NaNs became quiet when widened to Rust doubles.

## Dynamic colours and material

The schema image supplies every material and neutral role. The engine
inset provider supplies border shading. Luminance uses the single
precision power routine from base 006. An independent native comparison
uses the Cargo graph's libm 0.2.16. All one million results matched. The
platform powf path produced 81,866 different luminance words, with at
most three units in the last place between the floating point results
on this machine. Both ends of the contrast switch between grey channel
117 and 118 are exercised.

For 200,000 palette imports per sample the medians were 2.226 ms in
Rust and 3.535 ms through the generated K ABI. The input and result
each take 96 bytes. The session lends another 96 bytes when comparing
a previous palette. Each material record takes five words. A projection
loans twelve words per ancestor, bounded by the original depth of 256.
The unoptimized snapshot bridge also retains the original ancestor
maps, dirty sets and scene accesses. The paired nanosecond samples from
`./colours/check.sh bench` were

```
1419000 3426715
1427373 3842489
2485692 3404191
1494103 5077243
1406692 3381026
2953504 3504591
2282917 3608597
2225581 3614026
2295996 3534606
```

## Media

The three wire readers share framing but have different completion
contracts. EXVD checks every byte of the tail and UTF-8 of each
source. EXVC accepts additional tails and keeps override order.
EXTF accepts only four flag combinations, checks finite coordinates
and supplies the positive zero angle when omitted. Short storage
and malformed input have separate results. The differential includes
all truncated prefixes of one sample of each format.

For each encoder the input loan preserves revision events separately
from the snapshot. Rust supplies a sorted snapshot projection and
the prior membership, which the session still retains across frames.
K determines dirty roots, updates membership, traverses children,
orders overrides and emits the wire. The SVG traversal visits children
in reverse and keeps the last visit for equal relative sites. The
sort uses two words per visited row, in addition to the membership,
visit and stack areas. Copying all projected snapshot keys in the
adapter is expensive. The delta owner should lend indexed storage
directly when it replaces those maps.

The icon conversion uses schema symbol resolution and the whole-path
flag of the SVG provider, with the original split on semicolons.
Coordinates first round in binary32, then exact-num performs decimal
formatting on their lossless binary64 widening. A K wrapper around
base_roundf and Rust using libm agree on finite inputs. The generated
tests include invalid UTF-8, dangling commas, alternative view boxes,
multiple commands, flags, exponent overflow, maximum declared counts,
aliases, controls and absent rows. The href test records fence and
dialog stops and the result of live URL resolution. The engine is
still responsible for the call and the session retains its authority.

## Native views

The EXNV decoder preserves the wire sequence. It gathers keys of
removals and upserts in one loan and uses base_sort32 from snapshot
006 for an independent permutation. Adjacent equal IDs refuse the
entire proposal. Ordering the keys adds two u32 words per ID to the
decoded result storage. Both empty tags and empty property strings
are legal on input. The writer supplies an empty object only when
splitting the scene payload. It reports membership change independently
of byte count, including an empty whole frame.

The scene still supplies the inherited inert bit. The supplemental
cover test changes a parent independently of a revision and observes
the actual ordered updates before and after acknowledging them. This
caught an early return in the adapter that two route tests missed.
Telemetry from the revision observer includes props-only edits, node
removals, parent changes and absent rows. The ledger leaves the host
case partial because the session stores and indexes its keys.

## Media and view baselines on 91ed8193

Nine paired measurements in each group's optimized bench mode gave
medians of 13.27 ms in Rust and 8.10 ms in K for 100,000 reads of
a 132-byte EXVC frame. The K reader borrowed a 2,048-byte output
array. The Rust call built and dropped the owned result. The 200,000
native map payload splits took 3.58 ms in Rust and 25.50 ms in K.
Both splitters borrow their input and use no output allocation.
The K entry checks every UTF-8 byte in the loan. The Rust function
receives a str with that invariant already established.

## Dialogs

Canonical EXDG bytes give the retained cache a representation with the
same equality test as the Rust value. This works only on the writer's
output. An arbitrary decoded input may encode truth using any nonzero
byte. The reader accepts and normalizes it. The writer emits one.
Keeping byte counts and word counts separate also distinguishes
consuming a valid prefix from accepting the entire input.

The native run compared every field, including UTF-8 ranges, stack
order and consumed bytes. Of a million generated inputs each, 425,090
whole and 517,097 prefix reads succeeded. Neither comparison disagreed.
On the 253-byte benchmark the median of nine paired 100,000-read
samples was 72.97 ms in Rust and 50.24 ms in K. The Rust benchmark
constructs and drops strings and vectors. K borrows the frame and uses
a reusable 640-byte descriptor array. The Rust-facing adapter copies
strings at publication, outside the measured K call.

The first mechanical samples missed capacity checks and the distinction
between a clean cache and a dirty but equal frame. Direct boundary
tests exercise exact-fit and one-short buffers, the old image on a
clean update, a forced identical update and a final empty emission.
The projection case includes a repeated child, a cycle, an inner
dialog and two joined fragments. The host still owns storage for the
session and its engine, including the deferred command queue.

## Scene delta

The harness records argument and result bytes around the individual
Rust operations before substituting the K writers. The mask replay
uses requests observed at the entrance to the original mask merger,
including duplicates. The comparison covers node order, sent-child
suppression, generation renewal, header order, geometry, paint,
scrolling, typography, accessibility and motion bytes. The field
hint encoder shares the delta colour conversion. The mutation
selection for hints now covers all 114 possible edits.

The integration still needs the full side-table and incremental
storage contract. See the upstream scene coverage rows for read,
revision and snapshot. The adapter gathers the sorted tree from
the Rust scene and session, and calls the existing invalidation
walks. Delta's mask merge and byte sections run in K. The VM test
of the canvas verifies the opaque cover and routed cover against
the resulting bytes, including the negative controls. Its separate
Kotlin build runs with the SDK selection in the root JVM mode.

Skipping paint did not make the dark mode test fail. The test
compares buffers whose text bytes also change. The replacement
control decodes the wire sections in the accessibility regression,
so it detects the missing paint bytes. The first mechanical run
also missed revision destination checks, short headers and a
four-byte empty child list. Dedicated buffer cases exercise them.

Nine paired samples of 200,000 writes of a 39-byte UTF-8 string
give medians of 8.06 ns per call for Rust and 45.16 ns for K via
the generated ABI. The samples vary considerably under load.
The output occupies 43 bytes. Each side reuses 256 bytes with
no allocation during a write. K writes the four-byte length and
then copies the bytes in a loop. The raw sample in
`delta/oracle/bench.tsv` records whole batches in nanoseconds.

The motion flag for a second curve requires both support and the
row bit. A mutation replacing the conjunction with disjunction
survived until the replay tried each input alone. The motion
binary search has one equivalent comparator edit recorded in
`delta/mutation-survivors.tsv`. The tree cases include a missing
root, a repeated child, a full work stack and exact output space.
An absent clip with nonzero unused coordinates tests the reuse
of a stale record, which the Rust projection normally clears.

## Flight

A single transition function owns one publication at a time.
The replay supplies recorded completions one at a time, verifies
every intermediate request number, then compares the result and
all twelve persistent words. A take that observes an existing loan
requests no work. When an engine refuses an acknowledgement the
same loan is retained. The next publication after a local refusal
uses the current snapshot and receives a fresh identity. The
adapter never retains a pointer across an engine call.

The first input corpus covered every real effect except 22 through
24. Those are the disabled-colour branch and failing snapshot
application. Private K cases drive these paths to the retry limit.
The inactive Rust enum stores no payload. A private test dirties
the hidden sequence word to catch a read after retirement. The
single exported ABI can also be disabled for individual operations
by the test package. The normal joined package has no such switch.

The sequence lookup baseline alternates native Rust and the K ABI.
Nine batches of one million queries after warmup measured medians
of 5.37 and 13.46 ns per call respectively. K borrowed the same
two 104-byte arrays every time. Neither side allocates per call.
The checksums and paired times are in `flight/oracle/bench.tsv`.

## Session

The scene port supplies the eight-word header, numeric lookup,
revision and generation test and input flags. The adapter lends
one requested slot, the original revision, effect interactivity
and inherited inert. It uses the native snapshot's exception path
for chrome. The core-link colour predicates consume high and low
halves of every binding word. Rust still provides the role bit,
engine, plan decoder, bytecode, app state
and general loader. K chooses the next action after post and drain,
including whether to pump as an activation.

The first timing run compared a ready record to a full snapshot
lookup. A second run timed the projection as well. The median for
the Rust call was 144.36 ns. The K ABI took 15.20 ns with a prepared
record and 137.54 ns including projection. The measurement rotates
three arms in nine batches of 200,000 after warmup. The fixture
is one live input on a small tree. The 64-byte row loan and 72-byte
metadata loan are on the stack. The comparison excludes boot and
does not measure an entire input turn. See
[session measurements](session/oracle/bench.tsv).

## Window

A mechanical change to the maximum comparison exposed a real
difference between the first K version and the pinned Rust binary.
For opposite signed zeros, Rust selected the second operand on
this host in debug and release. The revised tests send both
orders to resize and compare the raw padding bits. The maximum
also handles a NaN on either side. The two surviving naming edits
use the scalar path for some or all of an already validated repeated
byte. That optimization only runs after the 65th scheme byte.

[Window measurements](window/oracle/bench.tsv) use the Rust
function from the pin, the generated ABI and that ABI followed
by constructing the same owned string. Median times were 78.18,
21.95 and 57.68 ns. The final run compiled the extracted original
function and window/oracle/native.rs together with rustc --test -O,
linking the same release archive as the comparison. The check's
bench mode builds that driver in the full package. Nine rotated
batches of 200,000 calls after warmup cycle four short inputs.
The K name buffer is 65 bytes independent of input length. A
four-megabyte scheme is covered by replay, outside the timing set.
The Rust call still owns the public error string and formatting.

## Window integration and JNI

The joined native and Wasm build through window approved 3,481
of 6,116 sites on each target. The check exposed JNI on Linux in a
test-only build of the scratch package. The function table tests
can observe the exact UTF-16 units and the bytes passed to ThrowNew.
They leave Android reference lifetime, object identity, pending
thread exceptions and activity delivery unverified. The two
platform-only files forward clipboard and palette operations to
existing session work. The group has no independent copy of the
session, scene or application registry.

A byte literal needs a named slice before indexing. A field
replacement in the first Rust probe also matched loader_now_ms.
The probe now replaces the longer name first. Mechanical testing
found missing short-output cases for the count-only first chunk
and the second scalar on a partly filled string loan.

[JNI measurements](jni/oracle/bench.tsv) use the optimized test
driver for 200,000 calls per batch across nine rotated batches
after warmup. The median original UTF-16 conversion was 303.35 ns,
the K conversion into a prepared byte slice 188.33 ns and the
adapter 385.76 ns. The replacement spends additional time allocating
and collecting 16-bit words. Its temporary byte allocation is at
most 128 KiB per chunk in addition to the owned result. The sample
includes embedded NUL, supplementary scalars and bidirectional text.
It excludes calls to ART. No whole-session speed gain follows from
these measurements.

## Compiler update 6 and retained storage

Each of the 14 groups now has a standalone coverage ledger and
a check. The compiler changed during two overlapping comparisons
on 2026-12-15. The partial aggregate logs and the two queued runs
from update 5 are excluded from the final counts. A later launch
overlapped the installation of the scope table and stopped before
the adapter phase. The new aggregate copies all group sources before
starting workers. Two checks may overlap the K-only phases. The
existing package lease keeps the Rust captures and replacements
exclusive through the end of each suite.

The shared AhScopeKey record now crosses the K module boundary
for a session-owned table. A binary radix tree replaces the
material adapter's persistent HashMap. K owns lookup, insertion,
overwrite, deletion, recycling and reset, plus the sets used when
walking a changed scope. A four-word header and two six-word slots
per key suffice, with the last internal slot unused. The caller
retains a zero-extended bank and grows it only after an unsuccessful
insert. There is no scan of prior scene IDs on insertion. On one
million generated operations K matched the reference, including
106,223 successful removals and ten growths. The table carries
IDs 0 and u32::MAX as ordinary keys. A separate three-arm sequence
covers shared prefixes, overwrites, reuse and reset. The tests
also exercise exact and one-word-short banks.

The compiler's borrowed arenas end at the invocation boundary.
The native owner ABI needs one root and fixed initial storage.
Neither makes Android VM pointers, Plan or a Rust Snapshot usable
as K values. The session lends compact data to the existing K
owners. Retained values are represented by offsets or IDs. Keeping
the host's objects and effects outside the K release remains a
limitation of these partial rows.

## Combined results on compiler update 6

The full check passed on Linux x86_64 with glibc 2.39 and Rust
1.100.1. The pins are Laser `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`
and Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The [root
evidence](evidence.json) records the manifest order and exit codes.
Each group's evidence contains its own commands and samples. All
134 vendored K files matched blobs in the merged Exact3 port at
b6a8643bd7. Every copy from base matched snapshot 006.

The joined library built for native and wasm32. Lean approved 3,545
sites on each target and left 2,703 residual. The shared declaration
probe covered 31 imported records and four locally joined sums.
The lead reference selection passed 47 tests. With the replacements
installed together, the unchanged host suite passed 178 and ignored
12. The alternate tab configuration passed 12 and ignored one.
The latter overlaps the main suite.

| Group | Three-arm tests | Vectors | Native cases | Directed faults caught | Mechanical edits refused | Edits tried | Bypasses caught |
|---|---:|---:|---:|---:|---:|---:|---:|
| lead | 9 | 768 | 4,000,000 | 23 | 569 | 577 | 15 |
| effects | 13 | 385 | 4,000,000 | 12 | 158 | 160 | 30 |
| text | 12 | 277 | 2,000,000 | 8 | 126 | 128 | 9 |
| motion | 10 | 125 | 1,000,000 | 12 | 102 | 106 | 11 |
| colours | 16 | 507 | 3,000,000 | 21 | 108 | 110 | 16 |
| media | 15 | 386 | 4,000,000 | 14 | 124 | 128 | 8 |
| views | 9 | 236 | 2,000,000 | 12 | 93 | 96 | 7 |
| navigation | 13 | 586 | 1,000,000 | 14 | 128 | 128 | 0 |
| dialogs | 15 | 338 | 2,000,000 | 18 | 142 | 144 | 21 |
| delta | 16 | 2,579 | 2,000,000 | 20 | 129 | 130 | 19 |
| flight | 7 | 293 | 1,000,000 | 16 | 88 | 88 | 21 |
| session | 7 | 255 | 1,000,000 | 18 | 85 | 86 | 10 |
| window | 8 | 64 | 1,000,000 | 16 | 80 | 82 | 9 |
| jni | 6 | 82 | 4,000,000 | 20 | 90 | 90 | 13 |
| Total | 156 | 6,881 | 32,000,000 | 224 | 2,022 | 2,053 | 189 |

Each vector count is the number of Rust observations replayed in K.
The three arms are native optimized, forced checks with sanitizers
and Pilot. The Wasm replay matched the vector count in every group.
Native counts add the primary generated comparisons by entry point.
The same input can exercise several entries. The separate platform
math comparisons are excluded.

The lead's 15 bypasses include all seven navigation calls. The other
groups ran their own bypass checks. Directed edits were executed
again. The standard check reviewed the recorded mechanical samples
against the source. Of 2,053 sampled edits, 31 survived. Each has
an equivalence argument in the corresponding mutation-survivors.tsv.
Run `./check.sh audit` to generate fresh samples.

The 36 files with differential evidence contain 15,209 physical
Rust lines. Of the 30 source rows, 24 still have Rust or host work.
Only six test files have full input replay. The remaining 38 files
account for 24,524 lines. Two are the JNI clipboard and palette
bridges. The other 36 contain platform, source, feature, engine or
other tests without complete replay. Passing a Rust suite alone
cannot promote those files. The workspace has no dependent of
exact-android, so none of the rows reaches rung 3.

### Field packing on the joined release

The [nine measured pairs](oracle/bench-335a4d45.tsv) use the same
field packer protocol as the original baseline. The median for a
million calls was 3.008 ms in Rust (1.735 to 6.251 ms) and 16.115 ms
through the K ABI (12.292 to 17.336 ms). K was slower in every pair.
Checksums were 262143508704 throughout. The Rust allocator counted
zero bytes in both loops. The earlier limitations apply. This was
a shared host during another build. The timings include ABI overhead
and say little about the cost of a complete Android frame.

### Disabled Back control

The optional predictive Back fixture has an incompatible expectation
at the Rust pin. The disabled-guard-top case in
`tests/predictive_back/jvm.rs` sets up a disabled Back button, expects
an accepted turn at line 75 and then expects the top visit to change.
The stock engine's `dispatch_dialog_back` drops this event. The session
returns false. Both the unmodified package and the adapter fail before
invoking Kotlin. A diagnostic in a separate scratch package identified
the fifth case. No test or reference behavior was changed for the run.

The engine's expected behavior is covered in
`engine/core-engine/tests/audit_p2p3_regressions.rs`. Its regression
passed when run from the reference root with the pinned Rust compiler.

```sh
RUSTFLAGS="--cfg exact_native" cargo test --offline --locked \
  -p exact-core-engine --test audit_p2p3_regressions -- \
  disabled_back_keeps_the_editor_until_its_own_control_is_enabled --exact
```

### Host suites run separately

With the final 14-group library, the optional `./check.sh jvm`
ran four ignored tests. Pointer occlusion, the full and stub Kotlin
hosts and native views passed. Predictive Back failed at the same
Rust assertion as the stock package. The command exited 1. Eight
other ignored tests require installing and driving Android APKs.

A separate run of the stock Rust package with the same build flags
and package configuration as the adapter matched all 190 test names
and outcomes, including the 12 ignored cases. The alternate tab build
matched all 13, including its one ignored case. The ordinary root
check runs the 47-case lead reference selection and each group's own
captures before recording the joined replacement suite.

## Moving retained membership into K

The original adapters made a BTreeSet from live and changed IDs and
a second set from the returned live bits. A missed Rust insertion
could corrupt the next frame even when every EXVD byte compared
equal on this frame. The main cost was also paid before the K call.
The new [ordered set](EXPORTS.md) gives K both operations. Registration
and an engine refusal initialize or clear the retained bank through
the same K call. Bank size may grow, but previous contents remain
intact until the next publication. IDs zero and u32::MAX carry their
ordinary meaning.

The index uses the unchanged base permutation sort. K merges the
ordered input with old membership, removes duplicates and returns
both the union and the previous IDs. It then uses a named operation
to interpret the live bit and commits the ordered selection in a
second pass. An invalid order, mismatched lengths or a short bank
leaves the previous header and payload unchanged. Space is one word
plus capacity for retained keys, one word per candidate in the
permutation, and at most one word per candidate plus twice the
old count in the merge draft. This can temporarily exceed the cost
of a tree when most input keys repeat.

Only the reference capture uses a BTreeSet for these three tails.
The media adapter forwards IDs from the scene and looks up the
typed values requested by K. The scene object itself is borrowed
from its own crate. The video and vector writers and readers own
their tables, sorting, traversal, refusal and publication in K.
The href path in transforms.rs still crosses the engine boundary.

The first short-loan tests tried a zero-length FixedArray (LSR0102),
a mutable tail (LSR0105) and an Arena of u32 (LSR0107). Explicit
empty slice descriptors in Wasm and native empty slices exercise
this edge without changing the boundary. Initial mutation results
led to a nine-key binary search, duplicate and descending first
pair cases, and a one-word empty bank. A missing publish call
removed the expected EXVD retirement in the original video test.

The separate shared run matched one million native transitions
including 25,322 refused short publications, 7,875 resets and 13
growths. The seven K tests passed on three arms and on Wasm.
The harness had 203 approved and 82 residual sites per target.
The sweep rejected 137 of 145 body edits and all 53 ABI edits.
The [eight equivalent edits](shared/mutation-survivors.tsv)
affect the valid input domain only through an alternative midpoint,
tie order, an overwritten initializer or a redundant comparison.
The remaining edits relax preconditions outside that domain.
The media check passed 61 capture and 61 adapter tests, 386 fixed
vectors, 15 three-arm tests, 12 bypasses and 14 directed edits.
The shared storage change preserves the four million media comparisons.

### Combined verification after node membership

The combined run passed all 14 groups. Each joined target had
3,574 sites approved and 2,724 residual. All 178 hostless cases
passed with 12 ignored, plus 12 passed and one ignored under
the alternate tab policy. The 15 lead and navigation bypasses
and 193 group bypasses failed their paired Rust tests. The
group totals were 156 three-arm tests, 6,881 vectors replayed
through wasm32, 32 million primary native comparisons and 224
directed changes. The unchanged mechanical reports account
for 2,022 refused edits out of 2,053. The shared harness adds
seven tests, one million comparisons and 190 of 198 rejected edits.
Two of the ten source files in the membership inventory moved to
complete, video.rs with 165 lines and vectors.rs with 308.
They remain at rung 2. Totals across the 74 paths are eight
complete, six replayed, 42 partial and 18 untouched.

## Session frame storage on compiler update 6

The retained delta_buf now consists of a raw loan and an
[AhFrameStore](EXPORTS.md#frame-bytes) header. The first adapter
substitution missed the tier2 writer because the pattern excluded
digits. The installer checks that all nine delegated writers receive
an independent section. Those temporary buffers introduce an extra
allocation and copy for nonempty tails. Direct wire writers borrow
the exact range reserved by K and report how many bytes they filled.
Flight reads only the length returned by K. The scene and change
caches still keep delta.rs partial. No row gained a rung.

The isolated adapter passed 52 tests with one ignored and refused
all 24 bypasses. Five new bypasses cover reset, reservation, direct
completion, section copy and readback. The storage harness passed
five tests in all three modes and on wasm32. Lean approved 110 of
120 sites on each target. One million native transitions agreed
with Rust including 76,619 excessive completions, 59,154 cancelled
writes, 52,772 duplicate reservation attempts and seven growths.
Of 157 edits, 154 were rejected. Changing the growth comparison on
equality assigns the same value. Two weakened private preconditions
have no effect after their callers reject headers under three words.

### Joined verification for frame

The full check passed all 14 groups. All standalone groups ran afresh.
Native and wasm32 each approved 3,598 of 6,332 sites with 2,734 residual.
The joined Rust adapter passed 178 with 12 ignored. The alternate tab
suite passed 12 with 1 ignored. The lead refused 15 bypasses and the
groups refused 198. The groups covered 156 three-arm tests, 6,881 wasm32
vectors, 32,000,000 primary native comparisons and 224 directed edits.
Their archives contain 2,022 refusals in 2,053 trials. Shared stores and
callbacks added 12 three-arm and wasm32 tests, 2,000,000 comparisons
and 344 refusals in 355 trials.
No additional file changed status or rung.

## Session diagnostics on compiler update 6

The model and location crates own the verdict and reason labels.
The release joins the unchanged model tag constant, the location
literal allocator and the reason function using a common indentation
style. The first direct join failed on mixed indentation. All
vendored files remain byte identical to the provider sources.
The K sum selects the appropriate prefix, validates the provider
code and computes the required capacity before the first write.
The caller lends only the existing URL scheme description. The
full URL never enters this writer.

The first window adapter build had E0599 at window.rs:941 because
the extra fixture calls clear. The corrected adapter clears by
publishing an empty engine message. It passed 92 tests with two
ignored. The deadline adapter passed 76 with one ignored. Each
rejected a missing write and a missing view in an original test.
The seven shared tests passed three-arm parity and wasm32. The
two builds each had 86 approved and 40 residual sites. A million
native comparisons used the variant names at the Rust pin across
all 79 source and code combinations. There were 74,872 short loans.
The final sweep rejected 125 of 133 faults. The eight equivalent
edits concern a checked tag, an overwritten initializer, spare
provider storage and unused fields during readback. The deadline,
window and flight rows still require independent state or engine work.

The optional incremental command writes successful standalone
group runs under the scratch target. A key covers the reference
tree, compiler and host, common oracle, pinned snapshots, group
files, joined standalone source and imported modules, vendored
inputs and the shared adapter code in use. The combined evidence
identifies every group with its input digest and a reuse flag.
An invalid digest or an absent record reruns the group. The
default command and audit mode always run every group. A local
check computed matching digests twice for each of the 13 groups,
changed an imported frame function and observed a different key,
and confirmed that corrupted results were rejected.

### Diagnostic integration across the compiler rollout

All 14 groups passed the combined check with the shared message
writer. Every group ran afresh. The joined adapter passed 178
tests with 12 ignored and the alternate tab suite passed 12 with
one ignored. The writer passed seven tests on all three arms
and wasm32, one million native comparisons and 125 of 133 edits.
No additional path changed status or rung.

The run began on compiler 335a4d45 and the machine switched to
3214567e before it finished. The process retained the original
environment. This establishes integration across the rollout
but cannot supply a consistent pin for Lean totals. The mixed
receipts were excluded from the published evidence. A new
combined run with the next store includes the writer again
and recomputes all groups under the new pin.

## Ordered gesture style cache on compiler update 6

The gesture cache uses a shared directory of increasing node IDs
and cumulative value ends. The payload bank packs each style as
the mask followed by six unchanged f32 bit patterns. A binary
lower bound determines the row or insertion point. K moves the
suffix in the appropriate direction before committing the new
end positions. Lookup is logarithmic. A change in length can
move the entire remaining bank. No row lookup retains a pointer
across a mutation. The smoke fixture removes one gesture, checks
the untouched bit patterns of a second and clears the whole cache.

A first attempt used a division in a cross-file precondition
and a checked directory access in a local contract. They produced
LSR0203 and LSR0107. The public precondition now requires a
count word and the body checks pair capacity. Names for both
the header and returned range must be imported. The second sweep
caught 288 of 299 faults. The eleven equivalent edits are listed
with the other shared reviews. The initial Rust adapter passed
45 tests with one ignored and rejected all three cache bypasses.
One million native edits matched a BTreeMap, including 99,557
successful deletions, 9,906 resets, 109 growth requests and 61,401
writes of present empty values. The host still lends gesture
payloads and the motion engine. No new complete row is claimed.

The joined build first reported LSR0102 when the row module
shared a filename with the delta encoder. The published module
uses rows_store.lsrk. The fresh sweep on both renamed inputs
confirmed the same 288 refusals and eleven equivalent changes.

### Joined verification for rows

The incremental check passed all 14 groups. All standalone groups ran afresh.
Native and wasm32 each approved 3,666 of 6,517 sites with 2,851 residual.
The joined Rust adapter passed 178 with 12 ignored. The alternate tab
suite passed 12 with 1 ignored. The lead refused 15 bypasses and the
groups refused 205. The groups covered 156 three-arm tests, 6,881 wasm32
vectors, 32,000,000 primary native comparisons and 224 directed edits.
Their archives contain 2,022 refusals in 2,053 trials. Shared stores and
callbacks added 25 three-arm and wasm32 tests, 4,000,000 comparisons
and 757 refusals in 787 trials.
No additional file changed status or rung.

## Dialog presentation on compiler update 6

The existing K operations assemble open, close and reconcile drafts.
The private Rust Vec of pairs is gone. A K stack keeps presentation
order, checks duplicate node IDs in the surviving prefix and chooses
the retired suffix sent to the engine. A duplicate scan can take
quadratic time in the stack depth. The borrowed view ends after
the last complete pair. The session still owns other dialog fields.

The initial membership tests did not distinguish a wrong one-based
position from a hit. Position and empty-bank tests on the final
harness rejected all 82 seeded edits. Three tests passed in all
three K execution modes and wasm32. Both targets had 59 approved
sites and seven residual. The native comparison passed a million
drafts including 84,334 duplicates, 689,824 accepted retirements
and five growths. The isolated adapter passed 51 tests with one
ignored. It rejected both new early returns. The dialogs row remains
partial while invoker transitions and the prior tail remain in Rust.

### Session access to the dialog stack

The isolated dialog suite passed, but the joined session loan failed to
compile with E0624 at lib.rs:879. It needs the length of the live stack.
Open::len now has crate visibility and still derives its answer from
ah_modal_view. The storage and mutation methods remain private.

## Group handoff and independent adoption trials

The lead kept dialogs and opened every other group for staffing at
9980dd6e74. The earlier prototypes for the following interfaces used
private copies of the group adapters in scratch. Their test counts,
mutation observations and implementation notes describe those trials.
Only the shared files, tests and integration instructions are published
here for those groups. Each group owns the changes in its directory.
A published interface does not change a consumer's coverage or prove
that its release already uses the interface. SEAMS.tsv distinguishes
publication from adoption. The combined check runs shared tests even
when a consumer has yet to select the interface in its join list.

## Isolated trial for accent — Two directions of the accent index

An ancestor traversal supplies an ordered list. Previous and
current subscribers must agree with the forward map at each
publication. The reverse bank sorts unique ancestor and text ID
pairs. The forward row preserves repeats and order. The single
operation reserves both directions before changing either. It
can overestimate capacity for duplicate and replaced edges.
Erasure leaves capacity available to the next operation.

The initial join hit the rows module naming conflict. Builds
then failed with E0599 and E0624 because a stock test borrows
a Vec from the map. A test-only conversion now lends the exact
range returned by K. Production readers borrow the K row itself.
The corrected adapter passed 66 tests and refused every selected
bypass. The existing colour comparison still differs from
platform math in 81,866 of a million samples with a maximum of
three ULP. This comparison is separate from index equality.

Eight shared tests passed three-arm and wasm32 execution. One
million transitions agreed with the two reference collections,
including 8,907 resets, 104,390 removals, 73 growth requests and
627,915 replacements. The first sweeps exposed missing edge and
capacity assertions. After adding them, 266 of 276 edits were
refused. The other ten have individual equivalence arguments.
Scene traversal and invalidation sources remain outside this
index. Consumers must adopt both directions together.

## Isolated trial for handle — Session handle admission

The JNI installer checks the shape of the pinned guards and
passes the original operands as unsigned bits. A stored tag
selects a named admission operation. The host still converts
a permitted address into the session reference and performs
the requested Java or engine operation. The extra fixture boots
a session and exercises sequence lookup and acknowledgement.
The isolated adapter passed 56 tests with three ignored,
including refusal of both the general and flight bypasses.

Three shared tests passed with all three execution modes and
on wasm32. A million comparisons included 624,629 admissions,
58,663 missing handles and 312,424 admitted high-bit handles. The
sweep refused 72 of 74 changes. Two precondition relaxations
are unreachable after the public tag check.

## Isolated trial for paragraph — Paragraph callback and reentry

The measurement trait still lives at the engine boundary. The
cache owner now receives a K operation and status. K handles
the decision to invoke the callback or publish a measurement.
The cache borrow ends before the callback and the insertion
request uses the current byte end when the callback returns.
The isolated text adapter passed 51 tests and refused all five
new bypasses. One million text arithmetic checks matched libm.

Three shared tests passed three-arm and wasm32 execution. A
million native requests produced 332,937 hits and 667,063 misses,
including 133,661 stale response probes and 146,832 failures.
The first sweep exposed missing preservation checks. Explicit
checks of every header word across nested callbacks and a short
continuation loan raised refusals from 127 to 136 of 142 edits.
The six remaining changes all relax preconditions checked by
callers. The non-inline feature and provider setup remain open.

## Isolated trial for names — Test ID snapshots

A scan builds a fresh name bank before swapping it into the
session. Names use two location words and raw UTF-8 bytes.
Overwriting an ID changes its location without reclaiming
superseded bytes until the next scan. This matches the last
value selected by the original HashMap. The adapter passed 52
tests with one ignored and rejected the reset, insertion and
lookup bypasses. The fixtures include original plant life HUD
coverage. The first mechanical run exposed unchecked short
directories and boundary cases for the capacity calculation.
The shared suite now exercises those directly, including a
missing second word and the maximum valid 32-bit offset.

Five shared tests passed three-arm and wasm32 execution. A
million comparisons included 704,146 replacements, 7,875 resets,
42 growth requests and 125,019 empty names. The release rejects
an unused import of the test planner with LSR0202, so the test
harness adds it when composing cases.
The final sweep refused 164 of 172 edits. Eight remaining
changes concern preconditions, a redundant range check, unused
pending status and the post-reservation error branches.

## Isolated trial for faces — Face publication

The first tier 2 adapter run reported an unexpected success in
bypass_ah_face_reset.log. A derived default had initialized the
cursor in Rust and the incremental fixture never invalidated a
session. The constructor now calls the same K reset as flight.
The original fixture rejects all three injected omissions. The
corrected text adapter passed 51 tests. One million arithmetic
samples also agreed with the pinned text math implementation.

The two shared tests run on all three arms and wasm32. A million
native transitions included 9,986 resets, 49,896 full requests,
22,184 failed writes and 245,719 duplicate starts. The sweep
rejected 63 of 64 faults. Relaxing a private contract makes no
difference because all three callers check two header words.
The shaper, engine registration and VM environment remain outside
the cursor. The 380-line tier2_text.rs remains partial.

## Isolated trial for flags — Native view paths

The adapter previously made a BTreeSet of every candidate node
and rebuilt retained membership and flags in Rust. K now sorts
and merges the event IDs, checks candidate ordering and publishes
membership and path flags in independent stores. The host still
lends scene data, including the result of parent, authored and
cover-root queries. Only tests convert a returned mark into an
indexed pair of booleans. The conformance fixture uses the same
inferred directory type on the stock and replacement paths.

The isolated adapter passed 55 tests with two ignored and
refused 13 bypasses, six for storage operations. Three shared
tests passed three-arm and wasm32 execution. One million native
replacements agreed with the reference map, including 46,633
short directories or data banks, 3,779,412 retired keys and
113,107 empty snapshots. The single-word header test exposed
four previously undetected faults. The final sweep refused
104 of 113 edits. The remaining cases concern already checked
bounds and overwritten temporary fields.

## Isolated trial for tail — Retained dialog projection

The cached dialog payload already used the encoded representation.
Its length and storage decisions now belong to a second independent
AhFrameStore. The two adapters share the same backing loan code.
Retaining an emitted projection adds a copy of the encoded bytes.
The original dialog and delta adapters passed 51 and 52 tests
respectively, with one ignored in each. Four omitted buffer calls
were refused by the dialog checks. No K source changed in this
adoption, so no additional mechanical sweep was needed.

## Isolated trial for quiet — Retained scroll endpoints

The previous quiet interval is the two original f32 bit patterns.
The lookup compares words, so changing the sign of zero or the
payload of a NaN is a change. The conformance fixture checks
these values against the original map operation. The isolated
adapter passed 53 tests with one ignored and refused a skipped
update. Three shared tests cover a single count word, initial
growth, malformed directories and comparison of variable-width
values. A million native operations agreed with a BTreeMap,
including 214,296 identical writes, 73 growths and 143,430 empty
values.
After checking the minimum valid header and an incomplete pair
at the ABI boundary, the sweep rejected all 52 edits.

## Isolated trial for roots — Reading order

The session now holds a single row containing the root sequence.
The already published K comparison and lookup supply the view
consumed by the delta tree traversal. The first release build
failed with LSR0202 because a name allocation test helper was
imported by the production module. That import now belongs only
to the shared test harness. The corrected delta adapter passed
53 tests with one ignored and refused the missing root lookup.
No additional K source changed in this adoption.

## Isolated trial for children — Sent child lists

The child sequence adapter passes a borrowed slice to K without
cloning each vector. The conformance fixture compares empty,
missing, repeated and maximum keys and removes a row with an
empty value. The adapter passed 54 tests with one ignored.
Omitting the erasure failed the added case. This adoption changes
the host projection and reuses the previous K sweep.

## Isolated trial for generation — Sent generations

The map of last sent node generations now uses a separate row
directory. Its fixture covers zero and maximum generation,
replacement, retirement and invalidation. The isolated adapter
passed 55 tests with one ignored. A zero count and a skipped
reset each failed the fixture. K sources are unchanged.

## Isolated trial for visits — Popped visit snapshot

The flight state machine requests the engine's ordered visit
snapshot. The K store copies opaque u64 values in that order.
A fixture compares duplicate IDs, zero, all ones and the high
bit before and after a shorter replacement and a clear. The
adapter passed 59 tests with two ignored. Omitting either
publication or readback failed the fixture.

Two shared tests ran on all three arms and wasm32. A million
native comparisons included three growths, 52,319 clears and
522,814 invalid offsets. The sweep rejected 37 of 38 changes.
Replacing an empty list through the general path has the same
effect as constructing a fresh header.

## Isolated trial for loans — JNI transfer order

A mock VM records length, exception probes, region copies,
byte acquisition and abort release, object publication and
reference deletion. The same fixture runs against the original
unsafe entry points and the replacement. It injects an exception
on UTF-16 and word region reads, array allocation failure,
element creation failure and a failed element write. The
original capture passed 58 with three ignored. It retained every
old vector and added A, B and two exact int-array diagnostics.
The adapter passed 57 with three ignored and rejected 32 bypasses,
17 for the new transfer operations.

The test file initially used the reserved name fail as a loop
variable. After renaming it, three-arm and wasm32 execution passed.
A million native transfer comparisons included 114,464 missing
references, 163,215 explicit refusals, 118,363 failures and
718,422 successful or empty results. The first mechanical run
exposed missing negative-length and final cleanup checks. The
new cases check an oversized expected length and the terminal
state after an exception while publishing an array element.
The resulting sweep refused 364 of 368 edits. The four weaker
preconditions are unreachable through the checked entry points.

## Isolated trial for pending — Pending local calls

The original K writer already stored each frame and its offsets.
The remaining Rust sizing decisions moved to a reservation and
a read-only exact drain size calculation. The latter counts
cancellations and omits already delivered byte ranges. The
adapter passed 76 tests with one ignored. Skipping either new
operation was refused by the existing local stream fixture.

Four shared tests passed three-arm and wasm32 execution.
One million native comparisons covered 1,005,066 cancellations,
2,764,872 nonempty frames and 230,218 already delivered entries.
The engine capability and script loans remain separate work.
The first sweep exposed missing output lengths at the u32
ceiling and a short descriptor check. The new cases raised
the refusal count from 98 to 112 of 117. Three edits fall
between representable table sizes. Two postpone a byte-count
refusal until the final check, with no side effects.
The added sizes passed all three arms and wasm32. The native
comparison count remains one million.

## Isolated trial for arm — Retained engine arm

The engine API owns ArmedDeadline and Construction. Its private
EaDeadline declaration is taken verbatim from the vendored
types file during composition. K retains the owner and time
words. Rust keeps the sealed engine construction as an opaque
loan and reconstructs the provider type only for a post.

In the first test run only one of two cases passed. Converting
the tolerance through a floating-point temporary canonicalized
a NaN. The numeric schedule can use the provider record, but
posting must send the original words. The corrected test keeps
the noncanonical payload. Both cases passed on all three arms
and wasm32. A million comparisons included 77,015 absent arms,
307,453 stale tokens, 132,305 releases and 961 numeric NaN
samples. The original effect adapter passed 76 tests with one
ignored. It rejected skipped stage, read and post requests.
A third case checks the record after consumption even when
the saved ABI bank independently clears its presence flag.
Another fixture overwrites a previously occupied slot with
an empty one, without an intervening release.
The new sweep rejected 112 of 114 edits. The two remaining
changes weaken a precondition already checked by the caller
or alter an unused tolerance in the numeric view.

## Isolated trial for clock — Pauseable clock and verdict continuation

The host samples one raw duration relative to its Instant.
K converts milliseconds, computes the low 64 bits of elapsed
nanoseconds and applies the pause, resume and manual clock policy.
K also classifies original engine verdicts. The clock callback
keeps its storage alive through a reference counted loan.
The stale-token fixture verifies that the opaque construction
is still live after a stale wake and released at pause.

The stock capture passed 85 with one ignored and retained
all 385 previous vectors. It added two new deadline events.
The replacement passed 77 with one ignored. Skipping release,
the duration conversion or verdict classification was refused.
Two shared tests passed three-arm and wasm32 execution. One
million native samples matched Duration for both representations,
including 166,682 durations with the high seconds bit set and
333,334 durations below a day. The verdict checks included
681,980 replies in the catch-all refusal class.
The sweep rejected 75 of 78 edits. Two weakened preconditions
are guarded at entry. The remaining change sends one more
integer to the high-bit conversion with identical rounding.

## Isolated trial for packets — Pending HTTP payloads

K stores method, URL, header and body lengths in a descriptor
bank. It validates their sum and commits the descriptor and byte
prefixes together. Removal compacts both banks. Rust projects a
borrowed loader request at start and materializes PendingHttp on
dispatch. The transport still holds opaque Exchange loans.

The effects adapter passed 77 tests with one ignored. Skipping
initialization, storage, readback or retirement failed the check.
Five tests passed on all three arms and wasm32. A million
native comparisons included 75,925 missing lookups, 462,029
retirements and 44 requests for larger banks.
The wasm32 mutation sweep refused 211 of 214 edits.
The joined preview rejected an initial name collision with the
frozen AhPendingHttp record in types.lsrk. The unpublished bank
now uses AhPacketBank. The original declaration is unchanged.

## Isolated trial for aborted — HTTP cancellation order

The transport passes the publication bit returned by the K
exchange ledger to the K abort queue. Only a previously
dispatched request reaches the Android notification list.
A short output preserves all queued IDs for retry.

The effects adapter passed 77 tests with one ignored. It
refused skipped initialization, enqueue and drain. Four tests
passed on all three arms and wasm32. A million comparisons
with a Vec included 76,816 drains, 184,304 suppressed events
and 126 requests for more space.
The wasm32 mutation sweep refused 64 of 65 edits.

## Isolated trial for invokers — Deferred invoker order

The dialog owner now lends a flat pair bank to K for deferred
commands. K decides how many words to reserve and when to
detach them. The flush owns its old prefix while the state
can already accept fresh presses. The original boundary test
still uses the Vec on the capture path.

The release build rejected an unused test import, LSR0202.
Importing the rank helper in the harness fixed this. Three tests
passed on all three arms and wasm32. A million comparisons
against a Vec included 111,729 detachments, 197,436 repeated
targets and 91 growth requests. The dialog adapter passed 51
tests with one ignored and rejected skipping each of the
three queue operations. Scene and engine actions remain loans.
The wasm32 mutation sweep refused 86 of 87 edits.

## Isolated trial for measurer — JNI measurer lifetime

The bridge now asks K for both setup and cleanup, including failed
method lookup and inline transfer. The host still passes actual VM
objects. The fixture initially returned the integer from event(900)
where Rust expected unit (E0308). Discarding that result fixed the
fixture. The original host passed 59 tests with three ignored. Its 87
vectors include one new UTF conversion.

The jni adapter passed 58 tests with 3 ignored. It rejected bypasses of
`ah_jm_admit`, `ah_jm_begin`, `ah_jm_complete`. All 3 K tests passed on
three arms and wasm32. A million native comparisons covered 24,913
successful creations, 25,179 failures and 200,600 cleanup actions.

## Isolated trial for envguard — VM attachment lifetime

K matches the stored attachment tag and passes a named release predicate
to the drop function. The original bridge passed 60 tests with three
ignored and produced the same 87 vectors. The VM owns the raw
references.

The jni adapter passed 59 tests with 3 ignored. It rejected bypasses of
`ah_vm_query`, `ah_vm_complete`, `ah_vm_release`. All 2 K tests passed
on three arms and wasm32. A million native comparisons covered 242,228
borrowed, 181,097 newly attached and 576,675 failed acquisitions.

## Isolated trial for traversal — Material invalidation traversal

The original Vec stacks and output lists now use the same K
store. Root-set membership covers direct and nested encounters
with a root. The existing K scope visit selects whether a live
item should be published and whether its children should be
visited. Rust returns the scene rows and executes the requests.

Two tests passed three-arm and wasm32 execution. A million
native comparisons with a Vec included 429,219 pops, 285,207
filtered batches and 60 growth requests. The colours adapter
passed 66 tests and rejected three new bypasses for append,
pop and view. The independent dynamic colour math comparison
still recorded 81,866 libm differences in a million cases,
at most three ULP. The traversal manipulates integer IDs only.
The wasm32 mutation sweep refused 60 of 60 edits.

## Isolated trial for drive — Gesture frame callbacks

K dispatches on the saved operation and supplies the mode predicate that
decides whether an advance failure terminates the call. The actual
engine and its presentation data stay with the motion provider.

The motion adapter passed 45 tests with one ignored. It rejected
bypasses of `ah_motion_begin`, `ah_motion_complete`. All 2 K tests
passed on three arms and wasm32. A million native comparisons covered
666,837 advances, 290,820 observations, 395,483 completed frames and
604,517 refusals.

## Isolated trial for binding — Gesture registration

The original swipe test passed when the default value was replaced by
seven. A focused test now asserts each seed and preservation of
preexisting values, and rejects that replacement. The original motion
suite passed 48 tests with one ignored and reproduced 125 vectors.

The motion adapter passed 46 tests with one ignored. It rejected
bypasses of `ah_registration_start`, `ah_registration_reply`,
`ah_registration_value`. All 2 K tests passed on three arms and wasm32.
A million native comparisons covered 187,632 registrations, 1,499,796
property seeds and 62,457 named registrations.

## Isolated trial for commits — Gesture commit payloads

K keeps all nine variants, raw float bits and reorder strings. The
adapter converts provider values and retains no map of payloads. The
original motion tests passed 49 with one ignored and reproduced 125
vectors. The first sweep exposed missing assertions for malformed
headers, truncated banks and counter limits. Added tests also exercise
empty wasm32 loans.

The motion adapter passed 47 tests with one ignored. It rejected
bypasses of `ah_commit_keep`, `ah_commit_view`, `ah_commit_retire`. All
5 K tests passed on three arms and wasm32. A million native comparisons
covered 500,009 starts, 499,991 retirements, 55,334 reorders and 416
growth requests.

## Isolated trial for haptics — Gesture haptic cues

The mixed K queue now owns haptic code selection, insertion and drain. A
focused test interleaves a cue and a commit and checks both drains. The
capture passed 50 with one ignored and preserved all 125 vectors.

The motion adapter passed 48 tests with one ignored. It rejected
bypasses of `ah_event_space`, `ah_cue_post`, `ah_cue_take`. All 2 K
tests passed on three arms and wasm32. A million native comparisons
covered 737,774 posted cues, 77,221 drains and 96,671 removals.

## Isolated trial for appslot — Android app registration

The exact-core-engine owner supplies the unchanged registry and route
code. The adapter installs its overlay in the disposable Cargo tree. The
first run failed to parse the CheckIr output. The next reported E0382
for moving measure and wake inside a loop. A one-use option for each
resource fixed it. Native and wasm32 each approved 355 of 708 registry
sites and 1,695 of 1,971 route sites. The plan codec and engine
bootstrap still run through provider loans.

The window adapter passed 92 tests with 2 ignored. It rejected bypasses
of `ah_app_begin`, `ah_app_reply`, `ah_app_register`. All 2 K tests
passed on three arms and wasm32. A million native comparisons covered
249,987 ready apps, 937,709 failed operations and 62,291 opened windows.

## Isolated trial for wakebox — JNI wake callbacks

Registration cleanup now follows the returned lookup stage. Invocation
and release use a named predicate and a stored action. Fake VM tests
exercise failing lookups and reference cleanup. The capture passed 61
with three ignored and matched all 87 vectors.

The jni adapter passed 60 tests with 3 ignored. It rejected bypasses of
`ah_waker_begin`, `ah_waker_next`, `ah_waker_use`. All 2 K tests passed
on three arms and wasm32. A million native comparisons covered 13,866
successful creations, 438,797 exception clears and 222,325 method
lookups.

## Isolated trial for hook — Pre-open hook

K matches the stored constructor choice and decides which successful
openings may keep answers. The adapter lends the actual engine and
consumes the installation closure once. The measurement and wake
closures share the corrected one-use boot transport.

The window adapter passed 92 tests with 2 ignored. It rejected bypasses
of `ah_window_hook_begin`, `ah_window_hook_complete`. All 2 K tests
passed on three arms and wasm32. A million native comparisons covered
667,907 bridge calls, 125,019 kept answers and 333,646 refusals.

## Isolated trial for active — Active capability slots

K owns insertion, lookup, replacement and deletion order. The host
vector holds opaque values in directory order. A maximum-ID lookup on a
full bank distinguishes a wrong midpoint from an equivalent pivot
choice.

The effects adapter passed 77 tests with one ignored. It rejected
bypasses of `ah_slot_change`, `ah_slot_find`. All 2 K tests passed on
three arms and wasm32. A million native comparisons covered 250,222
insertions, 249,784 replacements and 250,162 removals.

## Isolated trial for continuations — Local continuations

The ticket table retains the two continuation fields through release. K
classifies direct and script replies and consumes a pending record. The
test originally used the reserved name out. Renaming that local to
answer restored compilation.

The effects adapter passed 77 tests with one ignored. It rejected
bypasses of `ah_local_resume`. The K test passed on three arms and
wasm32. A million native comparisons covered 665,850 resumed and 334,150
direct replies plus 500,960 checks for an absent continuation.

## Isolated trial for scripts — Script retirement

K computes the stable list of rejected IDs and indexes script loans
through the same directory as active capabilities. Replacing the result
with all ones fails the stream fixture even for empty input. That guard
alone cannot demonstrate ownership of the opaque script body.

The effects adapter passed 77 tests with one ignored. It rejected
bypasses of `ah_script_prune`. The K test passed on three arms and
wasm32. A million native comparisons covered 4,006,903 retained entries,
4,003,331 rejected entries and 58,841 empty batches.

## Isolated trial for sequences — Local sample sequencing

The ticket table supplies the last accepted sequence. K now also decides
whether decoding and engine publication occur. A failed parse or refused
publication leaves the accepted sequence unchanged.

The effects adapter passed 77 tests with one ignored. It rejected
bypasses of `ah_sample_next`. The K test passed on three arms and
wasm32. A million native comparisons covered 500,280 skipped samples,
249,713 decodes and 11,139 accepted publications.

### Provider availability at 57161bf81b

The window registry assembly uses the engine owner's unchanged types,
including CeRoutesVisit and CeRouteFence from this merge. The script
under shared/oracle accepts only a disposable scratch workspace.
The isolated registration trial preceded the addition of those two
unrelated records. The plan owner now has table loans, but boot still
requires a live decoded Plan with product links and resolved launches.
The scene port has no FieldHints catalogue in this merge.

## Isolated trial for exchanges — HTTP exchange slots

Sizing a dispatch from the number of live loans lost space when
completion preceded the first dispatch. The K walk counts both queued
states and rejects unknown statuses. The loader owns each actual
Exchange. A balanced batch of statuses zero, one and two initially let
an incorrect queue predicate survive. The new single-status observations
separate the two outcomes and exercise the last permitted word count.

The effects adapter passed 77 tests with one ignored. It rejected
bypasses of `ah_exchange_size`, `ah_exchange_pending`. All 2 K tests
passed on three arms and wasm32. A million native comparisons covered
2,848,599 queued, 1,448,083 released and 46,971 refused cases.

## Isolated trial for shaper — Tier 2 shaper callbacks

K uses a tagged action and a named predicate to select reset and
revision publication or enumeration and count. The bridge retains the
platform shaper. The text math comparison separately reported no
mismatches in a million cases. The first implementation duplicated the
terminal tests inside its match. The mutation sweep exposed
indistinguishable paths. The simplified match selects a stored action
and a single predicate now controls follow-up.

The text adapter passed 51 tests with none ignored. It rejected bypasses
of `ah_tier_request`, `ah_tier_reply`. The K test passed on three arms
and wasm32. A million native comparisons covered 166,961 resets, 166,693
face requests and 666,346 absent shapers.

## Dialog control and retained state

The new group path uses the shared node directory for hidden roots and
reading-order membership, zero-payload rows for the per-turn close set,
an ordered pair bank for deferred invokers and a second one for queued
retirements. The EXDG cache uses its own frame store. Engine interaction
now has explicit post, fence, drain, verdict and pump requests. K controls
the pending tail, whether to notify the engine and which answer survives
the loader pump. The adapter supplies the live snapshot and engine calls.

The isolated test originally used an existing capacity test name. The
compiler reported LSR0102. The new name test_ah_dialog_turn_capacity
keeps both cases. The stock capture retained all 338 prior vectors and
added an absent target open and close. The turn sweep refused 101 of
102 changes. The remaining edit only changes which equal timestamp is
returned. The expanded stack sample refused 28 of 28. The unchanged
reader, writer, root and command tests retain their existing archives.

### Retaining every shared test result

The first full standalone run executed all 36 modules, but the JSON
contained 34 module objects. Two later comparison counters shadowed
the results named faces and retained. The runner now stores the result
at build time under its module key and checks every API filename against
the report. It also checks the test counts and comparison count before
writing. The first receipt is excluded from the totals.

### Standalone dialog result on 3214567e49

The original capture passed 53 with one ignored and produced 1,087
observations, including 340 unique vectors. The replacement passed 52
with one ignored. All 42 selected bypasses and 23 directed edits failed
their controls. The 18 three-arm tests and 340 wasm32 vector replays
passed. Each target approved 450 of 1,000 sites. The six archives
contain 243 refusals and three equivalent changes in 246 trials.

A million exact reads accepted 425,090 frames. A million prefix reads
accepted 517,097. A separate million comparison sequences exercised
499,352 refused posts, 250,189 fences and 500,648 loader pumps.
The engine is the authority for the verdict. The independent turn
oracle uses the engine's original enum to construct the expected order.

## Combined results after the dialog handoff

The combined run on compiler `3214567e49` rebuilt all fourteen
groups with zero standalone cache hits. Each independent report
matched the corresponding group receipt. All 31 record imports and
four joined sum cases passed. The joined release passed on native
and wasm32. Lean approvals rose from 3,666 to 3,694 on each, with
2,869 residual checks. The independent dialog approval count rose
to 450. No group lost approvals.

The unmodified Rust adapter suite passed 178 cases with 12 ignored.
The alternate tab suite passed 12 with one ignored. The joined build
now calls the dialog stack count from the session. The table counts
each group's three-arm tests once, including the lead's 15 bypass
checks only once in the last column. A bypass intentionally replaces
one K answer and must fail its Rust control.

| Group | Three-arm tests | Wasm vectors | Native comparisons | Directed refusals | Mechanical refusals | Mechanical trials | Bypass refusals |
|---|---:|---:|---:|---:|---:|---:|---:|
| lead | 9 | 768 | 4,000,000 | 23 | 569 | 577 | 15 |
| effects | 13 | 385 | 4,000,000 | 12 | 158 | 160 | 32 |
| text | 12 | 277 | 2,000,000 | 8 | 126 | 128 | 9 |
| motion | 10 | 125 | 1,000,000 | 12 | 102 | 106 | 14 |
| colours | 16 | 507 | 3,000,000 | 21 | 108 | 110 | 16 |
| media | 15 | 386 | 4,000,000 | 14 | 124 | 128 | 12 |
| views | 9 | 236 | 2,000,000 | 12 | 93 | 96 | 7 |
| navigation | 13 | 586 | 1,000,000 | 14 | 128 | 128 | 0 |
| dialogs | 18 | 340 | 3,000,000 | 23 | 243 | 246 | 42 |
| delta | 16 | 2,579 | 2,000,000 | 20 | 129 | 130 | 24 |
| flight | 7 | 293 | 1,000,000 | 16 | 88 | 88 | 21 |
| session | 7 | 255 | 1,000,000 | 18 | 85 | 86 | 10 |
| window | 8 | 64 | 1,000,000 | 16 | 80 | 82 | 11 |
| jni | 6 | 82 | 4,000,000 | 20 | 90 | 90 | 13 |
| Total | 159 | 6,883 | 33,000,000 | 229 | 2,123 | 2,155 | 226 |

Separate from these totals, the shared run recorded all 36 modules,
including faces and retained. The 117 tests passed on all three arms
and wasm32. Native comparisons totalled 36 million. The 71 shared
files have 4,119 refusals in 4,235 mechanical edits. The survivor
ledgers explain the 116 equivalent shared edits and 32 group edits.
The normal run checks the archives. The changed implementations and
vectors were swept separately.

The dialog source moved from partial to complete at rung 2. Its
932 lines join 473 lines from video and vectors in the earlier
storage work. This change leaves both dialog test files at rung 0.
The APK journey is ignored and the source and build assertions
have no corresponding K operation. The workspace still has no Cargo
dependent for the required downstream test.

## Motion integration after aa4e82d684

The four most depended-on groups each feed two consumers. The
lead claimed motion after fetching the coordinator's history and
checking the directory and group notes. All motion files in the
fetched tree were earlier lead work. The group boundaries and
31 original record layouts stay fixed. Staffing changes alone no
longer invalidate standalone cache keys. Group order, names, paths,
prerequisites and all executable inputs still feed those keys.
The joined build, adapter, lead and shared checks always run.

The first refresh of the motion graph failed at the provider import
`from test_report import complete, TIMEOUT` in oracle/schemas.py
with `ModuleNotFoundError: No module named 'test_report'`. The first
combined run copied its group sources before the correction, so the
same error applies to the isolated group. The refreshed provider now
includes the original helper. In an independent installation the 78
files and 34 declarations built on both targets with 5,789 approvals
and 4,114 residual checks each. The two new modules provide the
owner's timeline and clock rows. No Android declaration changed.

## Combined results with motion

The rerun used compiler `3214567e49` and rebuilt motion, the lead and
the aggregate library. The other twelve groups matched their successful
standalone inputs from the first pass. All 31 sibling records and
four joined sum cases passed. The two targets each approved 3,791
sites with 2,936 checks remaining in the aggregate. Motion approved
379 with 370 remaining. No group lost approvals.

The original capture passed 51 tests with one ignored and retained
all 125 prior observations. Six additional records include empty
and repeated updates. The replacement passed 50 with one ignored
and rejected all 39 bypasses. The virtualized quiet band and gated
canvas checks both ran. The handset journey remains ignored. The
joined Rust suite passed 178 with twelve ignored and the alternate
tab suite passed twelve with one ignored.

A million reorder inputs produced 658,517 accepted frames. A second
million turns compared the original tail writer with K. The harness
checked all bytes, live IDs and cached styles after each turn. The
sequence included 125,454 whole frames, 706,118 nonempty results and
470,784 evictions of the seeded style. The native comparison uses
the original writer even when the adapter is built separately.

In the first membership sweep the style limit could be changed to
the reorder limit. A test now supplies more reorder records than
style candidates. Six projection edits initially survived because
the tests lacked exact and adjacent output lengths. The new tests
cover an idle offset array of length one, a short array of four for
two nodes and a three-word hint. All 140 membership and 91 output
mutations failed on the repeat. Four equivalent changes remain in
the older motion files. The unchanged shared suite passed 117 tests
on the three builds and wasm32 and 36 million native comparisons.
Its archives contain 4,119 refusals and 116 equivalent edits.

| Group | Three-arm tests | Wasm vectors | Native comparisons | Directed refusals | Mechanical refusals | Mechanical trials | Bypass refusals |
|---|---:|---:|---:|---:|---:|---:|---:|
| lead | 9 | 768 | 4,000,000 | 23 | 569 | 577 | 15 |
| effects | 13 | 385 | 4,000,000 | 12 | 158 | 160 | 32 |
| text | 12 | 277 | 2,000,000 | 8 | 126 | 128 | 9 |
| motion | 16 | 131 | 2,000,000 | 22 | 333 | 337 | 39 |
| colours | 16 | 507 | 3,000,000 | 21 | 108 | 110 | 16 |
| media | 15 | 386 | 4,000,000 | 14 | 124 | 128 | 12 |
| views | 9 | 236 | 2,000,000 | 12 | 93 | 96 | 7 |
| navigation | 13 | 586 | 1,000,000 | 14 | 128 | 128 | 0 |
| dialogs | 18 | 340 | 3,000,000 | 23 | 243 | 246 | 42 |
| delta | 16 | 2,579 | 2,000,000 | 20 | 129 | 130 | 24 |
| flight | 7 | 293 | 1,000,000 | 16 | 88 | 88 | 21 |
| session | 7 | 255 | 1,000,000 | 18 | 85 | 86 | 10 |
| window | 8 | 64 | 1,000,000 | 16 | 80 | 82 | 11 |
| jni | 6 | 82 | 4,000,000 | 20 | 90 | 90 | 13 |
| Total | 165 | 6,889 | 34,000,000 | 239 | 2,354 | 2,386 | 251 |

## Installing the Tier-2 text provider

The Android text owner supplies the portable shaper, TaSession and
TaJni. The 22 copied files match the provider at aa4e82d684. Its
programs build separately because the generated session and bridge
bindings carry different owners. The Tier-2 feature check replaces
the provider inside the disposable Cargo workspace. The default
joined feature set does not include that optional dependency.

Three shared modules now have text consumers. A reentrant platform
measurement can publish while the outer call still holds its own
continuation. Equal keys replace a single entry. Distinct keys leave
two entries. The original and replacement both passed those cases.
The face cursor retains its previous value when an output loan fails.
The session asks for reset before publishing a revision, and for
entries before a count.

The first mock-table build failed with E0433 on ptr in the isolated
lookup module. The generator now imports std::ptr in that module.
The next reference run recorded 577 table calls in 28 boots. Ten
succeeded. Eighteen returned the bridge initialization diagnostic.
The provider-backed test compares complete handles, lookup strings,
method IDs, returned values, cleanup order and terminal errors. The
tests run on the host. A device run and the product-specific factory
remain outside that comparison.

The initial replay fixture attempted to edit a read-only prefix and
call an unavailable equality method. Separate 52-byte and 53-byte
output loans and an exact length check with eq_at fixed those errors.
The optimized Rust probe checks both min and max on the four ordered
zero pairs. An arm64 mutation of the maximum at negative zero first
escaped. The new case gives it positive natural width. K tests both
architectures, with the direct Rust comparison on x86-64 only.

An initial boot sweep used a limit above the 40-edit fleet cap and
was stopped. The final two sweeps use 40 edits each, two workers and
a fast Wasm stage before the full replay. Neither timed out. The
two surviving edits return the same value at the affected boundary.
The input digests in text/oracle/sweep.json cover the new sweeps.
The snapshots of the other three implementation files predate this
change and remain separate in the group evidence.

The final standalone check passed 58 capture tests, 55 adapter tests,
14 three-arm tests and 286 Wasm observations. All 277 prior observations
remain in order. The observer checked 32,797 measurement calls. The
generated streams compared one million fixed measurements and one
million paragraph keys. The optimized ceilf comparison against libm
matched one million inputs, with zero platform differences. The check
matched 23 distinct K calls to the bypass list. All 41 bypasses and
20 directed edits were refused. Lean approved 241 sites and retained
214 checks on both targets.

The two new complete source rows cover 626 lines. K controls measurement,
the cache, shaper setup, invalidation and glyph publication. The Rust
boundary still carries engine handles and borrows supplied plan and
scene rows. The core-link hello-plan check only tests compilation and
serialization. The last Tier-2 integration case reads Kotlin and JNI
source. Both integration files therefore stay at rung zero.

## Combined results with Tier-2 text

The combined run at a936f5724a finished with the compiler checksum
unchanged. Text, motion, the parent and all 36 shared modules ran
again. Eleven other group results matched their standalone inputs.
The joined native and Wasm programs each approved 3,828 sites with
2,939 checks retained. No group lost approvals. All 31 record cases
and four sum cases passed. The joined adapter passed 179 tests,
including the new reentry case, with 12 ignored. The alternate tab
suite passed 12 with one ignored. The 14 groups recorded 167 three-arm
tests, 6,898 Wasm vectors, 34 million native cases, 251 rejected
directed changes, 283 rejected bypasses and 2,401 of 2,434 mechanical
edits rejected. The separate shared suite passed 117 tests and
36 million cases. This run preceded the native-view storage change.

## Native view membership and path flags

The replacement now retains the K node set and path directory in
each session. The K union of event, live and remembered keys supplies
the IDs for the scene projection. The original implementation remains
available to the reference harness. The first adapter attempt raised
UnboundLocalError in the Python control generator when a local named
module hid the helper. The renamed loop found 17 K call sites and
all 17 bypass controls were refused.

The native check seeded a million transitions between a real map
snapshot and a copy with its payload retired. It compared revision
relevance, dirty order, EXNV bytes, every live ID and every retained
flag. It covered 62,367 whole frames, 437,809 membership change
signals, 583,073 nonempty writes and 499,316 snapshots of the path
flags. The split and decode streams each compared another million
inputs. The 1,369 captured observations produced the same 236 distinct
vectors. Nine three-arm tests and all Wasm vectors passed. Capture
passed 56 tests and the replacement passed 55, each with two ignored.
All twelve directed faults were refused. No K implementation changed
in this group. Its mechanical evidence remains the original sample.
The reader and writer, shared membership and flag operations approved
304 sites and retained 452 checks per target.

## Combined results with native views

The joined run through bb9f3294c0 passed all fourteen groups and
the compiler checksum matched before and after the run. The native
and Wasm releases approved 3,844 sites and retained 2,947 checks
each. The view group gained 64 approvals and the joined release
gained 16 on each target. None fell. The original host suite passed
47 tests. The joined adapter passed 179 tests with 12 ignored and
the alternate tab suite passed 12 with one ignored.

Eleven standalone results had identical inputs. The parent, text,
native views and all shared modules ran again. The fourteen groups
passed 167 three-arm tests and 6,898 Wasm vectors. Their native runs
compared 35 million cases. They refused 293 bypasses, 251 directed
faults and 2,401 of 2,434 sampled edits. The separate shared suite
passed 117 three-arm and Wasm tests and 36 million comparisons.
The shared probes passed all 31 imported records and four joined sums.

## Colour event replay

The first smoke build reported LSR1003 for writes through ids.
The edit qualifier applied to the first of two parameters. Each
mutable loan now has its own qualifier. In the first sweep of
colours/events.lsrk three of 40 changes survived. Removing the
empty-input return could reset existing scratch or allocate on an
empty update. The new tests check both effects. The repeat refused
38 of 40 changes. At four words the two growth expressions both give
ten. With a shorter scratch header, the store refuses every access
before the first write and the caller requests the same capacity.
The two equivalent edits are listed in colours/mutation-survivors.tsv.
The 74 input hashes in colours/oracle/sweep.json match the actual
sweep directory. The other three colour implementations are unchanged.

The colour fixture gained 352 distinct role and symbol combinations
and 112 overlapping sets of ancestors. The original 507 vectors
remain in their original relative order. No sorting is applied to
direct role updates. Only the Rust HashSet suffix is compared by
membership and count. The new stateful million delivered 1,087,720
notifications on 735,714 revisions, reset 7,805 times and grew
storage 58 times. Checks compare both recipients and the retained
chain against the original Rust state after each revision.

The standalone colour check passed 71 capture tests and 68 adapter
tests. The 1,768 observations yielded 971 distinct vectors. All
19 three-arm tests and all Wasm vectors passed. The native streams
covered four million cases. The controls caught all 30 bypasses
and 32 directed faults. The mechanical samples cover 150 edits
with 146 refusals. Lean approved 521 sites with 309 retained on
each target. The separate million-value luminance check still
matches Rust libm bit for bit. The platform implementation differed
81,866 times by up to three ULP. Both colour source rows now have
K owners. The three test rows still include other build settings,
source assertions and product admission outside this comparison.

## Combined results with colours

The release through 96ee1b4d47 approved 3,913 sites and retained
2,999 checks on both targets. No group lost approvals. The compiler
checksum matched across the run. Twelve unchanged standalone inputs
matched the previous run. The parent, colours and the 36 shared
modules ran again. The host passed 47 tests, and the joined adapter
passed 179 with 12 ignored. The alternate tab suite passed 12 with
one ignored. The 31 record imports and four joined sums passed.

All fourteen groups together passed 170 three-arm tests, 7,362 Wasm
vectors and 36 million native comparisons. The checks refused 307
bypasses, 262 directed changes and 2,439 of 2,474 sampled edits.
The shared modules added 117 three-arm and Wasm tests, 36 million
comparisons and 4,119 of 4,235 edits refused. The two samples track
the remaining edits as equivalents. The next delta check uses this
run as its baseline.

## Delta maps and invalidation

The original encoder produced 35 new observations from generation
checks, root prefix lengths, quiet-band decisions and reparenting.
Another 516 cases exercise the union and symmetric difference of
node IDs from the original walks and all pairs of subsets of four
IDs. The prior 2,579 vectors remain unchanged. The new ownership
applies to retained state and the selection of moved nodes. Scene
projection, the ordered feature callbacks and part of the ephemeral
walk still use the Rust session. The source remains partial.

The first private test used out as a binding and failed with
LSR0002. Renaming the local fixed it. The first adapter compile
reported E0624 because the original inertness test needs crate
visibility on is_empty. The new shim exposes that read through
the shared K count operation. All 37 K calls in the installed
encoder have a matching bypass control. The new set sample rejected
40 of 40 edits. The movement sample rejected 38 of 40 both before
and after extending the vectors for the set operations. There
were no timeouts. The two boundary equivalences are in the group
ledger. The digests of all 71 inputs matched both final sweep
directories.

The standalone delta run passed 54 reference and 55 adapted tests,
with one ignored in each. The 15,105 observations yielded 3,130
distinct vectors. All 19 three-arm tests and the Wasm replay passed.
Three million native updates included 977,345 moved IDs, 724,665
changed retained rows, 102,529 deletions and 1,978 resets. The set
walk checked 25,854,432 IDs in order. All 37 bypasses and 30 directed
changes were refused. There are 207 refusals among the 210 sampled
edits. Lean approved 373 sites with 464 remaining on each target.

A scratch-only probe of every adapter omitted the link to the
reference motion crate and stopped at the motion provider assertion
on the target symlink. A focused probe connected the three affected
adapters for dialogs, views and delta successfully. The root check
builds the normal reference workspace and includes the motion link.

## Combined results with retained delta state

The check at c0bb1888a1 passed all fourteen groups on compiler
3214567e49. The compiler checksum matched before and after the
run. The two targets each approved 3,953 sites and kept 3,045
checks. The delta group gained 120 approvals and the joined release
gained 40 on each target. None fell. The original host suite passed
47 tests. The joined adapter passed 179 with 12 ignored and the
alternate tab run passed 12 with one ignored.

The joined engine, delta and shared modules ran again, with twelve
unchanged standalone results reused. Together the groups passed
173 three-arm tests, 7,913 Wasm vectors and 37 million comparisons.
The controls refused 320 bypasses, 272 directed edits and 2,517
of 2,554 mechanical edits. The shared modules again passed 117
three-arm tests and Wasm cases, 36 million comparisons and 4,119
of 4,235 edits refused. All 31 imported records and four joined
sums passed. This run preceded the additional gesture checks.

## Gesture projection during frame assembly

The delta group now chooses masks for 25 ordered input streams
and plans gesture changes with a stable permutation. Inertness uses
the shared traversal stack. Membership, pending changes, touched
scroll parents and visited IDs use K rows. The new capture observed
17 distinct mask choices and 65 gesture sequences. The 15,905
observations yielded 3,212 vectors, including all 3,130 previous ones.
The native set model checked one million additional streams including
250,067 whole frames, 2,035,534 published rows, 143,896 removals
and 382,543 explicit updates with empty text.

The standalone run passed 54 capture tests and 56 adapted tests
with one ignored in each. All 21 three-arm tests and all Wasm
vectors passed. Both targets approved 393 sites and kept 484
checks. The test identified and refused all 44 bypasses. It refused
39 directed faults and 247 of 250 sampled edits. The expanded
vector set passed all 40 edits of the gesture planner. The repeat
on retained and sets reproduced the same findings. All three
sweep directories match the new 74 input hashes. A separate local
receipt reader initially compared the scratch symlink with its
resolved destination and raised ValueError. Resolving both roots
before checking the digests fixed the local reader.

## Segmented queues for effects

The merged effects release uses ten previously published interfaces
for local-call loans, continuation releases, scripts, sequences,
pending output, started HTTP requests, aborts, exchanges, deadline
slots and clock samples. It also uses the shared diagnostics.
Deadline storage and the capability-door test reached rung 2.
The active adapter still has contiguous queue limits and treats zero
as exhaustion. See [the requested additions](EXPORTS.md#segmented-effects-queues).
They leave the existing fast path intact. The effects lane needs to
connect them before either partial source can be promoted.

The five extensions passed 15 three-arm cases and the same 15 on
Wasm. The first Wasm probe caught a missing test name prefix and
refused to run an empty selection. A subsequent standalone report
used the compiler's single-file CheckIr format. The parser now
handles both single-file and sibling builds. Rust compared a million
generated cases per module. The byte transfer included 744,959 splits
and 583,340 ranges ending above 32 bits. The allocator observed
856,061 inserts, 128,788 replacements and 15,151 checked overflows.
Packet scans removed 885,715 descriptors. Dispatch generated
1,384,614 revocations and 1,258,740 frame spans. Cases use sparse
logical positions and small actual pages. This tests wide arithmetic
without a multi-gigabyte physical allocation.

Short loans, cursor retries and exact capacities exposed additional
mutation survivors in early passes. The final samples refused 193
of 200 changes. The seven [equivalences](shared/mutation-survivors.tsv)
cover equal bounds, a zero-trip copy and two redundant checks.
[Input digests](shared/oracle/wide_stamp.json) cover each modified
file and its tests, runner, compiler pin and imported sources.

## Combined results with effects

All fourteen groups passed on compiler 3214567e49. The compiler
digest matched before and after the run. The two targets each
approved 4,198 sites and retained 3,221 checks. Compared with
0fd251544a the joined release gained 245 approvals, the effects
group gained 366 and delta gained 20 per target. None fell.
Eleven identical standalone inputs reused their recorded results.
The reference passed 47 tests, the joined adapter passed 179 with
12 ignored and the alternate tabs passed 12 with one ignored.
The effects-only run reported 178 upstream passes and five
supplementary tests. Those totals overlap the joined suite.

| Group | Three-arm tests | Wasm vectors | Native comparisons | Directed edits refused | Mechanical edits refused | Mechanical edits tried | Bypasses refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| lead | 9 | 768 | 4,000,000 | 23 | 569 | 577 | 15 |
| effects | 26 | 539 | 5,000,000 | 22 | 253 | 256 | 59 |
| text | 14 | 286 | 2,000,000 | 20 | 173 | 176 | 41 |
| motion | 16 | 131 | 2,000,000 | 22 | 333 | 337 | 39 |
| colours | 19 | 971 | 4,000,000 | 32 | 146 | 150 | 30 |
| media | 15 | 386 | 4,000,000 | 14 | 124 | 128 | 12 |
| views | 9 | 236 | 3,000,000 | 12 | 93 | 96 | 17 |
| navigation | 13 | 586 | 1,000,000 | 14 | 128 | 128 | 0 |
| dialogs | 18 | 340 | 3,000,000 | 23 | 243 | 246 | 42 |
| delta | 21 | 3,212 | 4,000,000 | 39 | 247 | 250 | 44 |
| flight | 7 | 293 | 1,000,000 | 16 | 88 | 88 | 21 |
| session | 7 | 255 | 1,000,000 | 18 | 85 | 86 | 10 |
| window | 8 | 64 | 1,000,000 | 16 | 80 | 82 | 11 |
| jni | 6 | 82 | 4,000,000 | 20 | 90 | 90 | 13 |
| Total | 188 | 8,149 | 39,000,000 | 291 | 2,652 | 2,690 | 354 |

All 31 imported records and four joined sums passed. The 41 shared
modules cover 76 implementation files. They passed 132 three-arm
tests and the same cases on Wasm, plus 41 million native comparisons.
They refused 4,312 of 4,435 sampled edits. The group and shared
numbers are separate because the release imports shared modules.

The follow-up effects compatibility test builds the contiguous
and segmented APIs together. Both targets approved 1,052 of 1,691
sites. With byte pages from 1 to 64 and one to five slots per page,
all 32 admission masks on five calls produced identical bytes. That
is 10,240 batches, with a ticket released after freezing admissions.
Another 64 batches reassembled a binary HTTP body and lengths,
replaced an occupied exchange, retired both matching packets by ID
and drained the other packet. This test now runs in the shared check.

## Paint and feature selection in the delta encoder

The Rust capture of the selected host configuration recorded
17,346 observations and 3,271 unique vectors. The previous 3,212
remain byte for byte. The new vectors cover nineteen paint rows,
36 ink decisions and four section sequences. K now chooses the
background, edge colours, text and image tint, symbol fallback,
hidden entries, guard placement and feature order. It retains
original float words and distinguishes authored transparent black
from absence. All 256 feature masks were exercised in K for each
combination of whole and incremental frames, with and without
entries. The full Rust fixture only exercises its compiled features.

The original delta run passed 54 tests with one ignored and the
adapter passed 56 with one ignored. All 24 three-arm tests and 3,271
Wasm replays passed along with four million native comparisons. Both
targets approved 427 sites and kept 491 checks. The group refused 51
adapter bypasses and 52 directed edits. Its 290 mechanical trials
refused 287 with three documented equivalences. The four refreshed
40-edit samples shared 75 verified inputs. The new projection refused
all 40. Two equivalent retained-directory comparisons were unchanged.

The scene still supplies the live parent and child walks, typed
row loans and invalidation events. The engine enumerates test IDs
and reports quiet bands. Rust invokes each requested feature writer
and still retains host resources between publication and settlement.
The source stays partial pending those providers.

## Combined results with delta projection

The root incremental check passed all 14 groups after 84351d99cd
on compiler 3214567e49. The compiler checksum matched before and
afterward. The joined release and delta gained 34 Lean approvals
per target. The joined totals are 4,232 approved and 3,228 retained.
The reference passed 47, the adapter passed 179 with twelve ignored
and the alternate tabs passed twelve with one ignored. The lead
and delta checks ran from source. Twelve independent receipts had
matching inputs. The following totals include those receipts.

| Group | Three-arm tests | Wasm vectors | Native comparisons | Directed edits refused | Mechanical edits refused | Mechanical edits tried | Bypasses refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| lead | 9 | 768 | 4,000,000 | 23 | 569 | 577 | 15 |
| effects | 26 | 539 | 5,000,000 | 22 | 253 | 256 | 59 |
| text | 14 | 286 | 2,000,000 | 20 | 173 | 176 | 41 |
| motion | 16 | 131 | 2,000,000 | 22 | 333 | 337 | 39 |
| colours | 19 | 971 | 4,000,000 | 32 | 146 | 150 | 30 |
| media | 15 | 386 | 4,000,000 | 14 | 124 | 128 | 12 |
| views | 9 | 236 | 3,000,000 | 12 | 93 | 96 | 17 |
| navigation | 13 | 586 | 1,000,000 | 14 | 128 | 128 | 0 |
| dialogs | 18 | 340 | 3,000,000 | 23 | 243 | 246 | 42 |
| delta | 24 | 3,271 | 4,000,000 | 52 | 287 | 290 | 51 |
| flight | 7 | 293 | 1,000,000 | 16 | 88 | 88 | 21 |
| session | 7 | 255 | 1,000,000 | 18 | 85 | 86 | 10 |
| window | 8 | 64 | 1,000,000 | 16 | 80 | 82 | 11 |
| jni | 6 | 82 | 4,000,000 | 20 | 90 | 90 | 13 |
| Total | 191 | 8,208 | 39,000,000 | 304 | 2,692 | 2,730 | 361 |

The separate declaration probes passed all 31 record cases and
four joined sum cases. The 41 shared modules passed 132 three-arm
tests and 132 Wasm cases, 41 million native comparisons and 4,312
refusals out of 4,435 sampled edits. The compatibility check passed
all 10,240 local-call batches and 64 HTTP batches. The partial
effects claims continue to refer to the adapter actually installed.
No consumer suite was available for rung 3.

All 74 Rust paths retain their original group assignments. Every
coverage row and the waiting line counts in SEAMS.tsv agree with
the pinned sources. The remaining eight published interfaces are
session handle dispatch, popped visits, JNI string and array loans,
the measurement bridge, scoped environment release, Android app
registration, wake dispatch and the window open hook. Their actual
callers still depend on the session, engine, VM and window lifetimes
listed in [NEEDS.md](NEEDS.md).

## Clean joined builds

On 2026-12-16 two clean local clones took the following times for
`./check.sh build`. Timing started after checkout and included both
targets. Each clone used an empty target directory and a separate
empty compiler cache. Both used compiler 3214567e49. The environment
omitted the Rust tree, the Exact3 reference checkout and the lane
root. Both worktrees stayed clean. The only two compiler commands
built the same joined source with release optimization and Lean,
first for the native archive and then for wasm32.

| Revision | Elapsed | Native cache hits | Lean approved per target | Runtime checks per target | Native archive bytes | Wasm bytes |
|---|---:|---:|---:|---:|---:|---:|
| Integration `31a620780c` | 51.03 s | 0 of 12 | 4,024 | 3,097 | 911,072 | 819,048 |
| Lead `8863e06e08` | 54.61 s | 0 of 19 | 4,232 | 3,228 | 944,428 | 837,956 |

Each of the fourteen groups contributed a public Android function
on each branch. The integration checkout had the same hybrid and
base snapshot trees as the coordinator's earlier `9103dc16d5` build.
Its joined root exposed 265 Android functions and sibling modules
added 41. The lead checkout had 317 plus 66. For each checkout the
set of `laser_ah_` symbols from the native archive matched the Wasm
function exports and the generated bindings across all modules.
Counting only the root bindings misses the sibling exports.

To check failure propagation, two additional runs each used a new
scratch target. A directory occupying the archive path caused the
archiver to fail and the command returned 1 before the Wasm build.
A directory occupying the Wasm output path let native finish but
caused the linker to fail. The command again returned 1. These
checks changed no K source, test input or vector.

## Retained Back visits

In the joined adapter at `f21074ce7e`, flight publishes the engine's
ordered list to the existing K visit store. A revision without
entries publishes an empty list. Delta lends the K prefix to the
entry writer when it determines which routes Back would uncover.
The host supplies word capacity and retries a short loan. K copies
the IDs, updates the count and validates each view. The engine
still decides which routes pop. This brings the number of shared
interfaces with an integrated consumer to 34 of 41. No Rust path
moves group or gains a rung.

The navigation manifest now imports the published visit API. Its
standalone release approved 344 of 616 sites on each target.
All 586 recorded answers matched on Wasm and all 13 parity tests
passed. The new fast command for future changes runs the 586
answers before the three-way replay. No K source or stored vector
changed in this integration, so no mechanical sweep ran.

The joined parent suite passed 179 original tests with 12 ignored,
and the alternate tabs passed 12 with one ignored. The supplemental
check pushes a detail route on a guarded home screen. It compares
the incoming visit in the encoded detail frame to the actual visit
in the frame after Back. Both the original and the joined package
passed. An early success without publication and a zero-length view
each yielded an empty list where the revealed visit was `[0]`.
Both failed at the incoming-visit assertion. Together with the
previous fifteen checks the lead rejected 17 adapter bypasses.
The harness restored the original test source and generated
bindings before the alternate tab suite.

A cold checkout with Cargo and rustc disabled on PATH built both
targets with Lean in 64.26 seconds. Both approved 4,238 sites and
retained 3,228 runtime checks. The native archive was 946,782 bytes
and the Wasm module was 838,790 bytes. The sets of 388 Android
exports matched the generated bindings, with 319 in the root and
69 in sibling modules. All fourteen groups contributed.

### Composition check for published operations

A separate scratch clone of `484a5f9a56` added all 41 shared
`*_api.lsrk` files to the end of the delta manifest for one
build. The composer removed duplicates already in the release.
This added thirteen files including the eight pending interfaces
at that revision and five extensions for effects. Both targets
passed in 37.49 seconds total with 4,578 approvals out of 7,916
sites each. Both export sets matched all 445 Android bindings.
This experiment tests coexistence only. It leaves the seven
pending interfaces and the effects migration open.

## Combined results with retained Back visits

The 2026-12-16 run of `./check.sh incremental` on `b34c26f2a4`
finished at 08:14:21 UTC. It ran all 14 groups without reusing any
standalone results. The compiler checksum matched before and after
the run. Relative to the [preceding group table](#combined-results-with-delta-projection)
the two Back controls raised the lead bypass count from 15 to 17
and the combined count from 361 to 363. The groups rejected all
363 bypasses and 304 directed faults. The other group totals were
unchanged at 191 three-way tests, 8,208 Wasm vectors and 39 million
native comparisons. The archived mechanical samples account for
2,692 refusals among 2,730 edits. The survivors have documented
equivalences.

The reference passed 47 tests. The joined suite again passed 179
with 12 ignored and the alternate tabs passed 12 with one ignored.
The additional guarded-home test passed separately on each side.
Both targets approved six more sites in navigation and in the
joined program. The number of runtime checks stayed unchanged.
The [joined evidence](evidence.json) and [navigation evidence](navigation/evidence.json)
give the per-target counts and commands.

The shared checks passed for 31 imported records, four locally
joined sums and 41 modules. They ran 132 cases per target and 41
million native comparisons. The archived samples for the 76 shared
files contain 4,312 refusals and 123 documented equivalences.
The segmented queue checks passed 10,240 local-call batches and
64 HTTP batches. The coverage audit matched all 74 paths, their
39,733 lines and all 41 interface entries. No path changed rung.

## Fixed measurement across joined releases

The cold builds at integration `31a620780c` and lead `84f6eceafe`
both replayed 768 field vectors and 586 navigation vectors through
their joined Wasm modules. Comparing the generated native declarations
by Android symbol and ordered parameter types found all 306 integration
symbols on the lead, plus 82 additions. Of the 306, only
`ah_measure_fixed` changed its parameter types. It gained the target
architecture flag before the output loan in `5872d098cd`. The frozen
`types.lsrk` files were identical.

A separate probe called each clean archive through its own generated
bindings and repeated the same cases against the matching Wasm module.
It checked the three result words and a fourth untouched word. The
cases covered a negative-zero width on “word”, empty text at size −2
with widths 0 and −2, and “abcd” at size 10 with width 11. All four
agreed between integration and the lead's x86 setting on both targets.
The lead's arm64 setting preserved negative zero for the two empty
strings on both targets. This exercised the architecture selector on
the x86 host. It did not run on an arm64 device.

## Joining segmented fields, flight, effects and media

The integration branch at `2eb275736a` delivered all four sets of
changes. Two duplicate field rows and the earlier parent field
adapter retired. The combined check now schedules one independent
joined package and 14 standalone groups. Each group has one ledger.
The assignment check compares the Rust tree, physical line counts
and group paths, and rejects an extra ledger. The rows now cover
45 files and 18,167 lines at rung 2 and 29 files and 21,566 lines
at rung 0. Twelve of the rung 2 source files are partial.

### Clean builds of the merged release

Each clone started with an empty target and compiler cache. Both
Cargo and rustc resolved to a failing command and the Rust tree
was absent from the environment. The two build commands were
the native and Wasm release builds with Lean. The compiler was
`3214567e49`. Elapsed times include both commands together.

| Branch and revision | Time | Lean approved per target | Runtime checks per target | Native archive bytes | Wasm bytes |
|---|---:|---:|---:|---:|---:|
| Integration `2eb275736a` | 38.72 s | 4,440 | 3,288 | 955,516 | 847,262 |
| Lead `c25db1b322` | 76.16 s | 4,440 | 3,288 | 955,516 | 847,262 |

The joined K file, archive, generated hybrid bindings and Wasm
module matched byte for byte between clones. Every group contributed
exports. Native and Wasm exposed the same 405 Android functions,
339 in the root module and 66 in sibling bindings. After each build
I ran 768 field vectors and 586 navigation vectors on its Wasm
module. Both runs passed. The next sync at `6af607bf61` kept the
same hybrid, base and scene byte writer inputs.

### Adapter and provenance checks

The joined package installs the group's segmented field adapter.
Cargo and the adapter both enable checked arithmetic. The flight
writer already publishes and truncates its K visit bank. The parent
connects the reader to delta. Running this adapter against the clean
archive passed 179 tests with 12 ignored and another 12 with one
ignored for the alternate tab selection. The guarded Back probe
passed on stock Rust and the replacement. All 17 bypasses failed
as expected, including both ends of the visit loan.

The flight and effects checks initially rejected parent driver
digests. Flight saw changes to the staffing columns and parent
package test. Effects included the complete shared directory in
its digest before the optional queue extensions landed. The
[standalone replay](oracle/standalone/README.md) keeps the original
scripts and hashes, validates the imported helper definitions and
compares the composed releases byte for byte. Seven groups passed
this preflight. I deliberately changed a common Python helper, a
Rust path assignment and an effects import in separate copies.
The runner rejected all three before invoking a group script.
The parent package and shared suite run on current inputs.

The state header probe and seam check use the fields handoff
experiments from `759d044bb1` and `901ed8d479`. One producer
constructs each record from the unchanged shared sources. A second
module imports the same declarations and reads individual fields.
All 39 records passed native optimized, sanitizer, Pilot and Wasm
execution. Lean approved 172 of 461 sites on each release target.
The 41 rows of SEAMS.tsv matched the provider index and 24 distinct
Rust paths with 12,260 lines. Their waiting counts overlap. There
are 34 adopted interfaces and seven published for future use.
