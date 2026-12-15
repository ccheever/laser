# Responses to the independent layout text audits

The labels below distinguish the macOS report (AUDIT.md) and the Linux
report (AUDIT-2.md). The rerun uses one set of production K files on
both targets. The scope remains two sources and the line-record tests.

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
query presence, commit initialization, compare type tokens and clear
the slot on close. Rust maps opaque TypeId values to tokens, owns the
object and checks the concrete borrow after K chooses a match. The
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
swapped coordinates in G. The gate first requires the original test
to pass, then runs the altered call path in fresh Wasm memory. See
[research.md](research.md) for the additional six-file search and
[mutation-survivors.tsv](mutation-survivors.tsv) for equivalences.

## Linux F6 and both snapshot findings • generated data

The check builds oracle/debug.rs with the pinned Rust compiler and
compares its full scalar transition table with the first two lines of
debug.lsrk. The updated text helper matches base snapshot 006.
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
The adapter grows its loan geometrically. The fragmentation test fits
a 36-word offer after freeing two 26-word blocks in 60 words. The split
test holds a third live block across reuse. Fragmented scans still cost
linear time, and separate holes around live blocks can require growth.

## Remaining scope

The shared layout records and physical loans still have u32 lengths.
Native indices can be wider than their backing data. A single physical
loan, expanded Debug destination or shaped output larger than the ABI
limit still requires chunking. Rust owns the API's Rc and Weak views,
String and Vec storage, type registry and checked borrows, generic
trait callbacks, derived Rust value traits and original graph retirement.
The source rows stay partial. The integration evidence applies to
the runtime paths exercised by the unmodified suites and probes.
