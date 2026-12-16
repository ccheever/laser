# Diagnostic port study

## Ownership

K owns record construction, typed JSON validation and canonical field order,
deep rendering, quoting, SHA-256 and edit planning. A flat node pool holds
objects and children by u32 index, with spans into a second byte pool.
Parent links allow iterative walks. The parser checks required and unknown
fields, duplicate keys, escaped surrogate pairs, enums and unsigned ranges.
The JSON interface accepts the current tree and publishes a new one.
The Rust builders use a positional stream. Copying the tree for each
call remains a cost of the adapter.

A request pass establishes read order before the host supplies completions.
The second pass verifies paths and revisions and checks overlapping edits,
UTF-8 boundaries and insertions. It writes plans only after every file
passes. Failure vectors include the ordered errors and displayed host text.
Unreadable data, stale input and insufficient space are separate results.
The original callback is synchronous and has no cancellation channel.

The shared K TOML reader links events in decoded key order.
K projects them into the catalog, validates IDs, severity, classes and
metadata, walks the inventory through LIST and READ requests, sorts the
returned trees and generates declarations. The integration build reads
its supplied TOML file. Other K calls use the checked-in table and schema.
The original build script has no asynchronous cancellation facility.
Missing tree roots become empty listings. Invalid replies, missing inputs
and mismatched names are refused. Operation 42 uses the snapshot 007
reader and shared context and projection formatters. After linking, three
index words store the destination node, descriptor and child cursor.
The typed visitor consumes positional and named structs, accepts full
u64 budgets and handles delayed numeric conversions in field order.
The legacy compile ABI preserves the original conversion error offset.
The request queue and input presence flag live in K. The adapter
executes directory, metadata, file and build-environment calls.
Operation 28 selects the first
semantic failure and emits the original message in K. It checks fixture
presence after each row and unexpected directories after all rows.

Only direct third-party serde calls use Rust derives. Named function
arguments work inside K, but an exported host visitor gets LSR0105.
The adapter converts fields to a positional stream. K builds and walks
the linked nodes, validates the types and writes returned values.
Checks compare a million native transports with the reference types.
The external JSON codec accepts positional structs as well as maps.
The four fixture source files contain only doc comments and are
replayed as archive bytes. Shared
snapshot 007 supplies SHA-256, UTF-8, radix and number operations.
The TOML reader is copied unchanged from base/snapshot/007/toml.
Local helpers implement lossy decoding, JSON, trim, storage and formatting.
No Exact3 workspace dependency was reimplemented.

## Independent audit

The earlier runtime parsed the entire embedded table for each lookup.
Its local event and text arrays exceeded the default Wasm stack by 160
bytes. The runtime now links K-generated row frames in caller memory.
The check regenerates them from the Rust checkout's TOML file with K.
The K build ABI continues to parse its input, including malformed tables.
The one-million-table comparison therefore still exercises the reader.

The latest results are in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) and
[evidence.json](evidence.json). Each crate now verifies its vendored base
snapshot. Named regressions, generated comparisons and observed FFI
calls cover different failure modes. A second probe now changes
the reply after a successful K call and checks the public result. This
also catches an adapter that calls K and discards its reply.

## Earlier evidence before the independent audit

The harness copies test bodies for call interception. The integration run
uses the unmodified tests. The workspace is narrowed in scratch to avoid an
unavailable ibex Git dependency, keeping locked offline Cargo builds.
The 16 Rust cases include 61 catalogue rows, 195 fixture files, machine
repairs, five seeded refusals and the committed reference page. Other vectors
include SHA padding boundaries, ordered reader calls, lossy command bytes,
custom Id and Entry values, range clamping, the single-file alias and all
builder variants. A seeded byte stream and nested records exercise revision
and rendering. The larger optimized native check adds 1,000 digests and
427 JSON results including malformed inputs. It caught a missing backslash
in surrogate recognition. Malformed fixture messages beyond the empty
record seed are only classified. The test-only command buffer is 4 KiB.

Compilers 378c10b8 and 2f0700f0 both approved 1,215 of 2,454 sites on each target with
1,239 residual. The Rust compiler was 1.100.1. The archived checks produced
identical evidence apart from the compiler commit. The integration adapter
passed the original 16 tests plus four exact-op tests. All 27 named
mutations triggered assertion failures. The final joined replay includes
240 vectors and 34 K tests. All 274 passed on native optimization,
ASan/UBSan, Pilot and WebAssembly. The final Wasm replay approved
1,731 of 2,998 sites with 1,267 residual. The build row remains partial at rung 2
because the failure text has incomplete coverage.

The archive check regenerates 15 of the vectors by running the unmodified
Cargo build script from its JSON artifact path. They cover invalid and
duplicate identifiers, class and severity, required fields, missing inputs
and records, unexpected directories, competing failures and success.
The native harness tests the storage calculations and growth limit without
allocating oversized inputs. Large offsets remain u64 through clamping and
edit refusal. The optional dev Wasm trace reached all 126 dg_ functions.

The earlier per-file Kmutate searches in `oracle/faults.tsv` used the Wasm
replay on fresh copies. Of 661 seeds, 470 were refused immediately,
six timed out, and 185 survived. Follow-up tests covered short buffers,
malformed JSON, directory replies, bad archives, unknown IDs, packed
edits and generated source text. Rechecking matching token positions
refused 173 of the survivors. Eleven were equivalent. One timed out
on the new invalid UTF-8 test because removing the width-zero return
stalls the trim loop. The other six timeouts affect traversal loops.
No timeout counts as a refusal. See `mutation-survivors.tsv` for
equivalence reasoning.

The audit in `oracle/audit-faults.tsv` samples each authored implementation
file again, including refusal.lsrk. It rejected 680 of 701, timed out on
seven loop changes and initially accepted 14. Eleven are equivalent.
The new test_dg_build_precedence checks the 81-part dotted-key sentinel,
an unknown operation with a valid inventory, and a short node buffer with
invalid TOML. It refused each remaining change in isolation. Repeating
the same 40 ingest.lsrk mutations rejected 39, including all three. The
single survivor checks for a zero event count. Every successful parse
includes a root. See `mutation-survivors.tsv` for the proofs.

## Authoring

The complete catalogue and one record share pool storage. Rewinding the
record region after each explanation keeps intermediate memory bounded.
Fixed test buffers add stack pressure, so the Wasm replay reserves 2 MiB.
The fixed join keeps private record types and boolean fields in the same
compilation unit as their users. The shared parser and digest use
separate names. The join rejects duplicate top-level declarations.
On this SDK the native build uses Apple's linker. The Wasm build uses LLVM 21.

## Timing check at 378c10b8

The archive benchmark computed 2,000 revisions of apply.rs per sample
and implementation. All six digests agreed. The shared process peaked at
2,310,144 bytes RSS. The two implementations traded places on a busy host.

| Rust ns | K ns |
|---:|---:|
| 101149417 | 57871708 |
| 65503959 | 95346709 |
| 38925041 | 70762708 |

## Single timing run on the earlier dc92ac9b compiler

`bash check.sh bench` computed 2,000 revisions of apply.rs per sample,
alternating order and starting with Rust. The digest was identical across
all pairs. Process peak RSS was 2,260,992 bytes for both implementations
together. K took longer on every pair. This workload measures revision
hashing alone on a shared machine.

| Rust ns | K ns |
|---:|---:|
| 27381584 | 45218375 |
| 29811334 | 41823500 |
| 32012500 | 43593750 |

## Update 7

The public diagnostic type used by web is in shared/diagnostic.lsrk.
Its separate importer creates and edits fixed arrays of nested records.
A seeded oracle compares one million lists in web order against Rust
`exact_diag::render`. It includes equal keys with distinct payloads, an
absent actual versus an empty actual, non-ASCII text, the u64 byte limit
and custom documentation links. The K title table is checked against
the regenerated catalogue. The compiler needs every nested public record
imported explicitly. A live prefix length allows users to lend a fixed
array with unused capacity without taking a subslice of record storage.

The Rust serde derives still implement arbitrary external calls.
The adapter transports no JSON for typed arguments or builder results.
A serializer supplied by the caller cannot be exported as a K function
argument. The small reproducer returns LSR0105 on 3214567e.

Build failures use the original table declarations in the oracle.
New cases include positional rows, missing fields, wide integers, dates
as map values, nested errors, repeated fields and competing semantic
refusals. K emits the complete parse diagnostic and issues filesystem
requests. The host uses std::fs and environment variables, executes the
issued requests and writes returned source bytes. The build script has
no cancellation API.

### Mutation evidence on 3214567e

`oracle/u7-faults.tsv` covers all eleven edited or new implementation
modules. The first run refused 362 of 400 mutations. Added cases caught
31 survivors in isolation. After whitespace cleanup the transport sweep
ran again. It caught 39 of 40, including both previous survivors.
The table uses that last run, giving 364 initial refusals and 29 more
from follow-up tests. Five equivalent changes are documented in
mutation-survivors.tsv. Two loop changes timed out and earn no credit.
The record declarations in types.lsrk offered no mutation sites.
The shared record sweep runs `bash oracle/shared/check.sh fault` from
the crate root. It checks the imported file against committed web lists.
Every other module uses oracle/fault.sh. Unedited modules retain their
earlier sweeps in oracle/audit-faults.tsv (2f0700f0) and the round 3
sample is preserved in oracle/round3-faults.tsv (9d7587d8).

### Revision timing on 3214567e

The clean archive's native release harness ran in `bench` mode on the
shared host. Each sample hashed apply.rs 2,000 times per implementation.
All samples produced the same digest. The process running both
implementations peaked at 2,408,448 bytes RSS. These samples measure
revision hashing only.

| Rust ns | K ns |
|---:|---:|
| 42014500 | 64996250 |
| 38546083 | 54580334 |
| 39818083 | 56475875 |

## Round 4

Fixture path order is distinct from the byte order used for diagnostic
ids and edit planning. Within a tree obtained from read_dir there are
no empty, current or parent components. A slash sorts before a byte that
continues the same component. The file sorter compares the original
spans and merges through the next links in O(n log n) comparisons.
Different raw paths can collapse to the same public name. They keep
their payloads and original path order.

The Unix host keeps raw names until K has sorted them. K converts
invalid subsequences with the same replacement spans as the command
renderer, without trimming. Backslash normalization applies to public
paths only. K writes Rust literal escapes for controls in generated
source. Invalid UTF-8 in a physical path can leave an include pointing
at a lossy spelling. The stock generator does the same.

The adapter test records returned source bytes from the ABI and reads
the final files after publication. A negative control runs the actual
stock builder against a disposable tree after K, ensuring that calls
alone cannot satisfy the publication check. Fault injection also changes
the schedule, output, presence or refusal of each build operation. The
public serde visitors remain the only partial library work.

## Session and CLI findings

The web record reserves one related site and one command. To keep its
layout stable, the session and CLI module stores list offsets in a
separate Diagnostic record. It borrows the caller's storage and walks
consequences with a stack of parent row indices. The source text check
uses base_validate from the existing vendored base module. The JSON
writer handles the doc prefix inside the quoted id and checks every
reachable span and tag.

The new client copied the module and text.lsrk to a fresh directory.
Thirty-two Rust vectors and six K checks passed in all three native
arms and Wasm. One million native cases matched the pinned Rust
builders and serde_json bytes. The initial refusal fixture used an
empty string at the pool end as an invalid span. Moving it past the end
corrected the fixture. The first fault sample exposed two unchecked
early exits after short writes. The final test guards the last byte
before a related location or sibling would be written. All 40 sampled
mutations were then refused. Both target verifications approved 1,012
of 1,038 client sites. The release native comparison build approved
300 of 417 sites and the Wasm replay build approved 1,228 of 1,345.

This is an additional importer check. It does not establish downstream
integration of session or CLI. The open serde visitor limitation and
the source coverage totals are unchanged.
