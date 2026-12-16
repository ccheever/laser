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
deterministic shaping and fallback. Snapshot 007 text.lsrk is unchanged.
The session provides memory. A full or fragmented loan can refuse and the
caller can grow it before retry. Provider dispatch uses explicit actions.
K writes Debug quoting to a caller-provided slice. User-defined shapers are
external. Both targets use the lead join. Update 7 supports imported nested rows.
The shared layout graph still needs its common declaration order.

[Raw pairs](oracle/bench.txt) show construction and destruction of a 352-byte
paragraph 10,000 times including backing allocation, after one warm-up pair.
Rust from &str reserves 352 bytes plus Rc and String metadata. K receives
352 zeroed bytes and uses three u32 directory words plus local temporaries.
Both paths check the same accumulated hash. The Rust control repeats the
Rust side after each pair. The medians were 17.24 ms Rust, 17.17 ms K and 18.64 ms Rust control.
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
keeps a vector of optional views only to satisfy existing Rc return signatures.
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
and append workloads. Rust checks the projected borrow once and
supplies its availability to the K slot operation.
The counter in the callback detects a second projection. The glyph hash
probe records the actual Hasher writes and the final digest.

## Previous mutation search on compiler 91ed8193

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
for S slots. The native owner appends a scalar suffix to its arena and updates
the stable Rust string view. Repeated isolated holes between live line
records can still require a scan or a larger arena.

## Retained storage and large loans

The K owner uses the original index, line and intern functions with
whole Arena arguments. An Arena[u32] cannot be passed as a mutable
slice in this compiler. oracle/owner.py changes the parameter type
for the owned version, preserving the operations and leaving external
offer data as a slice. Both variants are built from checked-in K.
The Rust map and both Rust vectors previously backing the line index
and packed store are gone. Only K maps a public ID to a view slot.
The adapter retains typed Rc values because the stock trait returns
them and the unchanged graph drains them as Steps.

Paragraph identity wraps one owner session. The K owner retains UTF-8
and a digest. A stable String view costs a second payload, plus spare
capacity. Construction from a Rust String reuses that allocation for
the copy returned by K. Construction from a slice pays for this view
even if callers only read the hash. This removes deferred cache state.
A shared push detaches once. No reference into an arena escapes a call.

On the first run the old formatter aborted where Rust returned a
430,000,002-byte result. The fixed path streams whole scalars, limiting
the formatter buffer to 16,384 times ten plus two bytes. Shaping
uses at most 81,925 output words and 32,768 flag bytes per call in
addition to the Rust result. The output window is independent of
the original paragraph size. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
for test cases and the remaining physical limits.

## Mutation search after the confirmed review

The current compiler is 3214567e49a7c269f30b969994aa3e2fde1541a2.
I repeated the shaper search, included the new owner, and searched both
changed ABI files separately. The five unchanged production files keep
their previous results from 91ed8193ec878057442a32463ff2c33e4a7b57be.
The following table replaces the previous shaper sample in the aggregate.

| File | Rejected by command | New test needed | Equivalent |
|---|---:|---:|---:|
| Unchanged five | 178 | 19 | 3 |
| shaper.lsrk | 37 | 3 | 0 |
| oracle/owner.lsrk | 30 | 9 | 1 |
| oracle/shape_abi.lsrk | 25 | 13 | 2 |
| oracle/line_abi.lsrk | 22 | 18 | 0 |
| Total | 292 | 62 | 6 |

These are command exits on 360 sampled changes. Two of the owner's
nonzero exits were nontermination. Replacing the complete push guard
with false removed the only operation advancing a growth loop.
I stopped the two spinning mutant processes at lines 24 and 35 after
observing each changed body. The command durations were 47 and 97
seconds. kmutate reported zero outer timeouts. Future owner searches
set a 30-second native execution timeout. The original owner passed
on all three arms. The other searches use the vector and private Wasm
checks, including the Node timeout described earlier.

The gate replays individual changed paths on Wasm. Both positions
of the copy bound and all three context comparisons are covered.
Private owner tests check high-water marks and reuse of a hole.
A budget of one byte forces allocation refusal without exhausting
the host. Synthetic offsets exercise the addition guards without a
multi-gigabyte allocation. The physical formatter case still allocates
the entire 430 MB input and verifies the entire Rust result.
The equivalence file includes two older results outside this sample.

## December 15 archive

I ran the group gate on Linux x86-64 from a source archive of
aad4b55c1c, with KPORT and LANE_ROOT unset. The earlier clean build
of 18112a636c started with a fresh target. The last run reused its
Cargo cache. Neither run changed any API source bytes or paths.
Both ran the build again with RUST_TREE unset. The compiler pin was
3214567e49a7c269f30b969994aa3e2fde1541a2 with
rustc 1.100.1 (20ddd0171 2026-11-25). The portable library had 1,297 of
2,397 sites approved and 1,100 residual checks on each of
native64 and wasm32. The native owner is a separate release build.

Optimized native, ASan/UBSan and Pilot each passed 584 text tests,
5 retained-owner tests and 1 graph handoff. The check rejected
50 seeds, 108 Wasm path changes and 10 owner changes.
Wasm and the adapted release executable matched 498 stock vectors.
Each Rust workspace passed 115 layout tests, 12 typesetter tests
and 6 refusal and workload tests. Both release libraries passed
14 window cases and wrote 430,000,002 Debug bytes in the large case.
The wide driver compared 49 outcomes. The dispatch check rejected
68 Rust-only substitutions and 68 changed K returns.
The generated comparison covered 1,112,064 scalar values,
2,048 surrogates, 1,200,000 valid cases and
1,200,000 malformed strings. See [evidence.json](evidence.json)
for both pins, commands, digests and per-entry results.

## December 16 ownership review

The full clean-archive baseline at 81acaeefc8 passed with the same
evidence as the December 15 run on 3214567e. The standalone build
and benchmark also passed. All subsequent tests use that compiler.
The lead's shared declarations and source order were unchanged.

For lines, a single K owner call now handles cancellation, holds,
outstanding readers, unlinking and reclaiming the packed block. The
typed graph drains the original values once. Previously the adapter
also looped over the separate packed representation. K calculates
the remaining native hash budget and compares canonical record words,
including upper endpoint halves. Rust no longer retains a registry
of TypeIds. The caller's opaque projection can change on each borrow.
Rust checks the actual downcast and invokes the selected FnOnce.

For shaping, K compares both full-width range keys and all remaining
fields, and commits the last cluster of each accepted run window.
A rejected window leaves the cursor unchanged. The adapter supplies
nonoverlapping chunks. The borrowed string view uses an eager copy,
reusing an owned input allocation. The retained owner still cannot
return a borrowed slice. Minimal failing sources for these two open
interfaces are in repro/. Both source rows remain partial at rung 3.

The native generator now compares float bits even for NaNs. It found
the size query returning 0x7fc00000 for 0x7fc12345. The K ABI uses
the original payload for size, fallback and glyph copies. It sets
the quiet bit on NaN metric products to match this Rust target.
This behavior is measured on Linux x86-64. The generator also checks
both paragraph constructors, changes each glyph component independently,
compares equality and unused hash credit, and varies each position of
the ordering key, including endpoints above u32 and shared paragraphs.


## Mutation sample before the shared service merge

Only the three changed K implementations were swept again on
3214567e49a7c269f30b969994aa3e2fde1541a2. Each unmodified control
passed first. The five earlier files from 91ed8193 and two unchanged
files from 3214567e keep the samples described above. The three
new searches had zero outer timeouts.

| Implementation | Command rejected | Follow-up test | Equivalent |
|---|---:|---:|---:|
| index, paragraph, debug, lines, intern | 178 | 19 | 3 |
| shaper.lsrk | 37 | 3 | 0 |
| oracle/line_abi.lsrk | 22 | 18 | 0 |
| oracle/owner.lsrk | 37 | 2 | 1 |
| oracle/adapter_ops.lsrk | 35 | 4 | 1 |
| oracle/shape_abi.lsrk | 39 | 0 | 1 |
| Total | 348 | 46 | 6 |

The 120 new changes yielded 111 command rejections. An overflowing
payload reservation and a zero-block cancellation needed two new
owner witnesses. Four weakened preconditions now have negative tests
that require a contract error on the original and a successful return
on the mutated path. Both conjunctions on line 34 are tested separately.
The other three accepted edits either close a zero lease, change a flag
ignored for both ordering tags, or fall through to the same poll_text
result. [The equivalence ledger](mutation-survivors.tsv) retains four
historical entries outside this 400-change sample. Nonzero command
statuses include build failures and time limits as detailed above.

## Verified archive 2a6a74b9c5

I ran the full check, the standalone build without RUST_TREE and
the paired benchmark from a Linux x86-64 archive with LANE_ROOT
and KPORT unset, reusing the Cargo target. The API source tree had
identical file names and bytes after all three runs. The pins were
K 3214567e49a7c269f30b969994aa3e2fde1541a2 and
Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, with
rustc 1.100.1 (20ddd0171 2026-11-25). The portable library had
1,332 of 2,446 approved and 1,114 residual checks on native64 and
1,332 of 2,446 approved and 1,114 residual checks on wasm32.
The native owner is built separately.

Optimized native, ASan/UBSan and Pilot each passed 589 text tests,
six owner tests and one graph test. The negative checks caught 50
seeded changes, 112 Wasm path changes and 12 owner changes. Wasm and
the adapted release executable matched 498 stock vectors. The generator
checked 1,112,064 scalars, 2,048 surrogates, 1,200,000 mixed valid
inputs, 1,200,000 malformed strings, 1,200,000 ordering comparisons
and 30 focused float cases.

Stock and adapted Rust each passed 115 exact-layout tests, 12
exact-text-typeset tests and six refusal and workload tests. Each
release build passed 14 window cases and produced 430,000,002 Debug
bytes. The dispatch check compared 49 wide cases and detected 72
Rust substitutions and 72 altered K answers. See evidence.json for
the commands and digests.

## Shared services from aa4e82d684

The runtime entry and native owner use the lead's exchange definitions.
The posting sibling imports exactly that module. The portable core
uses oracle/run.py's join so the lead controls the layout-unit provider.
Private line services are included from their published files. The
owner passes whole arenas to line_holds using the same parameter
specialization as the existing index and interner. No group declaration
replaces a published type.

The cache owner keeps installation and projected kind across calls.
Construction commits after the opaque host constructor returns. K uses
the published initializer, visitor and close operations and the same
descriptor in the portable and retained builds. The host still checks
each mutable Any projection. The typed glyph writer records the length,
24 bytes, two native endpoints and signed coordinates for the caller's
Hasher. K moves holds on poll, checks liveness on read, shares on
retain and brackets unlink with a view for outside readers. This
removes the previous manual lease check at owner line 94. Its old
equivalence applies only to the 2a6a74b9c5 archive.

The named shaper and collector handle a synchronous window. A posting
owns an input reference until release returns 2. K obtains the row ID
from the acknowledged batch, checks the returned run, publishes its
font, count and cursor and releases the paragraph hold. The caller
lends output pages and converts the words and flags to the stock boxed
return value. The digest is computed once per valid request and carried
between windows. Direct shape also accepts inputs the posting protocol
excludes. That path uses the original K operation for nonfinite
advances, invalid font sizes and invalid context boundaries.
The generated Rust comparisons use both paths and check the full
reply against the independent Rust run. The dispatch faults alter a
returned glyph on both paths.

The first Wasm probe failed with `Wasm arena loans between modules
exclude custom shims and linker arguments`. Removing the custom stack
from all tests then exceeded the 65,536-byte frame limit for collision
(320,096 bytes), cross-arena (146,272 bytes) and large hash cases.
The two Wasm harnesses retain all public vectors. Private cases use
the appropriate stack for each module. A draft RTL window test expected
the code point for e from a fixture ending in z. Correcting the fixture
to abcde fixed the test. The complete native suite still runs together.

### Mutation sample at ac62f70e11

Only owner.lsrk, line_abi.lsrk and delivery.lsrk in oracle changed
implementation in this pass. Each control passed and each sweep ran
40 changes on 3214567e49a7c269f30b969994aa3e2fde1541a2 with zero
outer timeouts. Other implementation samples retain their original
pins. The five 91ed8193 files are index, paragraph, debug, lines
and intern. The earlier tables give the full pins and qualifications.

| Implementation | Command rejected | Follow-up test | Equivalent |
|---|---:|---:|---:|
| Unchanged five on 91ed8193 | 178 | 19 | 3 |
| shaper.lsrk on 3214567e | 37 | 3 | 0 |
| oracle/adapter_ops.lsrk on 3214567e | 35 | 4 | 1 |
| oracle/shape_abi.lsrk on 3214567e | 39 | 0 | 1 |
| oracle/owner.lsrk | 38 | 2 | 0 |
| oracle/line_abi.lsrk | 38 | 2 | 0 |
| oracle/delivery.lsrk | 34 | 5 | 1 |
| Total | 399 | 35 | 6 |

The 120 new changes gave 110 nonzero command exits. New witnesses
cover early arena binding, stale view lookup, cache handle and type,
invalid shape replies, exact capacities, a failed continuation,
digest reuse and malformed UTF-8. Both >= occurrences on the capacity
line have independent witnesses. Removing the synchronous ready check
is equivalent because that specific collector always acknowledges
the freshly collected one-row batch. The sampled count treats that
line's single capacity change once. The equivalence ledger retains
four historical entries outside the current sample. The counts
include build failures and time limits from the earlier samples.

## Verified archive ac62f70e11

I ran the full check, the standalone build without RUST_TREE and
the paired benchmark from a Linux x86-64 archive with LANE_ROOT
and KPORT unset, reusing the Cargo target. The API source tree had
identical file names and bytes after all three runs. The pins were
K 3214567e49a7c269f30b969994aa3e2fde1541a2 and
Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, with
rustc 1.100.1 (20ddd0171 2026-11-25). The portable library had
1,494 of 2,686 approved and 1,192 residual checks on native64 and
1,494 of 2,686 approved and 1,192 residual checks on wasm32.
The native owner is built separately.

Optimized native, ASan/UBSan and Pilot each passed 598 text tests,
eight owner tests, one dispatch test and one graph test. The negative checks caught 50
seeded changes, 120 Wasm path changes and 14 owner changes. Wasm and
the adapted release executable matched 498 stock vectors. The generator
checked 1,112,064 scalars, 2,048 surrogates, 1,200,000 mixed valid
inputs, 1,200,000 malformed strings, 1,200,000 ordering comparisons
and 30 focused float cases.

Stock and adapted Rust each passed 115 exact-layout tests, 12
exact-text-typeset tests and six refusal and workload tests. Each
release build passed 14 window cases and produced 430,000,002 Debug
bytes. The dispatch check compared 49 wide cases and detected 73
Rust substitutions and 73 altered K answers. See evidence.json for
the commands and digests.

## December 16 independent review of 31a620780c

The initial scratch adapter returned the stock glyph predicate for
every Some(previous). All 73 old route checks accepted that bypass.
The first expanded check rejected it at glyph@1, glyph@2 and glyph@3.
With both short and paged calls in the final check, the missing list
also contained paged_glyph@1, paged_glyph@2 and paged_glyph@3.

On a target starting at byte 2 of aé the old overlay reported
`invalid shaping bounds`. Stock described the invalid boundary and
its scalar. The current context check runs before the target check,
so a bad context still wins when both fail. The test compares panic
payloads independently of file and line numbers. The 64-bit test
also covers a 4,294,967,303-byte borrowed string. Its first draft
assumed the wrong Debug spelling of TryFromIntError. After getting
the diagnostic from the pinned conversion, stock passed and the old
validation call failed with `OverflowTrap`. The bridge now samples
the endpoint bytes instead of borrowing the entire string in one
argument. The first installer draft lost a pair of quotation marks on
the poll_shape call and failed to compile. The corrected method loans
no bytes for the readiness action and passes the request to shape.

### Retained bytes and long native requests

The overlay previously had one growing Arena per paragraph and
narrowed its length to u32. It now retains a sequence of K sessions.
The active owner loads at most 1 MiB plus one lookahead byte and
returns a complete scalar prefix. The next owner resumes its digest.
Append can cross a page by up to three bytes before the next page
begins. A returned str must remain valid beyond the generated method
call, so an address-stable String view still duplicates retained
bytes. A 430 MB paragraph exercises hundreds of sessions. The wide
borrowed test uses demand-zero bytes where the OS provides them.
It does not measure a retained four-gigabyte paragraph.

The native request borrows the original source through all pages.
K takes the next whole-scalar page from the appropriate end and
checks absolute offsets before returning the glyphs. A page may
contain many 16 KiB shaping windows. Glyph validation on the long
path uses one K call per glyph. The page tests check both directions,
a split scalar, the two end conditions, order, finite values and
signed zero. Wide fallback returns relative extents and copies the
font bits. The shared job record still uses u32 spans.

### New mutation searches

All three controls passed on 3214567e49a7c269f30b969994aa3e2fde1541a2.
Each kmutate invocation used the default seed 1, two jobs and a
40-change cap. The fast stage compiled just the selected K fixtures
to Wasm. The full command ran the same fixtures through laser test
on changes that passed the fast stage. No search timed out.

| Implementation | Tried | Fast rejections | Follow-up detections |
|---|---:|---:|---:|
| [owner](oracle/sweeps/owner.tsv) | 40 | 38 | 2 |
| [span](oracle/sweeps/span.tsv) | 38 | 37 | 1 |
| [paged](oracle/sweeps/paged.tsv) | 40 | 40 | 0 |
| Total | 118 | 115 | 3 |

The retained owner now tests a live share, a stale share and a missing
leaf. The span witness checks the minimum destination size on empty
text, where no writes would otherwise check the buffer. The original
must refuse with contract status 4. The weaker precondition succeeds.
The gate rebuilds all three witnesses. None needed an equivalence.

The report hashes, original inputs and follow-up hashes are in
[the manifest](oracle/sweeps.json). After the searches, fast.py
gained the paged fixture and the owner tests and witness list grew.
These changes are listed separately to preserve provenance. The
older samples above keep their own compiler pins. No change to those
implementation files or public vectors warranted another search.
The main gate still executes the earlier witnesses on the current
code. It records any drift in the new searches independently of the
behavioral tests.

## Verified archive e1db00ae55

I used a git archive of the API and base trees on Linux x86-64 with
LANE_ROOT and KPORT unset and an initially empty Cargo target. The
pins were K 3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, with rustc 1.100.1
(20ddd0171 2026-11-25). Both native64 and wasm32 passed the release
build and Lean verification, with 1,514 approved sites of 2,719 and
1,205 residual on each. The native owner is built separately.
The gate checked snapshot 007 against the vendored file.

Optimized native, ASan/UBSan and Pilot each passed 606 text tests,
ten owner tests, one dispatch test and one graph test. The negative
checks caught 50 seeded changes, 121 Wasm path changes and 16 owner
changes. Both the new Wasm build and the adapted release executable
matched all 498 stock vectors. The generator checked 1,112,064
scalars, 2,048 surrogates, 1,200,000 mixed valid inputs, 1,200,000
malformed strings, 1,200,000 ordering comparisons and 30 focused
float cases.

The traced metrics comparison matched all seven fields bit for bit
on 1,000,000 random em inputs, including 3,870 NaNs, plus 0x7fc12345.
The route check compared 49 wide cases and detected 320 Rust
substitutions and 320 altered K answers in four scenarios.
Stock and overlay each passed 115 exact-layout tests, 12
exact-text-typeset tests and eight refusal and workload tests.
Both release builds passed 14 windows, two multi-page cases and
the 430,000,002-byte Debug output check. The checked-in evidence
lists the commands and hashes. The Linux result leaves Darwin
linking and runtime behavior unverified here.

The standalone build with RUST_TREE unset and the paired benchmark
both passed. File names and content digests under the archived API
were unchanged after all three runs. Median elapsed time across
seven samples of 10,000 constructions of a 352-byte UTF-8 paragraph
was 12.445 ms Rust, 12.074 ms K and 12.026 ms Rust control.
The checksums agree. The K slice benchmark uses 352 bytes and three
u32 directory words. Rust reserves 352 bytes plus Rc and String
metadata. These samples exclude the persistent owner, its stable
Rust view and the full overlay. The control spread and the shared
host preclude a speed claim.
