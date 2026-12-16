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
the owner. The original implementation replayed non-text rows as
virtual insertions. That changed LF, CR, VT, FF, NEL and PS into LS.
The corrected owner accepts the original byte slice and preserves
the source range even when it is reversed. Rust supplies each row
and its byte slice. It keeps one typed projection for Rust borrows and deferred
retirement. The old paged Rust copy is gone. K stores TeFlowDetail
records for both edge variants and atomic alignment. Tags 0 through 7
are the non-length alignments. Tags 8 through 13 carry Auto, Px,
Percent, AuthoredPercent, Calc and Keyword in that order. Only the
opaque authored decimal needs a temporary Rust payload. Px and Percent
use u32 bit patterns. Across 2,078 generated alignment cases, the
item and atomic comparisons include both zero signs, both infinities,
noncanonical NaNs, a subnormal and 1,024 seeded words.

TeFlowWide is sparse and ordered by insertion. It retains full source
and style positions on a wide batch. The first overflowing run pauses
before mutation. The caller projects completed rows and evaluates the
native addition under its actual overflow settings. If it wraps, the
owner resumes with wrapping arithmetic. The separate overflow build
includes the stock items module verbatim. It compares 39 cases under
each of two opposing overflow-checks and debug-assertions settings,
including reuse and UTF-16 lookup after a caught panic.
A separate collector session adds memory outside the Cow benchmark.

## Paragraph publication

TeSchedule holds work due across each pending poll. The item, scalar,
edge and lookahead phases consume it exactly once. In 419 paragraph
cases the new owner agreed on 42,317 cells and 386 yields per page
width. In 64 view cases it agreed on 1,357 cells and 69 yields.
It survived 11 cancellation points. Each successful finish seals a
shared slot and a source column for every cell. This adds temporary
memory until the Rust views take the result. The K layout writer now
supplies the text and hash to the adapter. The public ShapeParagraph
constructor recalculates the hash, which the adapter checks for equality.

The paragraph owner now requests the next loan or completion using
the paid item cursor. A single-item unscheduled job gets one plain
text probe. Scheduled retries consume exactly the same descriptor.
The normal whitespace window method has its own u64 cursor. It scans
for a borrow, finds the end of a whitespace run and replays the run's
controls after deciding the space. This keeps an arbitrarily long run
out of auxiliary storage. The generated comparison forces this path
on valid inputs at loan sizes 4 through 26 and checks malformed input
at the native boundary. The normal adapter uses 64 KiB windows above
i32::MAX. The separate large run used two strings of 2,147,483,648
bytes. Both sides borrowed all the x characters unchanged and
produced one owned x after a leading run of 2,147,483,647 spaces.

## Public readers and copies

The shared K tables are visible while the owner is live. Once returned
to Rust, Flow still exposes public vectors. The adapter projects the
current keys of the sparse atomic and edge lists on demand. This keeps
the Rust view authoritative after an external edit, but it adds a linear
copy before the K binary search. The source and tag conversions and the
selection of optional columns now run through the same portable library
for copied cells. The original three-arm view replay passed eight tests.
The exact source-endpoint mutation previously survived the random sweep.
The added u32 boundary test detected it in all three builds.

## Adopting the published rows

The item collector and the paragraph owner use the shared records
directly. The adapter no longer collects a parallel list of references
for every paragraph. It resolves sparse payloads through the owner's
page and position queries. The descriptor reads the shared atomic
arena, including out-of-flow status. Every scalar, place and outside
predicate goes through the shared slot operations. The published mapped functions now check
the item kind, payload and byte span regardless of the relative order
of the source positions. In the earlier implementation a backwards
pair bypassed those checks. The new fixtures caught both a bad item
and a bad sealed byte interval before the fix.

A separate K column session keeps source and style storage alive after
projection. An identity mapping with style zero needs no session.
When the first exception appears, K expands the implicit prefix from
the packed cells. A probe crosses 257 implicit cells and clones the
result with backwards ranges and maximum endpoints. Three independent
faults in the returned start, end and style must change the caller's
answer. K stores native-width item exceptions separately. One search
finds the first exception for a page, then a forward scan fills it.
All 28 subranges of a six-row mixed page were compared.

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
and nested inline boxes. A separate stream constructs one cloned
graph per seed with one to three sibling spans, distinct styles,
empty inlines, unmatched ends and reversed ranges. Keeping the
scalar stream independent retains the prior corpus. One million valid examples agreed on Cow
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
runner selects each of 31 portable entries and 35 session methods.
It separately skips that entry and replaces its checked native return
with a wrong result. Each change must reach its entry and trigger a
comparison failure. A separate trace removes each portable return.

A second experiment links one executable per entry from the same
entry list. For the first selected invocation, the binding checks
the native word against an independently prepared Rust observation.
It changes one bit before the adapter can consume the answer. With
the ordinary selector, each such change must fail a comparison. The
per-entry build substitutes the stock word after K has returned. It
must restore the exact word and mask the fault, which violates the
preceding requirement. An unchanged driver must pass. This is a
return-value test on a fixed witness. For private ABI operations
without a stock method, the witness encodes the successful stock
operation as its status, ordinal or projected length. Native writes
to borrowed outputs are preserved. This does not demonstrate that
every possible replacement of an output buffer would be detected.

The extra dirty controls change the fill buffer and successful length
individually after K has returned. The linked test expects the altered
byte at the public API. In scratch I replayed the original Rust
implementation after the probe. It computed the right ordinary answer
but did not observe either perturbation. The generated check requires
a comparison failure on each perturbation and rejects this fallback.

The three-arm directed checks require a failed test and no exhausted
fuel. All 263 tests per arm passed on the unmodified inputs and all 92
directed changes failed comparison without cached outcomes. Receipts
bind each result to its joined source, vectors, compiler pin, validation
scripts and vendor tree. The private owners also have native tests.

## Mutation accounting after the endpoint change

The old owner fast path could fail at link time because the generated
symbol includes a source hash. Its results for both owners are superseded.
The replacement compares the generated bindings after substituting a
common name, changes only that identifier in the temporary archive,
rebuilds the symbol table and links the fixed driver. A compiler or
linker failure requests the full replay. Only a native panic marks a
fast refusal. Each owner has 33 distinct fast failures.

Only store, item_owner and owner changed. With seed 1, two workers
and 40 faults each, they refused 37, 33 and 37 respectively. None
timed out. Seven other files retain their pinned samples. Together
the ten reports contain 355 refusals and 20 initial survivors in 375
trials. A refusal in the full driver can include a process failure.

The follow-up table records 25 refusals, including alternative operator
positions and a previous stalled whitespace retry. Seven equivalence
arguments are in mutation-survivors.tsv. For the ambiguous comparison
on item_owner line 145 only column 33 is redundant. Columns 18 and 53
are caught. A scratch-only owner accessor detects unnecessary wide
allocations even when the projected values would remain unchanged.
The normal build does not export that accessor.

## Updated baseline

The final single-line benchmark has 21 pairs for each of 271 clean
and 271 dirty strings. Each time covers four passes. The median clean
times in ns were 423,917 stock and 1,348,333 through K. Dirty times
were 592,542 and 3,949,334. Their stock repeat controls were 458,500
and 595,042. Both main paths requested zero extra bytes on clean input
and peaked at 6,274 on dirty input. The eager experiment requested 6,274
on both. The K path was slower. The shared machine, duplicate reads on
retry and host UTF-8 conversion limit interpretation. These allocation
figures exclude item collection and paragraph arenas.
