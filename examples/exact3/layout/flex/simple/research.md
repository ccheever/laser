# Simple inline solver

**Status** Experimental research, December 15, 2026

## Question

Can a split at the service requests keep the common synchronous
path cheap while preserving its decisions on cache reuse, intrinsic
measurement, relative placement and decline?

## Correctness and ownership

[observed] The oracle exposed an ambiguity in the first trace format.
When a leaf measurement failed, a drop handler saved a second refusal
using the input to the measurement request. The new trace clears the
pending answer before a fallible service and saves a second decision
only after the reply arrives. This checks both the asked constraints
and the response. [The projection](oracle/inline_natural.py) is separate
from [the service adapter](oracle/adapter/natural.rs).

[observed] Margins can be negative. Optional compact content sizes
use the most negative signed unit as an absence sentinel. The service
adapters preserve this distinction and keep ordinary signed positions,
origins and baselines outside those slots. The cross pass can change
the stored size on a new measurement. A later stretch changes the
loan while preserving the original cross size used by placement.
The line fixtures include an odd free unit over two stretched lines.
This detects reversing either prefix at a tie.

[observed] Two sampled mutations expanded the minimum calculation
to include a zero pixel minimum. They left the ordinary nonnegative
edge cases unchanged. A signed negative border in a private ABI
snapshot distinguishes the shortcut from resolving a border-box
minimum of zero. Both production paths preserve the original edge.

## Method

[observed] Each driver lays out eight trees 256 times each. The trees
have 3, 8, 15 and 32 empty boxes, once without wrapping and once with
wrapping. The timed calls enter through the validated subtree path.
The wrapper asserts that every timed solve publishes a fragment. An
early version failed this assertion on the first wrapped column,
where the height was indefinite. The timed wrapped trees now have
an eight-pixel height. A separate pass checks the 360 original cases
including declines, previous frames and budget limits. All arms must
agree on both checksums. The unchanged share_edges driver provides
a whole-layout comparison. The edge workload can bypass inline
layout and therefore does not establish inline speed.

[observed] The shipping arm keeps the pinned Rust bodies. The matched
arm uses Rust simple_inline over the same K geometry, distribution,
support and patch implementations. The linked arm adds the K solver
and its adapters. Each uses an offline locked release build and the
same host interface. A second shipping invocation controls for noise.
Four warmups precede [20 rotating pairs](oracle/simple-drivers.csv).
Each entry includes process startup and peak resident memory. The
three-value columns give shipping, matched and linked medians. The
sixth and fifteenth sorted ratios bracket the median with about 95.9%
coverage if pairs are independent. Shared-host contention can correlate
pairs.

| Driver | Median ms | Linked / shipping | Linked / matched | Control / shipping | Peak KiB |
| --- | --- | --- | --- | --- | --- |
| inline_rows | 8.565 16.179 68.625 | 7.739 [7.516, 8.492] | 4.029 [3.848, 4.442] | 0.940 [0.855, 1.018] | 7144.0 7456.0 8840.0 |
| inline_columns | 11.582 19.698 84.758 | 7.893 [6.477, 9.095] | 4.094 [3.497, 4.442] | 1.054 [0.805, 1.256] | 6608.0 7184.0 7656.0 |
| share_edges | 20.201 25.289 23.642 | 1.155 [1.027, 1.258] | 0.942 [0.850, 0.964] | 0.974 [0.944, 1.038] | 4000.0 4144.0 4096.0 |

[observed] The linked rows and columns were about four times as
slow as the matched drivers and about eight times as slow as the
shipping drivers. They also consumed more memory. The integrated
driver beats matched on this sample but remains slower than shipping.
These measurements retain all crossing costs and run on a shared
machine during other checks. Keep Rust in production.

## Follow-up

[proposed] Profile the integrated solver separately. The current
adapter repeatedly packs items, even for line steps whose inputs
fit in a handful of words. Check allocation counts and time spent
packing before changing storage. A contiguous K line owner could
keep items in place and round-trip just a measurement request. Keep
the generation checks, early releases and serial semantics in every
candidate. Rerun all affected comparisons.

[observed] The width of the current positional interface made two
different output capacities easy to confuse in a boundary test.
The [array trial](../record-arrays.rfc.md) documents the verified
local alternative for small buffers. A full heap-backed line still
needs caller storage. This experiment proposes no extra syntax.
The lane excludes external reviews. The design panel seats remain
open.
