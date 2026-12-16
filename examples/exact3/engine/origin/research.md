# Origin engine study

## First workload

Measure one-based field numbering on a fixed 1,024-place array, 256
passes, alternating order across eleven pairs. Require equal checksums.
Record elapsed nanoseconds including generated K binding overhead, plus
the live input and scratch sizes. Rust uses the exact const function from
the pinned tree with rustc -O. K uses the release library. Both borrow
4,096 input bytes and have zero per-lookup heap allocations. No inference
about whole-engine performance or parity follows from this microbenchmark.

The exhaustive clock byte comparison checks the three flags independently.
The field domain ends at u32::MAX - 1. K signals overflow with the
otherwise unused field number zero. A Set also marks the high bit of
its request. The debug adapter restores Rust's addition-overflow panic.
The release benchmark compares the wrapped result with optimized Rust.

[Raw samples](oracle/field-baseline.csv) give median 123,166 ns Rust
and 205,125 ns K per 262,144 lookups, with two large K outliers. Each
checksum was 33,779,200. Memory figures above describe payload sizes,
not process RSS. Rust can inline a constant function. The measured
K path crosses an ABI for every place.

The first rustc invocation failed with E0463 when artifact search paths
included only rlibs. Including proc macro directories from Cargo's JSON
fixed the link. Two three-arm test groups cover 294 vectors. Three
deliberate result changes were refused. One residual check guards addition.

## Plan selection, catalog and first integration

The observer rebuilds a disposable copy with read-only taps on the Rust
paths. The taps capture the normalized schema and the Rust descriptor,
selection outcomes, site offsets, turns and next-page checks. Repeated
projections are deduplicated after capture. This compares decisions and
record contents, not complete per-session traces. The first mixed run
passed 177 origin and five development tests. It left the rest of the
session in Rust. Catalog SHA-256 and UTF-8 validation use the unchanged
collection-api lib and digest files. All direct dependency K sources are
snapshotted under vendor from 57ddbe47c, excluding tests, harnesses and
transitive vendor trees. Engine API includes the images and collections
doors. No generated bindings are tracked.

The schema transport is private. The projection lends raw type and element tags to
eo_field_kind, then flattens the accepted field, entity and enum names. K computes the digest parts in order, stable shape id, collection
id, field numbers, optionality, signed keys, projection and source.
Only well-formed admitted plans may use this transport. The adapter still
allocates the Rust descriptor mirror and leaks it for the static return.
Digest code uses private fixed arrays and no heap. Pilot replay includes
the wide 200-field declaration. A Rust compile failure E0463 with a
dependency-only search path was fixed by making the generated binding
rlib visible to the direct caller. The original unsafe-code ban stays.

## Ownership and limits after the dependency refresh

The Plan snapshot was taken from 513a16a27. On aa4e82d684 all 19
vendored base modules match snapshot 007 byte for byte. The main
library links the collection-api lib and digest with the same text
module. The join includes the private digest helpers and EoClocks. No frozen
type was changed. The host lends initialized arrays and owns Rust object
lifetimes. These are the local replacements for behavior that Rust
provided through its containers.

* A first-occurrence table with linear probing replaces the offset tree
  lookup. One code offset produces one read, including a missing read.
  The scratch adapter still allocates a table when there are no sets.
  It copies typed answers into the caller's BTreeMap.
* The paged EoIssued table replaces the issued map. The ledger
  cannot check a Rust ReplyStamp itself. Rust validates the session
  and epoch before K sees a ticket. K rejects mismatched owners,
  operations, reused answers and superseded reads. Refused values stay
  retryable. K maps the u64 session ticket to a 256-slot page and a
  local ordinal. Only that page is lent across the ABI.
* K hashes the complete token and maintains collision chains in EoCursor
  rows. The adapter lends row storage and byte frames for each token. A
  hit requires matching bytes in every frame. This removes the shared
  u32 byte offset and the scan of every earlier token on a miss.
  Position, pending acknowledgement and settlement are separate. A
  later refusal can replace an unaccepted acknowledgement. K owns the
  next-page decision. Rust owns URLs, row values and request payloads.
* The hook batches sites into a single eo_prepare call. K stores nested
  code ranges and collision chains of one-based ordinals. Rust stores the lowered instructions. Snapshot
  overrides still select the first matching slot. Borrowed scopes, marked evaluation, backup
  writes, engine startup, typed plan and value ownership still require
  the Rust dependencies. The publication protocol requests restoration
  inside the core callback, then selects the appropriate log operation.

The initial dependency snapshot lacked the CoreEngine origin policy.
The update 7 snapshot includes ce_new_origin and ce_apply_origin_writes.
The latter orders the transfer but the core still owns the live session.
The evaluator's ce_drive and origin-state's os_capture have separate
representations for a live frame. A Rust closure still hands a reborrowed
Scope to the argument evaluator. The updated Plan dependency contains the collection encoder and reader.
The origin adapter still borrows admitted Rust plan objects.
The three file-level rung 3 rows cover catalog construction, development
dispatch and styled startup. Other source rows stay partial. The test
for a projected origin with flat links now enters eo_reader, leaving three
plan-only refusal cases. The separate replay described below covers them.

## Later integration and diagnostics

The public runtime link builders use K bit transitions. Every paging
selection freezes the decoder installed at that point. Installing an
extended reader after projection sets a separate reader flag. Rust
constant expressions cannot call the exported functions. A rustc
reproduction reports E0015 even though both ordinary and dependent
runtime callers pass. See repro/links.rs.

eo_cursor compares bytes explicitly after the lengths match. The suite checks same-size unequal tokens, empty tokens,
truncated lengths and payloads. The lexical scan found no duplicate
top-level K names in the joined implementation, Slice[i64] or f32 literal
arithmetic. The largest local array in the origin modules is the digest
schedule of 64 u32s. Native and wasm32 execution and the undeclared-name
check ran with the new pin. The new clock scan exposed an untested
second truncated name during mutation sampling. That case now rejects
the changed subtraction.

A separate build joins the pinned core-eval, core-fetch and origin-state
implementations in their published orders. Each static library receives
a distinct symbol prefix. A first attempt mixed two nominal ValueError
types. The installer now reexports the original Core enum in the scratch
mirror. It also exposes route data to the evaluator facade. The pinned
source and vendored files stay unchanged. The combined run is separate
from the evidence for the three complete rows.

The first normalization experiment found a fixed 16,384-byte
workspace. The refreshed core-fetch now accepts caller-provided
workspace and agrees with Rust on the four sizes in repro/paged.rs.
An empty port exposed by tab or newline removal used to produce
None. The linked adapter now passes that spelling and the extra slash
after a tab-only authority through eo_authority before normalization.
The raw trailing colon still fails. The isolated driver now agrees on
all ten examples. The data seam
still assembles the typed request in Rust. Its fetch header, scope and
body entry points do not replace the whole request_of binding.

## Comparison quality

Field numbers and clock bytes come from the unchanged linked Rust
library. For deeper private state, observer taps in a disposable mirror
record individual outcomes during the Rust tests. This changes the
instrumented build. Events are deduplicated by value, so their multiplicity
and interleaving are not proved by replay. K-only tests cover private
ledger transitions, malformed loans, call order and capacity. The real
mixed tests retain their order, visible counts, seeded defects and model
assertions. The call trace distinguishes functions reached by each test.
A successful call does not establish that all work in that test was in K.
The examples compare stdout, including the two session surface drives.
No linker map or product-size equivalence is inferred from the seeds.

On 91ed8193, the previous timing run gave
128,750 ns Rust and 210,167 ns K at the median with the same checksum.
Several pairs varied by large factors on the shared machine. This is
a baseline for crossing the ABI. It cannot estimate the cost of a full
edit or page load. No timing threshold was used.

## Failures found and corrected

The initial mixed adapter failed the test that stages an empty page
before conversion. The fault set only the Rust payload, leaving K's
staged bit unset. The assertion reported left 0 and right 1. The
fault now drives the same K event as the production staging path.
Changing the adapter's page counters to a method also exposed two
remaining field accesses (E0615). The two old writes were removed.
A Rust binding search path error (E0463), an empty input in the trace
generator, a shadowed Python accumulator (K line 857: expected fn or
pub fn), a reserved parameter name (LSR0002: expected parameter name,
found `out`) and a failed wasm cursor certification were fixed before
the final run. No Rust test or expectation was relaxed.

The first mutation waves exposed missing exercises of identifier and
enum hashing, digest precedence, exact ticket capacities and the peak
outstanding page count. Extra Rust observations or private boundary
checks now distinguish these changes. The named fault checks require an
actual failing origin test. A compile error does not count as refusal
in that gate. Automatic kmutate sampling separately uses its own
classification. Surviving equivalent changes are documented in the TSV.

## Mutation audit on the previous pin

With 91ed8193, all 61 named faults caused failing origin tests.
kmutate sampled 548 changes across 14 implementation files and refused
542 with zero timeouts. Six equivalent results cover a redundant
descriptor capacity check, two scheme-only URLs, high-water equality
and two ASCII bytes that cannot match the target.
The uppercase first letter in Authorization was missing from the first
test wave. The final wave includes the fully uppercase spelling.
[Raw audit](oracle/mutation-results.tsv) and [equivalence reasons](mutation-survivors.tsv)
are checked separately. The only remaining file, types.lsrk, declares
the clock record and contains no implementation.

## Standalone controls

All nine binaries that call origin ran on the observer and the mixed
build. The flat, mapped and paged hosts returned their expected pairs.
The Notebook hosts opened the added note titled "a". The two session
drivers also ran the surface using a 200-byte reply body. The three
other binaries operate on Core directly. Both Hello drivers ran the
pinned Hello plan. The memory-only Notebook driver used a supplemental
state-backed one-note plan. The first input was refused with
`syntax-expected` at line 24 because an ordinary state list needs an
explicit key. Adding `key=n.id` to the supplemental input made the
unmodified driver pass. These three controls confer no origin coverage.


## Previous generated differential and skip controls

The seeded Rust binary invokes 25 native entries one million times
each or more. It generates a million fresh enum, entity, optional,
ranked and composite-key schemas in addition to recombining 31 distinct admitted schema observations with new
names and app identifiers, using the pinned collection-api digests.
Before generation it confirms the decomposed parts reproduce the
original shape and collection IDs. Rust byte and string operations
supply independent answers for the private wire protocols. The driver
covers all tag bytes, same-length cursor changes, truncated framing,
multibyte names, embedded controls, invalid UTF-8, zero, extreme values
and NaNs. The Set comparison uses Rust's ordered map to check first
reads under collisions and duplicate offsets. Generated field numbers,
window code and Set writes also cover u32::MAX. The first mismatch
identifies its iteration, RNG state and input. There were 687,977 invalid UTF-8 cases and 905,195 rejected
rows. This covers projections of admitted plans. The full plan decoder
and complete URL grammar are outside the generated claim.

All 69 direct adapter entries were exercised a second time with an
injected early error. Each chosen executable reported a failed test
after identifying the skipped function. Thirteen additional probes
change a successful K answer and require a downstream failure. These
cover all three complete modules and the clock bits. The check also compares the
recorded per-test calls with the committed manifest. It writes the new
trace in the build directory. Supplemental tests exercise clock entries,
link selection, unstored replies, recovery, overflow panics, direct
development calls and the two styled selection paths. A second Cargo
configuration enables native decisions, dialogs and image sizes. The
tests run separately from the unmodified suite.
The native replay, ASan/UBSan, Pilot and wasm32 each passed 544 origin tests.
The native and wasm32 libraries each retained 277 runtime checks after
482 of 759 sites were certified. The oracle records actual Rust case
names, ignored results and program outputs in the current evidence.


## Combined dependency result on the previous pin

The [combined evidence](oracle/linked.json) records the six dependency
libraries and the same origin source hash as the default check. The
unmodified 177 origin and five dependent checks, two ignored seed-7
model tests, five supplemental endpoints and nine fixture programs
passed together. All 69 direct skipped-call probes failed as expected.
The generated state-owner build did not print the ordinary CheckIr
summary, so its sites array is empty. The owner build exited successfully.
The check makes no claim about arbitrary consumers of those dependencies.

The default and combined runs used the same Rust toolchain. The first
combined compile hit E0308 because two copies of the evaluator's value
error were distinct types. The build now uses the Core reexport in the
disposable facade. The first link also warned about duplicate base
symbols, resolved by assigning per-library prefixes. The updated served
adapter initially required Debug for PortRefusal (E0277) and a local
page tag shadowed the failure formatter (E0618). Both were corrected
before running the reported tests. The earlier release differential
link mixed LLVM 23 bitcode with Apple LLVM 21. The generated driver
uses rustc -O over the normal pinned Cargo artifacts.


## Previous clean checkout audit

The runner previously updated the tracked vector, call and evidence
files. The archived runner now treats committed vectors, call traces
and mutation explanations as inputs. It emits fresh results below
CARGO_TARGET_DIR. The archive verification compared file hashes and
modification times in the crate before and after execution. The K-only
pass unset both RUST_TREE and EXACT3_BASE. No Rust checkout is needed
to join the K inputs or run native and wasm replay.

The first catalog mutation command after the dependency update failed
before seeding because collection-api now uses base_validate. Adding
the exact text module from its base 006 snapshot to the library and
mutation joins fixed the unresolved call. The unchanged baseline then
passed. The new automatic audit is reported above. A standalone test
of the linked mirror initially omitted the S build variable required
by the evaluator. The regular linked runner sets S and FETCH_OUT from
the same output directory used for the dependency builds.

The ticket log now checks the entire 64-bit offset against its capacity
before converting to a slice index. A corrupted offset of 4,294,967,297
previously aliased offset one. A dedicated test verifies refusal without
a write, then checks missing, wrong owner and consumed precedence over
a mismatched kind. The host uses checked length conversions for resource
names, argument counts, slot numbers and frame lengths. The generated
bindings independently reject slice lengths beyond u32.

## Plan-only cases

The published Plan modules now cover the three cases that never call
origin. The observer records the ordinary envelope and serializes a copy
of each rejected candidate with the Plan writer, after Rust has selected
the result. It returns that original result. No test file is edited.
For the ordinary decoder K reads the exact envelope header. For the
marker and scalar candidates K reads the declaration and body and runs
the shared decoded-plan checks. The latter compare the refusal reasons
Statement and Argument. This is a separate replay of candidate inputs.
No origin call is attributed to these tests in the mixed-suite trace.

The first test harness allocated a 106,336-byte frame, above wasm32's
65,536-byte default. The four captured cases need at most 2,610 input
bytes. Smaller test-only scratch loans passed. Arena growth also detached
the old JavaScript memory view. The runner now obtains a fresh view
after every wasm call. The four cases passed on all three native arms and
wasm32. Changing the magic error, callback boundary or scalar check
caused a replay failure. The three test rows now meet rung 2.

## Update 7 on 3214567e

The unchanged implementation passed the full refresh and linked suite
before the new ownership checks. The refresh approved 484 of 759 sites
on each target, up two from 91ed8193. The original 544 K cases passed,
as did the four Plan inputs. The 69 skipped calls and 13 changed results
were rejected in each build. The base snapshot is 007. The later merge
to aa4e82d684 added CoreEngine origin support files, copied unchanged.
Its ce_apply_origin_writes selects the sequence of requests. It does
not retain the live core session or call the supplied fallback.

### What moved

* **lib.rs** uses K-defined EoDoor and EoIssued records instead of
  splitting a ticket between Rust and a five-word loan. K names the
  page and capacity, verifies the page, stores the entire identity,
  checks admission and spends only an accepted or superseded reply.
  The adapter supplies initialized pages. A stale page cannot answer
  a different ticket with the same low byte. The last u64 ticket,
  a full loan and an unissued slot are covered.
* **served.rs** uses EoFlight for the live request, cancellation,
  outstanding writes and conversion costs. eo_delivery spends the
  request and sets the staging flag on success. The public counter
  snapshot is constructed on access. A test-only field accepts the
  extra cost that served_tests.rs injects directly, and passes it
  into K. The first integration build found that field access and
  a mutable borrow held across delivery. Both are fixed.
* **paged.rs** uses EoPage and a K-owned hash index. EoCursor rows
  hold the bucket directory, chains, full hashes and u64 lengths.
  K rebuilds chains when the storage grows. A candidate can resume
  after a same-length hash collision. Rust lends the record array
  and the variable-size byte frames, each at most 1 MiB plus the
  four-byte frame length. Paging.max_pages is u16 at the Rust pin.
* **links.rs** retains only the selection word. K resolves all five
  slots in EoBindings. The adapter binds dependency signatures on
  demand. The constant products remain available. The runtime calls
  for the clock codecs, builders and three accessors cannot be used
  in a Rust constant expression.
* **hook.rs** sends all site ranges to eo_prepare under one capacity
  contract. K deduplicates them in first-use order, stores both the
  bucket head and the nested range in EoSite, and returns the exact
  prefix to lower. Invalid chain tests exposed a nonterminating
  mutant. Both traversals are now bounded by the loan or live count.
  Two abandoned mutation attempts and an interrupted intermediate
  generator run are excluded from the evidence.

These changes leave all five rows partial. Rust still performs the
core transaction, binds the request and the decoded view, supplies
host function addresses and reborrows the live marked Scope. The
reproducers in repro/ cover the remaining boundaries. The CoreEngine
probe now tests an exported rollback operation. The hook probe uses
an actual named operation and exercises forwarding into a nested visit.

### Verification changes

The replay driver checks the exit status and version 2 JSON report.
It requires the expected entry, a complete run, no exhaustion and
the exact set of test names. A named fault needs an actual failing
origin test. The Rust-free replay passed 549 origin and four Plan
cases on native, ASan/UBSan, Pilot and wasm32. The wasm origin tests
certified 3,936 of 5,164 sites. The library certified 406 of 670,
leaving 264 residual checks. Named fields removed indexed accesses
from eo_source, eo_account and eo_page. The same-source comparison
above separates that change from compiler improvements.

The audit hashes each implementation and the tests generated for it.
All 280 new faults in door, served, paged, links, hook, session and
rows were refused. The seven other modules retained their 91ed8193
results with the original compiler pin. The combined sample refused
543 of 548 with five [equivalent changes](mutation-survivors.tsv)
and no timeouts. The timing run in [field-current.csv](oracle/field-current.csv)
has 11 pairs. Median Rust and K times were 128,500 and 213,833 ns
respectively, with checksum 33,779,200 in every pair.

The current generator covers 27 entries with a million cases each,
including both width and size bit patterns in eo_measure and the boot
clock's f64 parameter. Forced samples include both zeros, both infinities,
a NaN and both signs of a subnormal. The comparison tests raw payloads
when Rust passes them through and checks the clamped result by bits.
The run found 687,977 invalid UTF-8 inputs and 905,195 row refusals.
The original and mixed suites passed 177 origin and five dependent cases.
Both ignored models passed at seed 7. There were 74,998 observations,
474 distinct events, 294 direct vectors, 192 successful-call traces,
71 rejected skipped calls and 26 rejected changes to successful results.

[The linked result](oracle/linked.json) uses the same library hash,
compiler and Rust pin. It passed the same 177 origin and five dependent
cases, two ignored models, five default endpoints and nine fixtures,
including all 71 skip and 26 wrong-result challenges. Its six additional
libraries cover core-fetch, core-eval and origin-state. The native state
owner build emits no ordinary site summary.

The [mutation manifest](oracle/mutation-inputs.json) separates the inputs
used for each sample from the current checkout. The sample hash covers
the compiler pin, the full joined K source including shared and vendored
code and the exact tests passed to the compiler. The seven historical
joins were reconstructed from 935c85d2df and matched the implementation
and test hashes in the table. They retain their earlier pin. The current
checks also cover the replay scripts and each module's result rows.
The ordinary command verifies the manifest without seeding faults.
The mutation command writes candidate results and a new manifest under
the build directory when an input changes.

## Follow-up to the audit at 31a620780c

The [audit response](AUDIT-RESPONSE.md) records the key-index mutations
and the independent catalog controls. The same two-key contract now runs
in both the Rust observer and the installed build. The check compares
all exposed values, including order direction and source membership.
It also changes every output word in isolation. Supplying a changed
schema only to K caught a copy of the original Rust shape_id that
called K and discarded the result. The unaltered endpoint passed on
that copy, as it had for the reviewer.

The site cursor in styled startup is now u64. Its four completion codes
begin at 2^63, above the largest possible site array. The old ABI
refused the new test literals with LSR0105. The field overflow adapter
handles the zero returned by K with the overflow behavior of the Rust
profile. Four independent debug and overflow flag combinations exercise
that decision for field_number and port_write.

Opening now calls eo_slots once with the admitted field range and
absolute indices. K computes primary, secondary and projected offsets.
Rust lends that EoSlots record to Served for key diagnostics and carries
the chosen offsets into the dependency calls. It also takes the
collection ID from the catalog K built. This replaces the duplicate
Rust collection digest during opening, two computations of the primary
offset and the Rust projection and second-key subtraction. Neither the
live rollback callback nor the fetch request binding has moved. The
other blockers still reproduce on 3214567e. The five untouched files
exercise Cargo or Core alone. Three Core programs passed separately.

The current replay has 553 origin tests and four Plan cases. Native
and wasm32 libraries approved 411 of 675 sites. The wasm32 tests
approved 3,972 of 5,200 for origin and 1,572 of 2,271 for Plan.
The 30 entries in the seeded comparison now include the styled
cursor, EoSlots and key diagnostics. Each runs one million iterations.
The analyzer counts distinct calls in the loop. Calls on both fresh
and observed schemas count as one entry. The 11 paired field-number
measurements had medians of 140,500 ns in Rust and 272,666 ns in K,
with checksum 33,779,200. Several pairs took much longer under load.

The selective sweep used two jobs and up to 40 changes per file. Its
first stage runs the module's fixed K tests in order, stopping on
the first failure. The three-arm run checks survivors. The changed
catalog, styled and served samples refused 119 of 120 changes. The
remaining capacity guard is duplicated in eo_catalog. Including
unchanged samples under the current compiler gives 359 of 360 refused.
The 184 refusals and four equivalent changes recorded on 91ed8193
are retained as history only.
