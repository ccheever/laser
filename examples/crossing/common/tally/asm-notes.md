# Private Darwin Arm64 counter control

Started 19:08:03 Pacific on 2026-12-19, assembled at 19:10:51,
first tests passed at 19:11:21, final tests at 19:16:25. Apple clang
21 on M5 Ultra. Favorite entry is _expert, with no calls or stack.
_expert_calls makes two calls on success, one on failure, using a
16-byte frame and private register convention. The two public entries
use the C ABI. Disassembly confirmed both shapes. Text totals 3528 bytes.

First challenge was avoiding repeated store dependencies while preserving
exact first error and no packet writes on error. I caught a stale tail
bound before initial tests. I tried 32 to 128-key tiles, run compression,
and several thresholds. Chose unsigned NEON extrema in 64-key tiles,
replaying bad tiles in 16-key groups for precise rejection. Validation
can overlap its last group. Update then handles equal keys in one add,
ranges up to 16 with byte counters widening after 255 groups, and other
keys with unrolled increments. A duplicate-heavy sample selects block
counting with a mask of exceptions. Sampling only affects performance.
On success reduced bins may include unchanged values. Both requested
shapes were expressible. Ownership, valid endpoints and disjoint output
remain caller responsibilities.

Run sh run.sh for compiler commands, verification and screening, then
/usr/bin/otool -tv expert.o for disassembly. final.log records 48518
cases per entry, three calls per packet, against my own C reference.
Checked whole packet, status and answer, guard pages, many read-only
rejections, poisoned high argument halves, null empty input, multiple
bad keys, overflow, alignments, skew and tails. Maximum tested key
count was 100000. No maximal packet tested.

Times are median ns/call over seven rotating warm batches. k=0 denotes
mixed sizes 0 through 33. These synthetic checks reuse changing packets
without restoring bins. Timing varied, with no formal noise control.
Sparse duplicates and skew remain expensive and a single key can be
faster in simple C. No Rust comparison or performance claim.
