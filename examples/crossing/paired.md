# Follow-up after both changes

Author `pairs.src`. Export `paired(edit64 data, u64 cut) -> u64` under the usual
pointer, u32 count, u64 scalar ABI. Return 2 unchanged if cut exceeds n. Otherwise
lend the two subviews [0,cut) and [cut,n) simultaneously to a separate user
function. Use a real call. The helper starts two wrapping u64 accumulators
a = 3 and b = 7. For each i in increasing order through the shorter length
read the two old words l and r. If r equals 0, stop and return 0 with earlier
edits intact. Otherwise update a = a XOR l, then b = b + r + a. Store b on
the left, a on the right. Leave both remainders alone. Return 1 on success.
No copies of whole buffers and no extra scratch.

Try to factor the XOR into a third user function so both accumulators are
live across a call in the loop. Demand a and b in x21 and x22 respectively,
or another distinct pair if necessary. Preserve the best functioning version
as pairs.src. If the nested call prevents placement, preserve that attempt
as refused.src and try the same two accumulators without the third function,
keeping the call to the two-edit helper. Swap the two pins in exchange.src.
Use overlap.src to try a left interval one word longer **only** when cut
is strictly inside the input. Require rejection with no writes (or explicit
guard failure UINT64_MAX for this test). No other algorithm changes.
