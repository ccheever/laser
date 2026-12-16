# Route experiment

The first slice checks hinge admission. The K subtraction guard avoids overflow
at u32::MAX. Native release agreed on 40,000 seeded and boundary comparisons,
one three-arm test passed and Lean approved 5/5 sites. This scalar slice
does not establish full projection equivalence. The original SDK failed with
“libSystem.tbd: malformed file” under lld. Selecting the installed 26.5 SDK
resolved it. Apple ar rejected rcsD, so the oracle links the emitted C object.
Rustc must run under the reference toolchain with thin LTO to read the release
bitcode. Building serde_json as a workspace package panicked (“did not find
features”), resolved by building the actual route test targets.

## Value and URL boundary

The local location.lsrk ports the needed portion of exact-location
(location/src/url.rs). UTF-8 validation, loss replacement, form lookup,
component encoding and dot removal operate on K region offsets. codec.lsrk
implements JSON strings, arrays, maps, booleans, null and unsigned u64,
including surrogate pairs. Values are stored in words, including one word
per byte, with geometric growth. This is a memory cost and simplifies Wasm
loans. The host need only supply disjoint storage. The first comparison
matched 1,669 native requests and the same Wasm responses. Binding computed
loop bounds before iteration resolved Lean cutpoint failures in rtCmp and
callers. A loan must appear last after nested reads to avoid LSR1003.

## Table

Normalization and the domain set are shared between the linear and indexed
paths. The trie uses explicit pending nodes and checks captures at terminal
rows. Prefix work is measured in node visits like the reference. Linear
literal edge scans and pairwise shadow checks can cost more than Rust maps.
The 4,096-segment case avoids recursive traversal. Native and Wasm passed
2,110 cumulative requests including index counts, shadow checks and chains.

## Vector harvesting

The route tests provide snapshots for every input to the laws. The Rust
program records all outcomes before replay, including intermediate routers
and refusals. A random sequence found a real defect at vector 4874. Plain
replace honored an extraneous identity query list and minted visit 4 instead
of retaining visit 2. Only replace_entity now reads that list. The first
4,936 vectors then matched native and Wasm, including both 200-screen tests.
After merging ede7efbc the local URL port was replaced with unchanged
location/store.lsrk and location/url.lsrk from that snapshot. The loan header
passes between K allocators. No numbered base JSON snapshot was available.

Projection vectors include the reference sample stacks and hinges, generated
presentations and split thresholds, zero-width outlets, and u32 boundary
cases. The K projection uses zero for an absent modal handle. A numeric
visit with id zero has a nonzero handle and starts a real group. Native and
Wasm matched 5,238 requests through this step.

## Integration and counters

The K entry now publishes an opaque table image and exposes check and visit
counts. Each borrower copies the live prefix into its own disposable loan.
The adapter converts borrowed positions back to references and aggregates
the per-call deltas in Rust atomics for the debug API. The pinned Rust VM,
plan builder and dependent remain Rust. With the business modules replaced,
all 40 original tests and 22 exact-core-route tests passed. The first version
of the byte comparator found that a refused transition inherited input field
order on vector 4848. Rebuilding the restored router envelope in declaration
order fixed this. The parent index u32::MAX now means an invalid reference
when explicitly present. Only null denotes absence. All 5,253 answers,
including the extra parent, insertion and protocol tests, matched the Rust
wire values. Forty-six K changes each produced a vector mismatch.

The benchmark named corpus-navigation will replay the first full corpus
sequence 200 times per sample, three alternating pairs, after checked warmup.
Measure JSON input through complete trace output in both optimized libraries,
with reusable K loans. Record process peak memory separately from live K
region size. Inspect all paired observations. This single run is descriptive.

## First run on dc92ac9b before the replay changes

See [evidence.json](evidence.json) and [coverage.csv](coverage.csv). The
new pin permits importing public fixed-integer records. This port has no
duplicated plain record declarations to replace. Its private variable-length
objects share a u32 region and the modules call private helpers. The join
therefore remains. The local helpers provide a growable word vector, sorted
maps, a UTF-8 and unsigned JSON codec, and explicit traversal stacks. The
merged base tree had no numbered snapshot for these representations.
The two unchanged location modules are identified by vendor/location/SNAPSHOT.
No Rust allocator, JSON parser or URL service runs inside the K library.

All 5,315 Rust input/output pairs were regenerated with the original crate.
The corpus includes 2,333 navigation traces. The generators mirror branches
from the inline tests and fixtures, with seed 1038 for additional inputs.
The independent Rust test run is important because the generators are hand
maintained. Inputs for the runner seam pass through the original plan
builder and VM during integration. The 23 wire operations were compared
as JSON and against Rust-derived bytes after field ordering and control
escaping. Optimized native, forced ASan/UBSan and Wasm32 matched all pairs.
The harness also checks bad UTF-8, malformed JSON, overflow, short storage
and retry. Mutations are built one at a time. A compiler error or harness
failure earns no credit. All 46 caused mismatches. Lean approved 1,644 of
1,899 CheckIr sites, leaving 255 residual. Remaining checks stay enabled.
This does not establish functional correctness or termination.

The original all-literal three-arm replay command exited unsuccessfully.
The first check.sh collected the other evidence and returned 2.

    [LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576

Vectors 2108 and 2109 need 1,213,228 and 2,221,186 u32 words respectively.
The cap is on the test's backing array. The ABI accepts larger loans. On
the first protocol test with 524,288 words, Pilot made no visible progress
for over five minutes before interruption. A reduced probe of 16,384 reads
timed out after 30 seconds without compiler output. See oracle/large_probe.lsrk
and oracle/pilot_probe.lsrk. The passing three-arm sample covers 30 vectors
across all 23 operations plus the original crease test and three private
workspace tests. The 40,000 scalar hinge comparisons run separately.

All 40 original tests and 22 dependent tests passed in the integration
copy, including the small-stack deep trie. The initial integration pass
was recorded without promoting any row beyond rung 1. Pilot coverage of long
traces, concurrency and arbitrary adapter use remain weak evidence.
The adapter's ABI translations include Rust serde traits, owned mirrors
for returned data, borrowing by positions, and atomic aggregation of
debug observations. The Rust work counter callbacks are delivered in a batch.
The const and no_std surfaces were not tested as replacements. The
normal K path has no host-facing operations beyond the input/output loans.

## One corpus-navigation run

macOS arm64. The first sequence has 25 steps. Each sample processes the
same 2,048 input bytes 200 times and writes 5,474,600 bytes in total. The
Rust harness uses optimized thin LTO and the release crate. K uses the
release ABI C at clang -O3 with FP contraction off. Each process checks a
warmup result and verifies the total output length. RSS is the maximum
resident set size in bytes from /usr/bin/time -l for the entire process.

| Pair | First | Rust ns | K ns | Rust RSS | K RSS |
|---|---|---:|---:|---:|---:|
| 1 | Rust | 60,837,125 | 51,407,375 | 4,767,744 | 4,014,080 |
| 2 | K | 50,950,041 | 51,944,209 | 4,636,672 | 4,096,000 |
| 3 | Rust | 51,449,333 | 48,355,208 | 4,734,976 | 4,030,464 |

K uses 353,100 live region bytes per trace in a reusable 524,288-byte
workspace plus 32,768 output bytes. The Rust path materializes serde values
and allocates output on each call. This measures a complete JSON workload,
including those different allocation choices. The median times are 51.45 ms
Rust and 51.41 ms K. Paired K minus Rust ranges from -9.43 to +0.99 ms.
Three noisy pairs in one run support no speed or adoption claim.

## Second steering and base snapshot

The coordinator merged snapshot 002. The unchanged text module now supplies
base_scalar and base_validate. The source join selects those functions and
normalizes indentation. Validating the incoming UTF-8 once replaces the
per-string validator. Escaped scalar and surrogate checks remain in the
route reader. The base JSON module emits sorted JSON or accepts syntax.
It does not provide the mutable offset objects used by the route region,
so the route-specific object builder and declaration-order writer remain.
The new boundary passed all 5,315 optimized native comparisons before
starting the Pilot replay work.

## Exhaustive slice replay

The first attempt to give Pilot ordinary u32 loans eliminated the fixed
array declaration but still copied a tagged value per word per call. On
the exploratory vector 2120, the original loan took about seven seconds.
The same joined K with byte-addressed workspace operations took less than
one second. This is a harness observation, separate from the baseline.
The storage expansion in oracle/pack.py only reads K source. It has no
access to expected answers. A word at index p occupies the four bytes
beginning at 4p. The harness bounds workspace to 2^23 words. The validation
and navigation algorithms are unchanged.

Both native builds execute the packed form on all original inputs in
addition to the conventional word ABI. They also run all 1,026 additional
inputs used for the two splits and the protocol replay. The packed native
and forced builds each matched 6,341 requests. Lean approved 1,805 of
2,868 sites for this representation, with 1,063 residual. The cost of the
extra byte indexing is visible in these counts. The original ABI now has
1,641 of 1,896 sites approved and 255 residual. Neither build takes a
safety-check exemption.

The two deep vectors have a shared prefix followed by distinct literal
terminal edges. Splitting only at segment boundaries gives eight segments
per group and 512 groups for each test. The harness reconstructs the
original prefix exactly and sends every group, even when the bytes repeat.
Each group checks the original root and the two terminal branches.
Each lookup result remains [1, 2, null] with no fallback. The Rust oracle
charges ten visits for the fixed edges and starting nodes with an empty
prefix. Counting that work once and adding each group's excess reproduces
20,490 visits. The original native and Wasm runs also check the entire
4,096-deep index in one allocation. Only those full runs establish the
deep allocation and traversal behavior.

A one-byte nonempty payload retains the same protocol template, URI,
query name, reserved-character escaping and fragment. The original
16,384-byte value and its reverse lookup remain in the full native,
sanitizer and Wasm tests. The first 200-screen validation probe failed
with `Trap(FuelExhausted)` using the CLI default. The library driver
supplies 100 million units for the three full-scale requests. All three
passed in Pilot without reducing or splitting the 200-screen table.
The ordinary five-million-unit budget applies to all other calls.

The driver checks the Pilot, syntax, IR and verifier sources against the
compiler pin. It uses the same lowering and verification as laser test.
It compares every response directly with the Rust-derived bytes. The
evidence writer requires every vector and piece ID exactly once.
The standard CLI sample also runs the ordinary word representation.
Reviewing WORKAROUNDS.md found no duplicate declarations, unresolved
helper calls, dynamic eq_at, float arithmetic or large local arrays in
either joined library. The largest local array in production is 128 words.

## Historical rung 3 result on dc92ac9b

The full check returned zero. All 6,337 planned Pilot calls passed,
accounting for 5,311 unchanged inputs, 1,024 pieces from two deep inputs,
and two one-byte protocol inputs. Every original request passed optimized
native, forced ASan/UBSan and Wasm32. All 46 seeded source changes led
to a concrete mismatching vector. The 34 standard CLI tests passed, as
did the standalone hinge test and the 40,000 hinge comparisons.

The adapter then passed 40 original route tests and 22 exact-core-route
tests. Byte comparisons confirmed the inline test sections, route fixtures
and dependent files remained intact in scratch. This establishes rung 3
under the revised replay instructions. It does not establish monolithic
Pilot execution of the two deep requests or the original long payload.
The one earlier timing run remains the baseline for the initial word
implementation, predating the base 002 validator. No new timing run.


## Independent audit and rerun on 378c10b8

The old differential generator assumed that validating a table exercised
its behavior on malformed declarations. Several public Rust methods read
unvalidated tables. The ten audit inputs failed in three separate branches
before the fixes. A further projection test exposed a last-write versus
first-write difference for duplicate route names. The response document
lists the new checks. Python still selects and transcribes inputs. Rust
executes the unmodified crate and supplies the expected values.

The compiler now checks the three previously skipped invariants. Testing
the depth bound requires reaching the back edge after pushing container
128. The encoder finishes that case and refuses a 129th container. The
ordinary build has 1,694 of 1,971 sites approved by Lean and 277 residual.
The packed variant has 1,881 of 3,027 approved with 1,146 residual.
Residual checks remain enabled.

Validation now allocates one generation mark per row. When a previously
validated parent supplies its keys, its own successful walk already proves
the remaining ancestors acyclic and their keys included. A literal-only
table uses an open-addressed set of canonical segment sequences. A hash
collision still requires full equality. Tables containing captures retain
the domain-aware shadow algorithm. The region remains monotonic within a
call, and indexed lookups still copy the live published prefix.

The adapter test uses a root named r000000 and six-digit names r000001
onward. Each row has its predecessor as parent, and each nonroot path is
a slash followed by its name. The check used 67,108,593 words at 218,303
rows. Adding one row exhausted the 67,108,864-word loan. The direct ABI
returned zero and the integrated check and checked publication returned
the same K capacity error. This threshold applies only to that workload.
The Rust oracle was not run at that size. Its parent walks make a full
reference comparison impractical there.

### Pinned benchmark rerun

The audit changed the Rust toolchain and compiler, so I repeated the single
corpus-navigation run with rustc 1.100.1 and Laser 378c10b8. The workload and
warmup are the same as above. Python wait4 records peak resident bytes.
Each K run used 352,304 live region bytes and emitted 5,474,600 output bytes
over 200 traces. Both programs consumed the same 2,048-byte request per trace.

| Pair | First | Rust ns | K ns | Rust RSS bytes | K RSS bytes |
|---|---|---:|---:|---:|---:|
| 1 | Rust | 48,589,917 | 47,905,167 | 4,685,824 | 3,997,696 |
| 2 | K | 45,885,000 | 49,774,750 | 4,603,904 | 4,030,464 |
| 3 | Rust | 46,450,250 | 47,255,167 | 4,653,056 | 4,030,464 |

The median was 46.45 ms for Rust and 47.91 ms for K. The K minus Rust
difference changed sign between pairs. The machine was shared and mutation
testing was in progress, so these samples support no general speed claim.

## Checked table loans

[observed] The typed builder in contract/types already supplies a table
offset in the route arena. Its caller previously discarded that offset
after validation. The shared module now publishes the same offset on
success. Shape construction can borrow the original region, including its
name index, global parameter order and each pattern's local key order.
There is no second table or new routing algorithm. See
[the stable interface](EXPORTS.md) and [the builder tests](oracle/shared_builder.lsrk).

[observed] The sibling import tests exercise the checked index, fallback,
read-only name lookup, parameter order and reuse with route_again. The
typed tests distinguish a rule violation that returns its diagnostic
from a short region that cannot hold that diagnostic. At integrated
revision 03cc742837 a scratch probe joined the unchanged ct_routes_build
and its existing route dependencies with shared/route_table.lsrk. All
three test builds kept the original handle and read row and parameter
IDs after checking. This probe did not change the consumer's source or
credit its waiting lines to route.

[observed] The base 007 text snapshot supplies byte-identical base_scalar
and base_validate bodies to the joined route module. The current pinned
compiler bundles std/fmt_bytes.lsr during Rust compilation, so the Pilot
build includes std in the same pinned archive as crates.

## Round 3 on 3214567e49

An unchecked pattern index is observable even on a table rejected by
check. The linear matcher applies its first-segment filter to the raw
pattern. A trie walks normalized segments. For the second declaration
`/x/../a`, direct lookup of `/a` used to return null while the published
index returned 1. Seven reduced failures and three misses now cover both
the normalization and the missing-index branch. Building the trie once
also keeps publication visit accounting distinct from launch indexing.

The typed JSON reader and writer have different limits. The reader
compares against the reference Value decoder and rejects the 128th open
container. The writer can emit 128. The generated test compares unsigned
wire requests, including damaged bytes inside an unused member. It does
not model arbitrary serde visitors. A typed serde visitor may ignore a
deep unknown member, whereas decoding to Value first can reject that
member. The visitor required for a public Rust record is therefore still
part of the partial row even though the K wire codec passes these cases.

An equal-answer substitution in the adapter goes undetected in a pure
value comparison. For each computing entry we now check the stock result
and observe an actual generated binding call. A digest of both reviewed
adapter sources detects call-then-substitute edits. It does not replace
review of an intentional change to these sources. The runtime tests
compare observations of opaque handles, such as fallback and successful
construction, rather than their private layout.

On this shared macOS arm64 machine, three Rust samples for 200 traces
took 63.44, 69.01 and 61.08 ms. Three K samples took 54.58, 56.42 and
46.52 ms. Median peak RSS was 4,571,136 bytes for Rust and 4,014,080
for K. K used 352,304 bytes of region storage. Each sample processed
2,048 input bytes per trace and produced 5,474,600 output bytes in all.
These concurrent-load samples do not establish a stable speed ranking.

## Retained mobile geometry

The route owner already had the settled rows in the second element of
rtLayout. Copying that element avoids a second pass over encoded JSON and
preserves the original column numbers, hidden leading panes and RTL x
positions. The direct layout reader trusts nested offsets from the live
K builder. A separate wire entry parses its own request. The engine owns
the selected order interval and predicted Back visits. Neither can be
recovered from rectangle positions. Retention validates all rows and both
capacities before writing either buffer, including on a failed replacement.

The optional reader verified 18 of 31 sites and the joined provider
1,784 of 2,084 with Lean. Residual checks stay in place. All 110 rects,
223 project and three layout results matched the recorded Rust answers.
The 314 nonempty results also refused a one-word shortage without writing.
Eleven additional request and workspace refusals passed. Seven K tests
covered the reader, provider and edge guards on all three arms.

The separate mobile harness uses sibling K sources only in scratch. It
passed one Android and two Apple tests on all three arms, including
CoreEngine fallback and a committed two-column projection. The first RTL
column started at x=281 and the second at x=0. Apple received that order.
The cap-one test preserved the next slot. This is an interface test.
Integration into each shipping session remains with the consuming crate.

The first mobile mutation pass rejected 67 of 80 edits. The additional
guards exercise exact header ends, allocation failure, list shape, map
kind and an unrelated five-step trace that has the length of a layout.
See the [column ledger](oracle/column-sweeps/mutation-survivors.tsv)
for the two equivalent edits. Neither module adds Rust lines to coverage.
