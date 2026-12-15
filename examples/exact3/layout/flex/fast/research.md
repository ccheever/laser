# Admission and stack research

[observed] The [release runs](oracle/fast-samples.csv) rotate four
implementations on one immutable set of 32 trees. They have 1, 16, 32 or
64 children. Each sample makes 32 passes. Hashes cover node indices and
property bytes. Four warmups precede 20 measured pairs. With stock Rust
at 1, the median K time was 4.900 and the middle ten ranged from 4.837
to 5.004. Repeating Rust changed the median by −0.69%. With the same K
geometry and item adapters under the Rust fast path, K divided by that
matched variant was 0.990 with middle ten 0.976 to 1.007. That comparison
does not resolve parity. Rust admission takes 56 bytes and the adapter
takes 72 including the materialized reason.

[observed] The [share_edges process samples](oracle/fast-edges.csv)
compare the linked core, item and fast path with shipping Rust. Median
elapsed ratio was 1.429 with middle ten 1.209 to 1.788. The duplicate
Rust control moved by −13.28%. Process startup and host contention
contribute to the spread. Median peak RSS was 4,096,000 bytes for Rust
and 4,177,920 bytes for the linked implementation. Executable sizes
were 948,368 and 982,864 bytes. Keep shipping Rust.

[hypothesis] Project the common style fields once for admission and
sizing, and measure the integrated driver again after the remaining
groups land. Repeated borrowing across the ABI could explain why the
two versions sharing the K dependencies take similar time. This has
not been isolated by profiling.

[observed] Passing the small owned FxStack by value works for the index
read. The mutable step receives the exclusive loan. The generated Rust
argument types made the distinction visible. No new language change is
needed for this group. Review seats remain open under the lane brief.

[observed] A definite offer on a block flex container exercises the
width calculation in geometry. Inline flex can leave that width open.
Testing both catches omission of the natural inline cap. A first-child
gap test needs the base sum to hit capacity exactly. The unknown-base
test uses separate malformed maximum and padding values on the next
child. Admission must still notice the maximum but skip sizing the
padding. The second audit found these distinctions in the stock trace.
