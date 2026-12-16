# Responses to the independent layout text audits

## December 16 review of 31a620780c

The audit confirmed both partial source rows and the four replayed
line-record tests at rung 3. It found no wrong result under the
review rules and rejected M1 through M8. The changes below address
the observations and a separate failure on a long borrowed string.

### O1. A conditional Rust answer could escape detection

I installed the stock accepts_glyph body only for Some(previous) in
a disposable copy. The old check accepted it and reported 73 rejected
substitutions. [dispatch.rs](oracle/dispatch.rs) now runs four scenarios.
They cover None, an equal cluster and both order violations, even and
odd levels, UTF-8 lengths from one to four bytes, different font and
metric bits, and different records and credits. Fixed defaults have
no input. The original, short and paged calls have separate trace
checks. Reinstalling the same bypass now fails on glyph@1 through
glyph@3 and paged_glyph@1 through paged_glyph@3.

[The driver](oracle/adapter/integrate.py) compares the ordered results
of both executables and checks that every scenario contains every
entry. Each observation must lose its trace on substitution with the
stock result. In a separate process a changed K reply must change that
operation's result or produce a panic after the injection. The sample
covers 80 entries in four scenarios, 320 substitutions and 320
perturbations. This is finite input coverage.

### O2. NaN payload in the folded example

[The runtime comparison](oracle/runtime_metrics.rs) reads its seed and
count from arguments and passes the em bits through black_box. It
compares 0x7fc12345 and 1,000,000 xorshift inputs, 3,870 of them NaNs.
Both binaries emit the input and all seven f32 fields in little-endian
order. The 32,000,032 bytes agree exactly. Every adapted call must
return from K metrics, while every stock trace must be empty. Only
the separate arithmetic check on foldable literals in generated.rs
allows NaNs to agree by class. Raw copies and signed zeros retain
bit equality.

### O3. Panic diagnostics and precedence

[The refusal test](oracle/refusals.rs) first passed on stock and
failed on the overlay with `invalid shaping bounds` for byte 2 of
`aé`. [The K checks](oracle/span.lsrk) now decide containment before
the target slice. For a rejected target the adapter requests Rust's
slice diagnostic from the original str. For a rejected context it
reports the original assertion. The test compares the panic payload
on seven invalid requests, including simultaneous errors and
usize::MAX. The existing test keeps the distinction between validation
and a direct shape with a context endpoint inside a scalar.

### Physical string lengths

The adapter no longer narrows a paragraph length through index().
The retained K owner loads and copies scalar-aligned pages and carries
the digest into the next owner. The stable String view, comparison,
fallback and fallback windows use bounded loans or u64 extents.
[The page operations](oracle/paged.lsrk) select the next part of the
target, check endpoint samples and restore absolute cluster offsets.
Only emitted clusters need to fit u32 on direct shape.

A new 64-bit test borrowed a 4,294,967,303-byte string. After the
fallback repair, stock passed and the overlay still raised
`OverflowTrap` on request validation. With paged validation and shape,
both pass, including the cluster at u32::MAX, the next cluster's panic,
and an empty target beyond that limit. [large.rs](oracle/large.rs)
checks multi-page retained strings in both directions. The largest
retained test is 430 MB. A retained 4 GiB allocation was not tested.

### O4. Clean checkout, missing Wasm linker and interrupted Cargo run

I ran the checks on Linux x86-64 from a git archive of e1db00ae55
with a new Cargo target and no lane variables required by the gate.
The reviewer ran out of disk during the stock build on Darwin. The
Linux run rebuilt the native and Wasm artifacts and passed the
release-link test on both stock and overlay. Each passed all 115
exact-layout tests including the four line-record cases, all 12
exact-text-typeset tests and eight additional tests. Both passed
14 window and two page cases and emitted 430,000,002 Debug bytes.
The adapted release executable and Node on the new Wasm module
matched all 498 vectors. macOS remains untested here.

### Snapshot and evidence

The vendored UTF-8 file already matched snapshot 007 byte for byte.
The check verifies this before building. [evidence.json](evidence.json)
now reports the extra shared line-hold test and seven new local tests,
606 in the main replay. There are also ten owner tests, one dispatch
test and one graph test on all three arms. It includes the newly
computed native and Wasm Lean totals, source digests, mutation report
hash and runtime metric counts.

### Mutation follow-up

Three changed implementations received new bounded searches. Wasm
refused 115 of 118 changes. The two owner survivors at lines 52 and
54 now fail on a stale hold and a missing leaf respectively. The
span survivor at line 18 now fails a negative precondition test
with a two-word output and empty text. The main gate replays all
three changes and their controls. See [the search records](oracle/sweeps.json)
and [research.md](research.md) for provenance. The auditor's eight
mutations all failed existing tests and required no new exception.

## Confirmed review, December 15

The December 15 report confirmed two partial sources and one replayed
test file, all at rung 3. Those classifications remain unchanged.

### G1. Discarding the K answer

The release and debug adapters consume K results. The debug probe
now tests that dependency directly. For every named operation,
[dispatch.rs](oracle/dispatch.rs) compares stock and adapted results
and records a successful return in the generated binding. The gate
also starts a separate process for each operation. In that run,
[perturb.py](oracle/perturb.py) changes one successful return value
or output buffer inside the binding. The probe must observe the
changed value or catch a panic after the injection finished. A failed
injection, unchanged answer, crash or earlier difference fails the check.
These faults include the generated persistent-owner methods.

The stock substitution control covers Q1a. I also reinstalled the
original accepts_glyph body with the audit's extra call to accepted.
The new guard rejected Q1b with
`AssertionError: ('discarded K answer', 'glyph')`. Counts and names
are in evidence.json under rung3.suites.routes. The probes cover the
listed operations on specific inputs. They do not prove every branch
of a general Rust implementation calls K.

### G2. The last ShapeInput endpoint

The K test `test_la_text_context_order` keeps the first three endpoints
equal. It compares 0xffffffff with 0x100000000 in both orders, then
compares equal endpoints. The Wasm witness substitutes exactly N3,
changing the four iterations in la_shape_range_cmp to three. The native
context_cmp probe changes only context.end. The other sampled shaping
survivors now have K tests for each direction of context containment,
exact output capacities and the final byte of a complete UTF-8 loan.

### G3. Debug and shaped output sizes

I committed the 430,000,000-byte case before the fix. Stock wrote
430,000,002 bytes. The old release overlay aborted at shaper.rs:315
with `index exceeds K range`. [large.rs](oracle/large.rs) now checks
the quotes, length and entire body with both release libraries.
The K formatter selects complete UTF-8 windows with one lookahead
byte. It emits the opening and closing quotes only once. The bridge
uses at most 163,842 bytes of scratch output.

The same window selector bounds deterministic shaping in either
direction. K emits absolute clusters and the remaining range. Run
validation carries the previous cluster from K across each window
to catch inversions at the boundary. The 14 smaller cases split supplementary characters,
escapes and combining marks, check both flag arrays and swap adjacent
clusters at the validation boundary. Paragraph comparison borrows the
two inputs separately. I did not allocate an 858 MB shaped run or
exercise physical stores above 4 Gi units.

### G4. Snapshot and evidence

The vendored text.lsrk and snapshot 007 have identical bytes. The
stale-base list outside this checkout still named 001 during review.
The check compares the actual bytes and rejects any mismatch. The
current evidence regenerates the joined digest, both Lean reports
and reference comparisons with the compiler named in the file.

## Further work on the two partial sources

The native overlay now keeps the line blocks and both index trees
in K arenas. K grows them, assigns view slots and owns their reuse.
The Rust HashMap is gone. K also retains the paragraph bytes and
rolling hash across calls. The stable Rust view is populated at
construction and extended from K on append. Separate K tests cover arena
growth, lookup, release, byte copies, overflow and hash continuity.
The native refusal driver also checks detachment and a four-byte
scalar across the paragraph import boundary.

## Earlier macOS and Linux reviews

The remaining F labels refer to the earlier macOS and Linux reports.

## Both F1, macOS F3 and Linux F4 • native ranges

I ran [wide.rs](oracle/wide.rs) against stock Rust and the prior overlay
before applying the repairs. At 2^32 the prior overlay returned false
for the two single wide bounds and for both bounds in RTL with previous
cluster zero. Rust returned true. The old overlay also panicked for
ordering, request reconstruction, four packed hash paths, glyph equality
and hashing, lookup and a capacity reservation. The stock answers are
in [wide.txt](oracle/wide.txt). The check now runs the same driver against
each library. It includes the adjacent values and usize::MAX.

Glyph acceptance takes full-width target bounds and ignores context.
Validation of the whole request remains separate. ShapeInput compares
bounds before other metadata. Native capacity hints travel as u64.
Wide packed lines carry a parallel upper word plane through validation,
FNV hashing, equality and cursor advancement. The private K wide test
also forces a hash collision and checks a truncated plane. The old
overlay-only assertion expecting a panic on a valid range was removed.
The same refusal and recovery tests now run against both libraries.

## Both F2 • skipping K

The [dispatch driver](oracle/dispatch.rs) measures calls between entry
and return, before formatting any result. Only the generated bindings
set the per-export and per-operation bits, after successful native K
status. The stock binary links the same measurement code. It must
return identical answers without setting any of the bits. The gate
requires the expected bit for every adapted observation and substitutes
each unmodified Rust observation in turn to verify rejection. Removing
the shaper installer or both installers therefore loses required hits
even when all output vectors still match. This covers the measured
operations. It cannot prove the absence of arbitrary additional Rust
computations elsewhere.

## macOS F4 • clean-checkout portability

Cargo JSON supplies the library paths. Bare rustc gets libraries
compiled with CARGO_PROFILE_RELEASE_LTO=false. The original Cargo
suites retain the workspace release-link behavior. The Python replay
checks tuple length before using ordinary zip, which works on 3.9.
The gate reads K_PIN and rustc at run time. The reviewer's unrelated
macOS SDK linker failure and sanitizer hang require a working macOS
toolchain to retest. Neither check is skipped by this group.

## macOS F5 and Linux F3 • cache and glyph hashing

The cache keeps a K descriptor across callbacks. The K operations
query presence, commit initialization, gate access to a projected
borrow and clear the slot on close. Rust holds the object and uses one
checked downcast for each projection. The TypeId registry is gone. The
provider can project a different object per call. The cache counter
test checks callback ordering and mismatch handling. A constructor
that unwinds leaves the descriptor empty.

K builds a single glyph stream for FNV and the generic Hasher bridge.
It supplies the ordered write tags, array prefix, words, wide range
and signed position. Rust forwards the writes to the caller's Hasher.
The private stream test checks the tags and short destinations. Both
wide and dispatch probes compare a real Rust hasher result.

## Linux F5 and macOS mutation G • independent mutations

The borrow test creates a live ID, sets its hold count to 2^32 and
releases once. It checks high and low words and ID liveness. The
[changed paths](oracle/witnesses.tsv) include both M3 and M10 and the
swapped coordinates in G. The gate first checks the original
behavior, then runs the altered call path in fresh Wasm memory. See
[research.md](research.md) for the additional six-file search and
[mutation-survivors.tsv](mutation-survivors.tsv) for equivalences.

## Linux F6 and both snapshot findings • generated data

The check builds oracle/debug.rs with the pinned Rust compiler and
compares its full scalar transition table with the first two lines of
debug.lsrk. The updated text helper matches base snapshot 007.
The check compares each vendored K file with the newest snapshot.
Neither regeneration nor the Rust tree is needed to build K.
The seeded direct differential in oracle/generated.rs exercises valid
and malformed UTF-8, short buffers, shaping, line hashes and refusals.

## Linux F7 and macOS growth probes • allocation

A push emits only a UTF-8 suffix and rolling hash. A shared paragraph
copies once on detachment. Shaping reserves output for the target.
The shared directory caches a contiguous prefix and uses a min-heap
on a fragmented scan. The push and small-run test exercises 20,000
appends, detachment and 300 one-byte runs in a MiB paragraph.

The line allocator appends without a block scan while space remains.
Freeing the tail rewinds the high-water mark. Under pressure it merges
adjacent holes, including the free tail, and splits reusable remainders.
The retained owner grows its arena on demand. The fragmentation test fits
a 36-word offer after freeing two 26-word blocks in 60 words. The split
test holds a third live block across reuse. Fragmented scans still cost
linear time, and separate holes around live blocks can require growth.

## December 16 follow-up

The owner now releases packed storage and decides when to retire
typed records or leave them with external readers. It never schedules
another graph release for the packed copy. The dispatch checks include
four equality implementations and the K credit calculation. The
validation entry takes all four native endpoints and carries cluster
order between loans. Ordering uses a single K call for both the
endpoint comparison and the tie break.

An intermediate overlay missed the accepts_glyph substitution. The
dispatch control rejected it with `AssertionError: ['glyph']`.
Restoring that route fixed the failure. Bitwise generation also found
the native font-size mismatch `0x7fc00000 != 0x7fc12345`. K now
transports payloads through the integer representation and preserves
the stock multiplication result for signaling NaNs.

## Remaining scope

The shared layout records and physical loans still have u32 lengths.
Line storage must fit the arena. Paragraphs can span many arenas.
The generated owner binding limits individual native slice arguments
to i32::MAX elements. Paragraph import and export use smaller chunks.
The adapter supplies each packed line offer as one argument. Rust
retains Rc and Weak views, typed Vec and String values,
checked downcasts, external provider and generic trait
callbacks, derived value traits and graph retirement. The generated
owner cannot lend a Rust reference that outlives a call. A named K
function parameter cannot invoke an arbitrary captured Rust closure.
Both source rows remain partial.
