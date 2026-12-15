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

## Final run on dc92ac9b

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

The complete three-arm replay command exits unsuccessfully. check.sh
continues to collect the other evidence and returns 2 after writing it.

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
copy, including the small-stack deep trie. The independent integration pass
is recorded without promoting any row beyond rung 1. Pilot coverage of long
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
