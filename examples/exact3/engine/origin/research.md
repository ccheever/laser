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
The field domain ends at u32::MAX - 1. The extra ABI probe expects an
overflow trap for u32::MAX. This is outside the admitted field domain.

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

The second snapshot is port/exact3 9a723f226. It contains 459 directly
vendored files after removing six upstream deletions. The runtime links
only the unchanged collection-api lib and digest sources. The other
snapshots preserve the available types and algorithms for later
integration. Joining private sources still matters because EoClocks uses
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
The evaluator cannot run a marked callback with the borrowed snapshot.
The plan snapshot has no end-to-end callable equivalent of the admitted
CollectionPlan operations used here. The native callback and retained-view
probes and cutpoint failure are in the lane's BLOCKERS.md. No local fake
engine, evaluator or decoder supplies their results. The mixed harness
therefore cannot establish rung 3 for any whole source file.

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

On 2f0700f0, the [second timing run](oracle/field-current.csv) gave
154,625 ns Rust and 509,791 ns K at the median with the same checksum.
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

With the pinned 2f0700f0 compiler, all 41 named faults caused failing
origin tests. kmutate sampled 449 changes across the 13 implementation
files. It refused 444 with no timeouts. The five equivalent results
change a private starting bucket, repeat the no-space check, or alter
ASCII folding only for characters that can never match the target.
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
