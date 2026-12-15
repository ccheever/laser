# Exact core lead findings

## Scope and ownership

The lead assignment covers one common file and group A. The plan
partitions 94 paths across 17 groups. Shared declarations alone leave
the corresponding implementations partial. The integration experiment
replaces three modules in a disposable copy. The rest of the session
and the other groups are still Rust. No dependency crate was ported
locally. There are no normal Rust dependencies in exact-core.

The viewport uses a dense row-major product of the two active axes.
Each axis numbers its sticky prefix first and the remainder of the
visible range second, omitting overlap. A retained coordinate translates
to the old dense index. Scanning the new and then old images gives
ordered arrivals and departures without a tree. The owner grows its
live and staging areas before publishing. K can copy a retained batch
and clone the map independently. A logical copy limit is checked before
allocation. On exhausted version or ID space K keeps the old image.
Rust mutates before its checked increment can fail. The public Rust
API cannot seed those counters. This difference keeps the row partial.

A sparse two-level column uses stable indices and an internal discarded
page chain. The allocator's own meta pages are sequential. The slot undo
arena holds preimages once per turn and watermark. Rewind restores
the prior marks, page lengths and heads in reverse order. Membership,
removal epochs, the released mount stack and generation retirement are
distinct. The column specializes a value to a u64 word or pool handle.
It cannot give Rust's stable borrowed addresses for arbitrary T. The
session writer still has to interleave this undo log with the other
groups. The integration build continues to use the Rust allocator.

Table callbacks edit private snapshots. K publishes the snapshot once
in debug and supplies constant zeros in release. The compiled release
caller omits the counter field. Action faults retain names in a byte
arena and decode their payload identity through the evaluator. K checks
the incoming UTF-8. New text code was unnecessary. The vendored base
text file is byte-identical to `3303f80b8ab5f7a3136a1490face990f173dbcb2`,
the available source revision without a numbered snapshot.

## Evidence and limits

The vector generator links the unmodified crate before K is built.
It parses the two window cases and 21 counter fields at the pin. It
adds malformed ranges, extreme IDs, sticky intersections, boundary
values, cancellation and seeded histories. Replay compares the complete
ordered word stream including failed steps. There is no digest in the
differential comparison. The first 15 bits of a packed trace word can
represent a small scalar. A separate range packs small coordinates.
Other words retain all eight bytes. The paired timing alone uses a
checksum.

| Family | Inputs |
|---|---:|
| Window construction and ranges | 4,104 |
| Viewport steps in 68 traces | 4,109 |
| Ordered viewport output words | 1,366,339 |
| Paged column commands | 2,064 |
| Allocation, retirement, rollback and ack commands | 654 |
| Table snapshots in each of debug and release | 105 |
| Number bit patterns | 4,107 |
| Action error and name cases | 240 |

The native join passed 52 tests on each of optimized native, forced
checks with ASan and UBSan, and Pilot. This includes the two tests
in the copied base helper. All 30 edits compiled, then failed their
named test. The verification counts are 298 approved and 144 residual
on native and 68 approved and 60 residual on the portable join.
Residual guards remain live. Lean acceptance does not prove equivalence.

The generated native ABI and Node Wasm both matched the window and
number vectors. Wasm uses fixed 1,024-word live and 5,120-word staging
buffers. Its slice kernel comes from the same functions by changing
the backing parameter type and reserve operation. This scope excludes
dynamic name ownership and slot arenas. Allocation, private marks,
misuse and exhausted counters have separate K probes where the public
oracle cannot supply them. Session traces expose mount and host number
through reader snapshots. The selected slot_identity subsequences do
not exhaust that file or the unassigned test groups.

## Authoring

The first join used compiler `af0e038d40604495d1dd9d5f1d0fccee0baa4487`.
Update 1, `dc92ac9bdf9c69cb80b57c2959c232341494323a`, permits native
integer-only records from a declaration module. It cannot remove a join
here. The shared types include booleans, nested records and sums. Many
functions also exchange those records. The action and slot payloads
use tags with separately stored fields. Returning records through a
persistent owner binding required scalar projections. The freestanding
C build lacks the arena runtime. The lane blocker log has small
reproducers, including a Pilot discrepancy on small arena budgets.

One replay test exhausted Pilot fuel. Dividing the same 68 histories
into 32 tests preserved every word and passed. Hoisting a record-field
bound into a local fixed a Lean cutpoint error. Using underscores in
file stems avoided a generated C identifier containing a hyphen.
The mutation runner requires a successful control build for each
family and the named failing test after each edit.

## One timing observation

`./check.sh bench` ran `sticky-window-1024` once after the rule change.
A 100,000 by 100 grid has one sticky row and column. Each quartet of
10 by 5 windows includes a row advance, a column advance and an
unchanged frame. The harness runs optimized Rust and K over the same
input words. K crosses the binding once for the 1,024-step batch.
The Rust control repeats the original. The two outer positions alternate.
This is one shared-host observation. No speed claim follows.

~~~csv
pair,rust_ns,k_ns,control_ns
0,658398,396455,650005
1,652929,394181,652789
2,650886,389825,647611
3,652979,399980,639870
4,640060,412659,649064
5,648903,386259,656024
6,655222,394622,647652
7,647231,407051,639680
8,647552,394131,649434
9,654501,395543,671747
10,637366,412929,642834
11,642704,395914,645708
12,645739,393791,650015
~~~

Both paths returned `803910397516123414`. The separate single-threaded
linker probe counted 3,058 Rust requests with 4,064 requested bytes
live at peak and two K requests with 4,096 bytes at peak. Both ended
at zero live bytes. This counts malloc, calloc, realloc and free during
the workload. It excludes stack and inline storage, allocator overhead,
the input allocation and temporary old storage during reallocation.
