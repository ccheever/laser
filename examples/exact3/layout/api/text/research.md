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
deterministic shaping and fallback. Snapshot 002 text.lsrk is unchanged.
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
Rust side after each pair. The median was 9.74 ms Rust and 15.32 ms K.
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
and 8. The first-fit block allocator may retain slack and can refuse a
fragmented loan. It prepares the input outside the charged loop.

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

## Audit corrections

Compiler 378c10b8 rejected a graph call to
`la_constraint_space_normalize_for` that was missing from the test join.
Including lists resolved the call. The intermediate tree join supplied
base text a second time and Clang rejected the duplicate constant
`laser_rom_replay_BASE_PAIRS`. The current tree manifest omits that copy.
The graph test still checks the entire handoff.

The extra debug driver catches the same panics in the stock and adapted
workspaces. It checks that a shaper may slice a valid target even if the
wider context ends inside a scalar, while is_valid rejects that context.
It also checks an exhausted cursor, a stale glyph position, a wrong hash,
a type mismatch and a missing line ID. A previously redundant as_any_mut
probe called a provider twice. The adapter now hands K one downcast result
per callback. A counter on that callback checks the order. The overlay's
extra case exercises sizes wider than the store can address.

The mutation command builds a checked Wasm module in each copy. Node
replays the public vectors. Generated K tests compare intermediate hashes,
wire bytes and drain counts with those same vectors. Private cases probe
the directory, read loans, cache and service states. Exact hits in the
collision directory missed the search for an absent ID inside a run of
equal hashes. A new test checks all eight queries for a run of four even
IDs interleaved with four keys of another hash. Each lookup must return
the least qualifying ID or report exhaustion.

One search for debug-formatting mutations overlapped edits to the test
file. I discarded its results and ran all 40 again from a fixed copy.
Changing the binary search condition from `lo < hi` to `lo <= hi` makes
the equal-index case repeat forever when the midpoint exceeds the
scalar. I stopped that Node process after 182 seconds. The command
now enforces 180 seconds for Node. Although kmutate classifies the
nonzero exit as refused, the totals count that one as a timeout.
Four short-buffer changes required tests of the unpublished prefix.

Two more mutations, both at intern.lsrk line 183, bypassed discovery
of the next hash candidate and stopped consuming comparison credit.
Both reached the Node timeout. The final gate retains the production
checks and adds direct tests of dormant header words, the last atomic
word, and carry from the low to the high reference count word.

### Mutation search

The default seed was 1 and the limit was 40 per local source. Counts
exclude the discarded debug trial. Timeouts are separate from refusals.
The compiler installation advanced from 378c10b8 to 2f0700f0 during
the search. The final gate rebuilds the tests and the changed paths on
the compiler identified in evidence.json.

| File | Initially refused | Timed out | New test | Equivalent |
|---|---:|---:|---:|---:|
| index.lsrk | 29 | 0 | 9 | 2 |
| paragraph.lsrk | 25 | 0 | 13 | 2 |
| shaper.lsrk | 40 | 0 | 0 | 0 |
| debug.lsrk | 35 | 1 | 4 | 0 |
| lines.lsrk | 27 | 0 | 12 | 1 |
| intern.lsrk | 35 | 2 | 3 | 0 |
| Total | 191 | 3 | 41 | 5 |

The [changed paths](oracle/witnesses.tsv) include enough surrounding
source to disambiguate repeated operators on one line. The runner
compiles an independent copy of the affected call path per change,
then checks the original and changed functions in fresh Wasm instances.
The [five equivalent changes](mutation-survivors.tsv) have a reason
each. The search samples possible edits and gives no exhaustive proof.

## Final archive

The isolated check at dd7f5f132 ran under compiler 2f0700f0 and
rustc 1.100.1 (20ddd0171 2026-11-25). The archive of HEAD was extracted
under scratch. LANE_ROOT and KPORT were unset. Hashes of the API files
and their paths were identical before and after the full check. The
subsequent build also unset RUST_TREE. Native64 verification reported
1,131 of 2,089 sites approved and 958 residual. Wasm32 reported
1,131 of 2,089 sites approved and 958 residual. Release builds passed on both targets.

All 558 text tests and the graph transfer test passed on optimized
native, ASan/UBSan and Pilot. The suite rejected 50 original mutations
and 41 new changed paths. The original and adapted layout suites each
passed 115 tests, and the original and adapted typesetter suites each
passed 12. The refusal driver passed three shared cases and one extra
adapter-only case. This run used Linux x86-64. The macOS arm64 path
has not been exercised on this machine.
