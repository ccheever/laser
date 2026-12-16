# Responses to the independent layout text audits

## Confirmed review, December 15

The current AUDIT.md confirms two partial sources and one replayed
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
In particular, line storage and paragraph data must fit the arena.
The generated owner binding limits individual native slice arguments
to i32::MAX elements. Paragraph import and export use smaller chunks.
The adapter supplies each packed line offer as one argument. Rust
retains Rc and Weak views, typed Vec and String values,
checked downcasts, external provider and generic trait
callbacks, derived value traits and graph retirement. The generated
owner cannot lend a Rust reference that outlives a call. A named K
function parameter cannot invoke an arbitrary captured Rust closure.
Both source rows remain partial.
