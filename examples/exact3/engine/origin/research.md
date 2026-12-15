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

The schema transport is private. The Rust projection uses the plan's
row_field rule, flattens field, entity and enum names, and lends one
buffer. K computes the digest parts in order, stable shape id, collection
id, field numbers, optionality, signed keys, projection and source.
Only well-formed admitted plans may use this transport. The adapter still
allocates the Rust descriptor mirror and leaks it for the static return.
Digest code uses private fixed arrays and no heap. Pilot replay includes
the wide 200-field declaration. A Rust compile failure E0463 with a
dependency-only search path was fixed by making the generated binding
rlib visible to the direct caller. The original unsafe-code ban stays.

## Ownership and limits after the dependency refresh

The port/exact3 snapshot at aa1a78cb3 supplied 469 direct K files.
The combined check uses 118 more unmodified transitive sources, order
files and adapter inputs. The main origin library links the collection-api
lib and digest files with the matching base 006 text module. Joining private sources still matters because EoClocks uses
bool fields and the collection digest uses internal helpers. No frozen
type was changed. The host lends initialized arrays and owns Rust object
lifetimes. These are the local replacements for behavior that Rust
provided through its containers.

* A first-occurrence table with linear probing replaces the offset tree
  lookup. One code offset produces one read, including a missing read.
  The scratch adapter still allocates a table when there are no sets.
  It copies typed answers into the caller's BTreeMap.
* A dense five-word ticket log replaces the issued map. The ledger
  cannot check a Rust ReplyStamp itself. Rust validates the session
  and epoch before K sees a ticket. K rejects mismatched owners,
  operations, reused answers and superseded reads. Refused values stay
  retryable. These arrays use u32 indices and need a new buffer before
  exceeding the ABI length limit.
* The cursor set uses a length-prefixed byte log over already valid
  UTF-8. Membership is linear in the bytes held, a possible regression
  relative to the Rust hash set. The maximum page count bounds growth.
  Position, pending acknowledgement and settlement are separate. A
  later refusal can replace an unaccepted acknowledgement. K owns the
  next-page decision. Rust owns URLs, row values and request payloads.
* The hook searches offset/length pairs and snapshot slot identifiers.
  It stores lowered instructions as Rust objects. The query is linear
  instead of logarithmic. Borrowed scopes, marked evaluation, backup
  writes, engine startup, typed plan and value ownership still require
  the Rust dependencies. The publication protocol requests restoration
  inside the core callback, then selects the appropriate log operation.

The origin group is open in core-engine/GROUPS.tsv. No implementation
of ce_new_origin or ce_apply_origin_writes was found in this snapshot.
The evaluator's ce_drive and origin-state's os_capture have separate
representations for a live frame. A Rust closure still hands a reborrowed
Scope to the argument evaluator. The plan snapshot lacks the admitted
CollectionPlan encoder and reader required by the origin API.
The three file-level rung 3 rows cover catalog construction, development
dispatch and styled startup. Other source rows stay partial. The test
for a projected origin with flat links now enters eo_reader, leaving three
plan-only refusal cases in the partial test rows.

## Later integration and diagnostics

The public runtime link builders use K bit transitions. Every paging
selection freezes the decoder installed at that point. Installing an
extended reader after projection sets a separate reader flag. Rust
constant expressions cannot call the exported functions. A rustc
reproduction reports E0015 even though both ordinary and dependent
runtime callers pass. See repro/links.rs.

The dynamic needle of eo_cursor is compared only after the stored length
matches. The suite checks same-size unequal tokens, empty tokens,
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
A separate authority edge remains. The raw spelling `https://a:\t/`
passes Rust's authority check. URL parsing discards the tab and
normalizes the empty port to `https://a/`. K refuses after removing
the tab, so origin would store a different first cursor. The isolated
comparison reports all three differences and exits 101. The data seam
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

On 2f0700f0, the [latest timing run](oracle/field-current.csv) gave
126,750 ns Rust and 274,667 ns K at the median with the same checksum.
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

## Mutation audit

With the pinned 2f0700f0 compiler, all 56 named faults caused failing
origin tests. kmutate sampled 508 changes across 13 implementation
files. It refused 504 with zero timeouts. The four equivalent results
repeat a no-space check, write the high-water mark back at equality or
alter ASCII folding for two characters that cannot match the target.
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


## Generated differential and skip controls

The seeded Rust binary invokes 23 native entries one million times
each. It recombines 31 distinct admitted schema observations with new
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

All 62 direct adapter entries were exercised a second time with an
injected early error. Each chosen executable reported a failed test
after identifying the skipped function. The check also compares the
recorded per-test calls with the committed manifest. It writes the new
trace in the build directory. Supplemental tests exercise clock entries,
link selection, unstored replies, recovery, overflow panics, direct
development calls and the two styled selection paths. A second Cargo
configuration enables native decisions, dialogs and image sizes. The
tests run separately from the unmodified suite.
The native replay, ASan/UBSan, Pilot and wasm32 each passed 520 tests.
The native and wasm32 libraries each retained 272 runtime checks after
450 of 722 sites were certified. The oracle records actual Rust case
names, ignored results and program outputs in the current evidence.


## Combined dependency result

The [combined evidence](oracle/linked.json) records the six dependency
libraries and the same origin source hash as the default check. The
unmodified 177 origin and five dependent checks, two ignored seed-7
model tests, five supplemental endpoints and nine fixture programs
passed together. All 62 direct skipped-call probes failed as expected.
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


## Clean checkout audit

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
passed and all 40 catalog mutations were refused. A standalone test
of the linked mirror initially omitted the S build variable required
by the evaluator. The regular linked runner sets S and FETCH_OUT from
the same output directory used for the dependency builds.

The ticket log now checks the entire 64-bit offset against its capacity
before converting to a slice index. A corrupted offset of 4,294,967,297
previously aliased offset one. A dedicated test verifies refusal without
a write, then checks missing, wrong owner and consumed precedence over
a mismatched kind. The host uses checked length conversions for resource
names, argument counts, slot numbers and cursor offsets. The generated
bindings independently reject slice lengths beyond u32.
