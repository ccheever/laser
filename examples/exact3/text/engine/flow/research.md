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
directed mutations. The 21 pairs in bench.json use four iterations of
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
