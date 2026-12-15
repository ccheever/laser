# Simple grid support

The first 1,575 rows cover placement, edge classification and empty
boxes. An additional 533 rows record every request and completion in
216 leaf calls. The oracle links the pinned API. It copies the grid
source into scratch to call private items, shadowing the imported
measure_leaf_cached with a recorder that delegates to the same API and
records the reply. No grid result is computed in the recorder.

The adapter passes API length answers, including status, separately from
the authored tags. The layout API owns percentage and padding resolution.
Grid K owns both axes, the order of saturating additions, ratio transfers,
offer selection and height proofs. A read-only accessor in the scratch
API exposes the two private ratio words to the K transfer routine.
The leaf solver replays at most three cache replies. The host only asks
for the requested known dimensions. K publishes a fixed text or fitted
width even if a later measurement fails.

The first build of the Rust harvest reported E0659 on Auto and E0308
on Px. Qualifying the length case disambiguated it from GridLine.
K reported LSR0002 on a parameter named out, then LSR0105 on a shared
slice passed to edit. The replay uses dst and as_mut_slice. An initial
mutation setting the transferred inline definiteness to false passed
all 15 empty groups. The assignment could run only with a known block
size, so no later operation read it. Removed the dead assignment and
mutated the actual transferred width instead. All 22 initial mutations
failed the checks.

## Intrinsic calculations and ownership

A 104-word scratch loan stores six levels of traversal and eight header
words. A parent retains child index, both width bounds, edge sizes and
two i64 totals. Its next request names a single parent, generation and
child offset. A fresh stack requires 832 bytes. The host projects facts
for only the current node. This avoids materializing the subtree. An
invalid depth, unexpected reply or failed input declines the fast path.
The three modes preserve distinct rules for signed margins, fixed flex
basis, wrapping, gaps, scroll containers and exact versus upper bounds.
The typed owner stores optional IDs as u64. This leaves separate values
for a missing hold, FragmentId(0), FragmentId(u32::MAX) and refusal.

The [oracle](oracle/vectors.tsv) has 1,183 placements, 32 zero-edge
cases, 360 empty boxes, 533 leaf exchanges, 288 intrinsic requests,
56 frame resets and 35 guard traces. The first 2,396 rows also run
through the native adapter. We compared five actual Rust vector
capacities, pool admission, preservation after refusal and the recycled
state on 56 frames. K also checks the sixth capacity in the Rust replay.
The native owner drops its retained arena when a clean frame is pooled,
so that capacity is outside the adapter comparison. The 35 guard traces
run through both the generated owner and the adapter's Drop methods.
The recording arena consumes the release iterator synchronously. The
stock solver exercises the real arena. The guard test checks the order
of requests and the exact IDs, including replacement and repeated takes.

An early mutation kept the drain cursor on the slot it had just cleared.
The sequence of released IDs was unchanged, but each next step scanned
a dead slot again. We now check progress immediately after every take
and verify the retained count before a second empty pop. The first
four-fault samples also found missing tests for the minimum stack depth
and the sizes of three buffers. The new private checks use short fixed
arrays and a node with children at depth zero. The rerun rejected all
28 sampled changes over the seven production files.

## Cost

[Column selection](../oracle/baselines/before-record-calls/support/oracle/columns.csv) gives the Rust body and K adapter
the same authored line pairs, spans, implicit columns and row constraints.
Each arm executes 262,144 calls. A checked rolling hash covers every
answer. The first arm alternates over 15 pairs followed by a Rust control.
K took 188.05% longer at the median. Ranks 4 and 12 were +176.91% and
+235.63%. The control moved by -0.28% at the median and ranged from
-37.90% to +0.07% at those ranks. Median peak process RSS over three
launches per arm was 2,490,368 bytes for Rust and 2,506,752 for K.
The native call and representation conversions are part of this cost.
The [joined solve](../oracle/baselines/before-record-calls/oracle/joined-solve.csv) includes the other groups.
Neither comparison establishes parity. Keep Rust in production.

### Record-call compiler rerun

At 793aebcc1 on compiler 2f0700f0 the [same 15 pairs](oracle/columns.csv)
gave +186.41% median K time with ranks 4 and 12 of +163.90% and
+187.63%. Median peak RSS was unchanged at 2,490,368 bytes for Rust
and 2,506,752 for K. The [joined solver](../oracle/joined-solve.csv)
took 37.51% longer at the median. Keep the shipping implementation.
