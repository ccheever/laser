# Flow port study

## Single-line collapse

The stock recorder invokes the two functions of collapse_normal.rs
through a recording call. Each record carries input and output bytes
and the Cow variant. The first three-arm replay passed 185 input
records including the 31 test strings. An already-normalized input
takes one K call and no result allocation. With an empty destination
a dirty string first reports insufficient room. The adapter retries
with input length bytes and passes the produced prefix through
String::from_utf8. Allocation is a cost of preserving the Rust return
type. See the lane blocker for the escaping loan diagnostic.

The dependency order and seven-word item rows follow PLAN. The parent
supplies base 007, layout and core. The owner examples informed the
use of a private arena and explicit retirement. No example code was
copied. No host math is used.

The initial run on 3214567e passed 223 tests per arm and refused 65
directed mutations. The initial 21 pairs at db50b472b7 use four iterations of
271 strings per timed block. Median stock and K times were 445,333 and
1,570,250 ns clean, 559,959 and 13,510,708 ns dirty. Peak requested
bytes were zero clean and 6,274 dirty for both. The duplicate Rust
column controls for noise and the eager column allocates even for clean
strings. This measures the public Cow adapter, including retry, on a
shared host. It gives no evidence for replacing shipping Rust.

## Collecting items

The first integration of TeItemsOwner passed 81 engine tests, 3 balance
tests and 12 typeset tests. The owner stores bytes, item rows, the open
stack, signed atomic dimensions and UTF-16 offsets. A lookup after an
append reads the incrementally extended map. A rejected capacity for
a synthesized empty inline is detected before popping an open frame.
The new payload test passed on three arms including negative raw layout
units and retry at exact capacity. The adapter rebuilds a clone through
the owner and mirrors returned rows for Rust borrows and retirement.
It still holds the original layout types. A separate collector session
adds memory not measured by the single-line benchmark.

## Paragraph publication

TeSchedule holds work due across each pending poll. The item, scalar,
edge and lookahead phases consume it exactly once. In 406 paragraph
cases the new owner agreed on 42,272 cells and 373 yields per page
width. In 25 view cases it agreed on 1,219 cells and 30 yields.
It survived 11 cancellation points. Each successful finish seals a
shared slot and a source column for every cell. This adds temporary
memory until the Rust views take the result. The K layout writer now
supplies the text and hash to the adapter. The public ShapeParagraph
constructor recalculates the hash, which the adapter checks for equality.

## Public readers and copies

The shared K tables are visible while the owner is live. Once returned
to Rust, Flow still exposes public vectors. The adapter projects the
current keys of the sparse atomic and edge lists on demand. This keeps
the Rust view authoritative after an external edit, but it adds a linear
copy before the K binary search. The source and tag conversions and the
selection of optional columns now run through the same portable library
for copied cells. The new three-arm view replay passed eight tests.
The exact source-endpoint mutation previously survived the random sweep.
The added u32 boundary test detected it in all three builds.

## Adopting the published rows

The item collector and the paragraph owner use the shared records
directly. The adapter no longer collects a parallel list of references
for every paragraph. It resolves sparse payloads through the owner's
page and position queries. The descriptor reads the shared atomic
arena, including out-of-flow status. Every scalar, place and outside
predicate goes through the shared slot operations. The shared column
constructor requires ordered source endpoints. For a collapse across
different source runs, the local seal keeps the exact pair as a
TeCellColumn. The lead request is in NOTES.md.

For deferred item retirement, K appends a release record for each
complete 256-row page as the next page opens. An accepted handoff adds
the tail. The typed iterator keeps the K session alive while waiting
for layout, checks the current page ID, takes the page and acknowledges
its ID and length. The owner rejects stale, wrong-length and out-of-turn
acknowledgements. The cost is that the owner arenas can stay live until
the queue drains. The six traces include exactly 2,048 and 2,049 rows.
The cancellation tests check one layout drain per page plus the end
probe. Rust still destroys the live typed payloads.

## Adversarial checks

The paired executable runs the staged adapter alongside exact-text.
Its fixed seed composes whitespace modes, runs, tabs, breaks, bidi
controls, Unicode width transitions, atomic placements, empty input
and nested inline boxes. One million valid examples agreed on Cow
variant, item order and ranges, sampled UTF-16 offset, cell kinds,
sources, styles, byte lookup, edges and text. Each example also supplied
an invalid byte sequence. Rust UTF-8 validation rejected it, as did
normal collapse and the item reader walking successive runs. The Rust
str API cannot accept malformed bytes. The generator tests the raw K
boundary separately. This exercise covers a finite sample of short
paragraphs and periodic long inputs. It does not demonstrate the entire
usize domain, arbitrary depth or every possible allocation failure.

The first output fault run missed both empty-inline predicates. Adding
a plain, undecorated empty inline makes them observable. The control
runner now selects each of 31 portable entries and 28 session methods
in two fresh processes. One returns a wrong value before the call. The
other executes K, checks its status and substitutes a wrong value.
The unchanged control must pass. Each fault must be reached and a
comparison or adapter assertion must reject it. A separate trace check
removes each portable return in turn. The experiment does not compile
a separate replacement with the original Rust body for every entry.
No row is promoted on the strength of a call trace alone.

The latest seed-1 samples and replays are in oracle/sweeps. Preserve
the distinction between a rejected test, a failed build and an
interrupted or timed-out mutant. kmutate reports nonzero exits under
one heading. Its initial ten samples had 42 survivors. The new storage
and descriptor code changed three samples. In the current set, 39
survived initially. Nine are equivalent under the owner invariants in
mutation-survivors.tsv. The rest led to more tests. Replaying every
ambiguous operator position separately produced 40 nonzero results,
including a repeat of the stuck whitespace mutant. The earlier stopped
store mutant reached the 45-second wall limit on a separate retry.
The directed mutation checks require a complete three-arm report
with a failing test and no exhausted fuel.

## Updated baseline

The final single-line benchmark has 21 pairs for each of 271 clean
and 271 dirty strings. Each time covers four passes. The median clean
times in ns were 405,833 stock and 1,282,625 through K. Dirty times
were 576,083 and 9,497,792. Their stock repeat controls were 405,416
and 733,042. Both main paths requested zero extra bytes on clean input
and peaked at 6,274 on dirty input. The eager experiment requested 6,274
on both. The K path was slower. The shared machine, duplicate reads on
retry and host UTF-8 conversion limit interpretation. These allocation
figures exclude item collection and paragraph arenas.
