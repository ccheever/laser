# Diagnostic port study

## Ownership

K owns record construction, typed JSON validation and canonical field order,
deep rendering, quoting, SHA-256 and edit planning. A flat node pool holds
objects and children by u32 index, with spans into a second byte pool.
Parent links allow iterative walks. The parser checks required and unknown
fields, duplicate keys, escaped surrogate pairs, enums and unsigned ranges.
Each public builder accepts the current tree as JSON, changes it in K and
publishes a new tree. Repeated serialization is a cost of the Rust adapter.

A request pass establishes read order before the host supplies completions.
The second pass verifies paths and revisions and checks overlapping edits,
UTF-8 boundaries and insertions. It writes plans only after every file
passes. Failure vectors include the ordered errors and displayed host text.
Unreadable data, stale input and insufficient space are separate results.
The original callback is synchronous and has no cancellation channel.

The shared K TOML reader decodes typed events in creation order.
K projects them into the catalog, validates IDs, severity, classes and
metadata, walks the inventory through LIST and READ requests, sorts the
returned trees and generates declarations. The integration build reads
its supplied TOML file. Other K calls use the checked-in table and schema.
The original build script has no asynchronous cancellation facility.
Missing tree roots become empty listings. Invalid replies, missing inputs
and mismatched names are refused. The TOML reader gives an error offset,
but omits the parser's detailed reason, span end and serde field path.
Several build failures consequently have a generic error message.

The adapter keeps Rust data declarations and derived Serde traits for
transport. K validates JSON separately. The four fixture source files
contain only doc comments and are replayed as archive bytes. Shared
snapshot 004 supplies SHA-256, UTF-8, radix and number operations.
The TOML reader is copied unchanged from base/toml at e1c90be60.
Local helpers implement lossy decoding, JSON, trim, storage and formatting.
No Exact3 workspace dependency was reimplemented.

## Evidence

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

Compiler 378c10b8 approved 1,182 of 2,386 sites on both targets with
1,204 residual. The Rust compiler was 1.100.1. The integration adapter
passed the original 16 tests plus four exact-op tests. All 27 named
mutations triggered assertion failures. The final joined replay includes
216 vectors and 32 K tests. All 248 passed on native optimization,
ASan/UBSan, Pilot and WebAssembly. The final Wasm replay approved
1,662 of 2,893 sites with 1,231 residual. The build row remains partial at rung 2
because the failure text has incomplete coverage.

The per-file Kmutate searches in `oracle/faults.tsv` used the Wasm
replay on fresh copies. Of 661 seeds, 470 were refused immediately,
six timed out, and 185 survived. Follow-up tests covered short buffers,
malformed JSON, directory replies, bad archives, unknown IDs, packed
edits and generated source text. Rechecking matching token positions
refused 173 of the survivors. Eleven were equivalent. One timed out
on the new invalid UTF-8 test because removing the width-zero return
stalls the trim loop. The other six timeouts affect traversal loops.
No timeout counts as a refusal. See `mutation-survivors.tsv` for
equivalence reasoning.

## Authoring

The complete catalogue and one record share pool storage. Rewinding the
record region after each explanation keeps intermediate memory bounded.
Fixed test buffers add stack pressure, so the Wasm replay reserves 2 MiB.
The fixed join keeps private record types and boolean fields in the same
compilation unit as their users. The shared parser and digest use
separate names. The join rejects duplicate top-level declarations.
On this SDK the native build uses Apple's linker. The Wasm build uses LLVM 21.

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
