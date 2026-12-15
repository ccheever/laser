# Layout text study

The first slice takes the six lines passed to the encoding closure in
line_records.rs and twelve seeded rectangles. Bounds uses raw coordinates
and allocates no heap. Replacing used width with height fails all three
arms. This establishes no claim about line encoding or interned storage.
The oracle needs rustc from the Rust checkout and every rlib directory
reported by Cargo. The gate records rustc from the reference workspace.

## Shaping

K owns the paragraph allocation directory, slot reuse and byte storage within
a loan, construction, validation, size tags, scalar hashes, request comparison,
deterministic shaping and fallback. Snapshot 006 text.lsrk is unchanged.
The session provides memory. A full or fragmented loan can refuse and the
caller can grow it before retry. Provider dispatch uses explicit actions.
K writes Debug quoting to a caller-provided slice. User-defined shapers are
external. Native-only record imports cannot carry the nested shared records
or satisfy the standalone Wasm build, so both targets use the lead join.

[Raw pairs](oracle/bench.txt) show construction and destruction of a 352-byte
paragraph 10,000 times including backing allocation, after one warm-up pair.
Rust from &str reserves 352 bytes plus Rc and String metadata. K receives
352 zeroed bytes and uses three u32 directory words plus local temporaries.
Both paths check the same accumulated hash. The Rust control repeats the
Rust side after each pair. The medians were 23.06 ms Rust, 28.75 ms K and 24.22 ms Rust control.
K pays for UTF-8 validation, zero fill and the binding. No attribution
or adoption claim follows from seven pairs on a shared machine.

## Immutable lines

The hash uses the lead's FNV initial state and explicit little-endian writes
including 64-bit lengths. Omitting the two-element array length initially
failed 62 line checks. The captured hash of an empty line is
13698897433642230924. The Rust vectors now check each intermediate digest
and remaining part count as well as equality at publication. Inserting a
new vector moved one numeric mutation witness to an insensitive case.
The 255-part mutation now has a named two-poll witness at 512 glyphs.

A pair of compressed radix indexes replaces Pages and BTreeSet. It uses
the split-bit search from examples/directory.lsrk. The monotonic IDs and
prepare-before-publish rule follow examples/layout_graph.lsrk. Each path
tests at most 96 bits. Six-word nodes can be recycled independently of IDs.
One offered block occupies seven metadata words and a variable payload.
The header occupies 19 words and glyph, text and atomic rows take 10, 6
and 8. A native range with nonzero high bits doubles the affected
record, storing high words at the same offsets in the second plane.
The append path uses the high-water mark. At capacity, K merges free
neighbors, splits usable remainders and reclaims the tail. It prepares
the input outside the charged loop. Interleaved live blocks still
limit the largest available region.

The joined graph check uses the actual graph producer including refused
publication, a retained ID zero, the Space and Lines requests in order,
then nine value drops and one exhausted iterator check. The first Wasm driver had room for two large
offers but kept three. The third refused as designed. Its storage now
holds all three. No assertion was removed.

## Runtime integration

The stock exact-layout and exact-text-typeset debug suites pass on the
reference and adapter, including ignored tests. The release vector driver
also matches. The scratch workspace preserves test text. The adapter lends
buffers and exposes Rc handles for Rust API callers. K owns lookup indexes,
reference decisions, budget accounting and immutable line contents in the
portable store. Rust mirrors typed Vec values for its separate graph, which
keeps its own Steps and reader lifetimes. ABI copies are outside the K
poll budget and add work to the adapter. The tests do not establish an
integrated latency bound or pay-by-use parity for a whole K application.

Paragraph Debug now escapes text in K using checked-in character visibility
transitions, reproducible by oracle/debug.rs. The visibility snapshot
belongs to the pinned Rust toolchain. The adapter still provides the
formatter, Rust references, callback objects and conversion to Rust-owned
strings. The extra stock exact-text engine suite had no Unicode 18 fixtures.
Four ignored tests failed when explicitly enabled. The output was
`set EXACT_UCD_DIR to the absolute path of the pinned Unicode 18.0.0 data directory`
and `test result: FAILED. 6 passed; 4 failed; 0 ignored` in unicode_conformance.
The typesetter dependent exercises actual shaping without those external files.

## Release accounting

The first graph test assumed the step dropping the last line also
observed exhaustion. Inspection of FragmentArena::release_queue and
steps_of showed the extra probe. The unmodified Rust oracle now drains
three eight-line and three nine-line lists. It measures zero and thirty
steps respectively. The queue checks the same terminal probe in K.
The cutoff and iterator progress have separate mutation witnesses.

## Evidence limits and authoring costs

A variable-length record has to travel with its backing slice. The
typed readers in lines.lsrk preserve the shared representation. Raw
payloads avoid a floating conversion on equality. Passing a whole block
through a helper for every word also makes Pilot copy it repeatedly.
The hash loops pass scalars to the FNV writer and one glyph value at
a time. The K table remains the only source of interning decisions.

No changes to the compiler were needed. The layout unit dependency is
the lead's vendored copy. The radix tree replaces the ordered set and
the session directory replaces Rc allocation for K callers. This group
needs neither libm nor a Rust hash table in production. The Rust bridge
keeps a map of views only to satisfy existing Rc return signatures.
External user implementations of Shaper and CollectShapes and the
contents of a cache table remain with their providers.

The Wasm driver checks the same 498 public input rows for scalar, glyph,
hash and poll outputs. Intermediate hash states, the queue trace, private
failure paths and graph integration have three-arm coverage. The native
Rust adapter additionally reproduces the complete public vector file.
The benchmark measures paragraph construction only. It gives no evidence
for integrated performance or for replacing shipping Rust.

## Independent audit corrections

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for each finding. Before
repair, the width driver caught false for three valid glyph checks
and panics for ranges and capacity hints. Stock Rust answered. The
new wide fixture checks 49 answers, including the values immediately
above and below 2^32. The K header loop compares both planes only
after the low header establishes equal sizes. A forced collision checks
that a difference in a high word survives even with identical low words.

I tried four scratch overlays with the real gate. Skipping the shaper
lost 42 required observations. Skipping lines lost 22. Restoring both
stock modules initially lost only 22 because Cargo reused the newer
shaper artifact when the source timestamp moved backwards. Touching
both modules after installation made Cargo rebuild and all 64 calls
were absent. The combined bypass with a single added width conversion
failed the wide fixture. The committed gate also compares the stock and
adapted traces one entry at a time. This complements the independent
fixed-vector and generated-value comparisons.

The debug driver checks context boundaries, a stale glyph cursor,
wrong hash, missing line ID, a cache mismatch, unwinding initialization
and append workloads. The cache uses opaque type tokens. K determines
whether a projected table matches before Rust obtains the typed borrow.
The counter in the callback detects a second projection. The glyph hash
probe records the actual Hasher writes and the final digest.

## Mutation search on the updated sources

The search used the kmutate default seed and 40 changes per local
implementation. It ran the vector and private Wasm checks in isolated
API copies. The published counts include only finished searches with
a passing unmodified control. I restarted interrupted debug and shaper
runs. An initial line test held a shared view across a mutation. I
ended that loan before rerunning both searches.

| File | Rejected by command | New test needed | Equivalent |
|---|---:|---:|---:|
| index.lsrk | 38 | 0 | 2 |
| paragraph.lsrk | 31 | 8 | 1 |
| shaper.lsrk | 36 | 4 | 0 |
| debug.lsrk | 40 | 0 | 0 |
| lines.lsrk | 36 | 4 | 0 |
| intern.lsrk | 33 | 7 | 0 |
| Total | 214 | 23 | 3 |

The command counts any nonzero exit, including compile errors. Its 214
include one confirmed Node timeout. Changing the Debug binary search
to include the upper bound can repeat the midpoint forever. The
mutated command took 39 seconds with a 30-second Node limit. kmutate
itself reported zero outer timeouts. Its suppressed output cannot
independently classify every exit. I reran that change and both slow index
mutants separately. The Debug change hit the Node timeout. Flipping
node!=0 at index line 63 caused a vector assertion. Changing the
range operator on line 86 to ..<= failed to compile with
`expected exclusive upper bound '..<'`.

The [changed paths](oracle/witnesses.tsv) replay all 23 distinguishable
survivors with fresh Wasm instances. They also cover both possible
equality operators on the inactive extension line, M3, M10, G and the
41 earlier regression witnesses. After adding the dense-prefix cache,
treating an exact fit as an extension would erase the hint. A further
witness now rejects that previously equivalent change. For three accessor preconditions the
original must return a contract violation and the mutant must actually
read the next record. Other paths require an original success followed
by a changed answer or a trap. The [equivalences](mutation-survivors.tsv)
include two from earlier searches. This is a sample of possible edits.

The paragraph allocator uses a cached contiguous end for sequential
allocations. Its fragmented path orders occupied slots in an Arena
min-heap, with O(S log S) worst-case work and O(S) temporary storage
for S slots. The adapter now appends a scalar suffix and uses the
target byte count for shape output. The scratch line store grows
geometrically to avoid copying on every append. Repeated isolated
holes can still require a scan or a larger loan.

## Boundaries for handoff

The integration experiment keeps the Rust-visible value types, Rc
views, graph steps, trait metadata and caller callbacks. Shared
LaRange values stay u32. Use la_line_native_index for wider sources.
No individual physical slice can exceed u32 elements. Constructing
large combined text, Debug or glyph buffers may reach that limit
before the original paragraph does. This rules out claiming complete
source ownership or unrestricted parity. The new width cases concern
indices, without requiring equally large initialized buffers.

## Final archive

The group check ran from a fresh archive of revision 421055b54 on
Linux-6.8.0-149-generic-x86_64-with-glibc2.39 with LANE_ROOT and KPORT unset, compiler
91ed8193 and rustc 1.100.1 (20ddd0171 2026-11-25). It used a fresh Cargo
target and checked that every API path and file digest remained
unchanged. The next build unset RUST_TREE as well. Native64 and
Wasm32 each had 1,235 of 2,298 Lean sites approved and
1,063 residual checks. Both release builds passed.

Optimized native, ASan/UBSan and Pilot each passed 571 text tests
and 1 graph handoff. The gate rejected 50 seeded changes and
69 targeted changes. Wasm and the adapted release executable
matched 498 stock vectors. Both Rust workspaces passed
115 layout tests, 12 typesetter tests and 5 additional
refusal and workload tests. The wide driver compared 49 outcomes
and the trace check rejected 64 stock-only substitutions.
The generated comparison covered 1,112,064 scalar values,
2,048 surrogates, 1,200,000 generated valid inputs and
1,200,000 malformed strings. See [evidence.json](evidence.json)
for both pins, commands, digests and per-entry results.
