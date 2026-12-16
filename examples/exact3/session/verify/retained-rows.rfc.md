# Retaining exact-state payloads across calls

**Type** RFC for the [session verification experiment](research.md)
**Status** Draft, unreviewed

## Question

Can a native and Wasm owner store variable-size immutable byte rows
between calls without retaining a caller's slice?

Today vfy_index uses one-based links. It returns a request for the
caller to lend one accepted row whenever a chain has a candidate.
The host keeps the digest and bytes alive between calls. Each probe
resumes with fresh slices. A digest match still requires full byte
equality. Collisions and merges have distinct counters.

## Proposed experiment

Test a K-owned arena with a row table before extending the ABI.
Append copies the key and digest and returns an index. A request for
room must leave the row count, links, counters and existing records
unchanged. No pointer or slice escapes. Only one owner can publish or
discard a row. Drop releases all pages together, including on a refused
walk. For a host boundary, scope an opaque handle to one run. Refuse an
expired handle and simultaneous edits before reading storage. Avoid
wrapping aggregate lengths to u32. The page and offset can be separate
indices while individual loans fit the target.

A simple caller-supplied packed arena has a smaller implementation cost.
It may copy the entire live prefix during growth. Compare it first and
add an owner ABI only if smaller calls, retained capacity or lifetime
checks justify that cost. Preserve the ability to return the supplied
Rust panic on the duplicate-root budget probe during differential work.
The data structure must never implement that outcome by an unchecked
read.

## Acceptance experiment

Feed empty and repeated rows, same-digest unequal values, long collision
chains, a short final page, allocation failure, growth followed by retry
and use after disposal. Require identical lookup order and counters on
all targets. Compare optimized shipping Rust, a Rust packed table, the
current adapter and the trial on ascending and descending insertions,
high repetition and integrated verification. Count boundary calls, row
copies, live and peak bytes and paired elapsed time. A reduction in calls
can lose to the extra copy. Keep the present protocol until the evidence
resolves that tradeoff.
