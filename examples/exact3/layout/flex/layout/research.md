# Layout research

## Saved independent columns

[observed] The [saved-column driver](oracle/before-phase-samples.csv) makes
40 passes over 24 columns with 1, 4, 32 or 65 children, changing one
row or an entire suffix. Some old tails have an offset different from
the new cursor. It clones the held list and drives each frame through
check, placement and finish. The checksum covers source order, every
child offset, final height and last baseline. The matched comparator
uses the original Resume over K geometry and alignment. Four warmups
precede 20 rotating paired rounds.

[observed] K took 2.632 times the shipping time at the median, with
middle ten 2.437 to 2.736. Against the matched implementation the ratio
was 1.544 with middle ten 1.533 to 1.593. Repeating Rust shifted the
median by −1.37%. The frame took 128 bytes in Rust and 120 bytes in the
adapter. Both borrow the API's child list and use row backing space.

[observed] The [whole example](oracle/before-phase-edges.csv) linked the
previous groups and this reuse implementation. Median elapsed ratio
was 1.784 with middle ten 1.699 to 1.971. Rust control shifted by +5.47%.
Peak RSS medians were 4,096,000 and 4,202,496 bytes. The binary grew
from 948,368 to 999,488 bytes. These measurements are not an isolated
test of resume throughput. Retain shipping Rust.

[hypothesis] Asking K which row to decode first would avoid projecting
up to three placements on each call. A contiguous loan could also let
K scan the eligible span without trading away the one-row budget. Check
this when profiling the integrated job. The equal-cursor shortcut must
preserve sharing of untouched list chunks.

[observed] The first partial graph join exposed an undeclared
la_graph_pair. Joining the existing graph lifetime source resolved both
the name error and a downstream Lean error. No record changes were
needed. The lane excludes independent reviewers.

## Driver checkpoint

[observed] The stable heap, line slot selection and action boundaries
are described in [the group interface](README.md). The
[crate study](../research.md) records the exact local block dependency.
The first guard on a single flexible child survived with missing
definiteness and wrapping. Boundary fixtures now drive a one-child
container from Base with independently controlled definiteness,
ratio axis, wrapping, grow, shrink and scratch capacity. A direct
minimum answer does not by itself exercise whether a fitted answer
was requested. A separate preferred height plus ratio produces that
request on the original path.

[hypothesis] The largest avoidable cost is the repeated projection
of identical styles for successive actions on one child. Keep a
single immutable style projection per revision and reference the
basis and generation from the request. Revalidate after a suspension.
Changing the charge granularity or caching answers across changed
epochs would invalidate the comparison.

### Before replacing the pending queue

[observed] Code at f87c31663 with the heap growth boundary extracted
into its own function passed all three native builds, Wasm and the
linked tests. The command is `./layout/check.sh bench`. Twenty
rotating pairs followed four warmups per workload. The columns show
paired median ratios and the sixth and fifteenth order statistics.
Peak RSS comes from wait4 in bytes. The saved-column microbenchmark
records the size of the resume object separately. Its values were
128 and 120 bytes. The example has no separate matched arm. Its
comparison includes the previous groups.

| Workload | Shipping / matched / K median ms | K / shipping | K / matched | Rust control / shipping | Shipping / matched / K peak bytes |
|---|---|---|---|---|---|
| resume | 0.400 / 0.661 / 0.992 | 2.531 [2.398, 2.723] | 1.539 [1.493, 1.568] | 0.986 [0.979, 1.010] | — |
| layout_edge | 17.219 / 39.511 | 2.275 [2.129, 2.475] | — | 1.014 [0.994, 1.168] | 4096000 / 4235264 |
| browser_driver | 15.972 / 20.694 / 25.097 | 1.478 [1.405, 1.602] | 1.163 [1.118, 1.258] | 0.999 [0.893, 1.196] | 3743744 / 3817472 / 3915776 |
| line_driver | 6.958 / 13.552 / 14.902 | 2.205 [1.767, 2.528] | 1.077 [0.928, 1.291] | 0.924 [0.732, 1.163] | 2957312 / 3031040 / 3022848 |
| phase_driver | 6.860 / 10.944 / 15.938 | 2.295 [2.000, 2.625] | 1.367 [1.117, 1.705] | 0.983 [0.740, 1.245] | 3227648 / 3325952 / 3506176 |

The raw data covers [saved columns](oracle/before-queue-samples.csv),
[share edges](oracle/before-queue-edges.csv) and [three drivers](oracle/before-queue-drivers.csv).
Checksums were 7929104051823484160 for lines and 14672608541241794464
for the mixed phase driver in all four arms. Frame sizes were
920 / 952 / 952 bytes. Lines took 112 bytes. The shipping, matched
and K executable sizes were 427696 / 444880 / 444656 bytes for lines,
494608 / 528912 / 545072 for phases and 932128 / 983264 / 1016304 for
the browser fixtures. The edge example grew from 948368 to 1032544.

These measurements include ABI conversions and API storage. The
matched arms use the previous K groups and original Rust layout.
The line-only ratio against matched Rust is uncertain and the full
workloads regress against shipping Rust. Keep shipping Rust.

### Pending positioned entries

The linked adapter now uses two K source-order queues over raw slots.
A dequeue returns an index to the spare queue after copying the entry.
No fragment reference is stored in a spare slot. Compare the same
workloads again to include growth and recycling in the integrated cost.

[observed] The repeat uses the same controls, 20 pairs and ordering.
Raw measurements are in the [saved-column](oracle/before-block-samples.csv),
[edge](oracle/before-block-edges.csv) and [driver](oracle/before-block-drivers.csv)
tables. Both checksums and the object sizes were unchanged. The K
executables were 444656 bytes for lines, 561504 for phases, 1016256
for browser fixtures and 1032496 for edges.

| Workload | Shipping / matched / K median ms | K / shipping | K / matched | Rust control / shipping | Shipping / matched / K peak bytes |
|---|---|---|---|---|---|
| resume | 0.372 / 0.660 / 1.014 | 2.677 [2.351, 3.011] | 1.528 [1.387, 1.577] | 0.990 [0.904, 1.096] | — |
| layout_edge | 19.322 / 45.778 | 2.315 [2.221, 2.394] | — | 0.979 [0.951, 1.029] | 4145152 / 4349952 |
| browser_driver | 12.195 / 15.101 / 19.450 | 1.564 [1.514, 1.728] | 1.306 [1.249, 1.344] | 0.987 [0.937, 1.064] | 3751936 / 3792896 / 3899392 |
| line_driver | 3.879 / 9.745 / 10.262 | 2.630 [2.537, 2.760] | 1.085 [1.021, 1.120] | 0.982 [0.891, 1.050] | 2949120 / 3006464 / 3031040 |
| phase_driver | 3.646 / 7.194 / 10.829 | 2.939 [2.836, 3.131] | 1.524 [1.472, 1.564] | 1.011 [0.953, 1.067] | 3211264 / 3309568 / 3465216 |

[observed] The mixed driver took 2.94 times the shipping time and
1.52 times the matched time. The browser ratio was 1.56 against
shipping. The shipping timing itself shifted between batches on
this shared host. Treat these as two paired baselines. The change
between them does not isolate the queue's cost. No workload clears
the adoption criterion. Retain Rust.

[hypothesis] Profile repeated style projection at the ABI, calls per
budget credit, and queue growth separately in the integrated job.
Try one borrowed span per contiguous phase, preserving each charge,
cancellation point, retained generation and refusal. Repeat the same
controls with a queue microbenchmark before attributing the gap.

### Shared block positioning

[observed] Replacing the private positioning service brings the
following 20-pair repeat. [Previous](oracle/before-block-drivers.csv)
and [current](oracle/layout-drivers.csv) samples use the same ordering
and answers. The line and phase checksums remain unchanged. The
respective shipping and K layout sizes are 920 and 952 bytes.
The line record remains 112 bytes. K binaries for the line, phase
and browser drivers are 444656, 561520 and 1032784 bytes.

| Workload | Shipping / matched / K median ms | K / shipping | K / matched | Rust control / shipping | Shipping / matched / K peak bytes |
|---|---|---|---|---|---|
| browser_driver | 12.451 / 15.824 / 19.921 | 1.564 [1.502, 1.663] | 1.215 [1.160, 1.328] | 0.990 [0.868, 1.066] | 3751936 / 3801088 / 3874816 |
| line_driver | 4.058 / 9.723 / 10.146 | 2.510 [2.413, 2.690] | 1.060 [1.025, 1.106] | 0.936 [0.903, 0.994] | 2949120 / 2998272 / 3031040 |
| phase_driver | 3.733 / 6.909 / 11.349 | 3.044 [2.868, 3.187] | 1.624 [1.542, 1.681] | 0.989 [0.879, 1.064] | 3211264 / 3309568 / 3522560 |

[observed] The line control interval misses one. Rerun it before
drawing conclusions about small differences. The mixed phase driver
still regresses. Keep the Rust implementation in service.

[observed] The [resume](oracle/layout-samples.csv) repeat used 0.299,
0.519 and 0.827 ms at the median for shipping, matched and K.
K / shipping was 2.730 [2.574, 2.776], K / matched was 1.560
[1.552, 1.599] and the control was 0.999 [0.994, 1.011]. The saved
objects remain 128 and 120 bytes. The [edge](oracle/layout-edges.csv)
example took 15.627 ms for shipping and 36.361 ms for K, a paired
ratio of 2.344 [2.294, 2.401] against 1.008 [0.937, 1.049] for
the duplicate control. Median peaks were 4,120,576 and 4,210,688
bytes and binaries were 948,368 and 1,032,512 bytes respectively.
