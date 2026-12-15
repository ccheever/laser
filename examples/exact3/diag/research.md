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

The K table reader checks the budget, id syntax, uniqueness, class, severity,
layer, title and rule. K orders fixture paths and checks the inventory.
The host enumerates directories and reads files. The bridge translates K
results into Rust ids and static entries. Build failure reporting still lacks
the Rust TOML parser's arbitrary syntax diagnostics and source excerpts.
The entire input language of the upstream toml crate is outside this profile.
The stock Rust data declarations and trait derives remain at the adapter
boundary. A direct serde_json call by a Rust consumer still uses those traits.
The four Rust fixture paths contain only doc comments. They stay data, with
their bytes passed through the same K archive checks as every other input.

Local helpers include UTF-8 validation and lossy decoding, whitespace trimming,
pool storage, JSON and TOML token handling, formatting and a K translation of
std/sha256.lsr. No numbered base snapshot was available and no Exact3 crate
was needed. The catalog and schema remain pinned inputs.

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

The final dc92ac9b run replayed 208 vectors plus two K checks on native
optimized, sanitizer, Pilot and Wasm builds. Each of 27 mutations failed
at least one assertion. The adapter passed all 16 crate and four exact-op
tests. Lean approved 614/1457 sites with 843 residual on each portable
target. The Wasm replay build approved 831/1674 with 843 residual.
The build script stays at rung 2 because the host still drives traversal
and declaration writing. Test files retain their Rust oracle role.

## Authoring

The complete catalogue and one record share pool storage. Rewinding the
record region after each explanation keeps intermediate memory bounded.
Fixed test buffers add stack pressure, so the Wasm replay reserves 2 MiB.
The public integer record imports at dc92ac9b leave the private mutable
state, boolean flags and record-valued calls across modules unresolved.
The fixed alphabetical join keeps every declaration in types.lsrk.
On this SDK the native build uses Apple's linker. The Wasm build uses LLVM 21.

## Single timing run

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
