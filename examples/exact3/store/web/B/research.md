# Memtable study

The comparison uses the unmodified private rows module and the public
store crate from the pinned checkout. The lead had already implemented
the scalar and slice kernels and 21 vector cases. This pass retains
their join order and isolates rows in a separate overlay. The directory
and layout graph examples motivate keeping handle identity independent
of a temporary loan. No code from those examples is needed.

## Baseline protocol

Use the Indexed operations from replay_law at the full frozen log size,
normalize batches with the original API, then gather, order, scan every
edit and drop the generation. Charge byte copy, storage, checking and
FFI calls. Prepare input before timing. Use the same executable and
the reference thread-local allocation meter for both implementations.
Check the scan and accounting results for equality. After one warmup
alternate execution order over nine pairs. Report raw elapsed ns,
allocation count and peak live bytes. This is a shared-host baseline,
with no shipping or speed claim.

## Initial slice

The pinned Rust store and web host passed 347 unit, three allocation
and 106 host tests. The 21 existing cases replay in isolation on the
current three arms. The join with vendor code, types and A has 666
approved and 500 residual sites for each target. This alone does not
test the search work counter or every refusal.

## Partition and integration

The first counter comparison reported `23 passed, 7 failed`, all three
arms returning false for sizes 2, 3, 4, 5, 6, 8 and 9. On two keys a
query above both made three comparisons in the Rust oracle, including
the leaf probe. The previous K binary search stopped after two. Tracking
the base and remaining width and probing the final candidate reproduced
the pinned partition_point schedule. All 30 cases passed. The output
also distinguishes the u16 key field from the full historical length.

The rows-only overlay passed 347 store tests, three allocation tests,
106 host tests and the ignored hourly replay. Each of the 22 generated
row bindings failed the agreement check when bypassed individually.
The first kmutate pass rejected 40 of 40 rows faults and 38 of 40 order
faults. The survivors were removing the one-run early exit and flipping
an ignored return value on a copy. Both are addressed in the next pass.

## Replay and allocation

The one-run check lends no second array and no run directory. It requires
an immediate completion with zero merge moves. The internal emit helper
returns unit. A separate two-edit case retries a short directory and
checks the precise resize, swap and completion requests. With the new
fixtures the comparison covers the eight-byte prefix including padded
zeroes, the maximum 1,024-byte API key, the 32 KiB value and reversal
across a leaf boundary. The merge comparison checks actual accumulated
work from Rust before any range call can add probes.

The ordinary and ignored Rust cases give 55 deterministic output lines
from ten tests. This checks live and peak allocations, first divergent
steps for the two model faults, commit and replay counts, refused laws,
and the size and ordering of the generated streams. The Rust test itself
walks and checks each result. Laser's three builds use smaller windows
and the exact large value. Full histories run natively through the
adapter. The integration keeps all other crate bodies in Rust.

## Limits of the comparison

The unmodified log and tests directly append to the exposed byte
buffers. Physical allocations, growth of the backing Vecs, allocation
failure at the system allocator, borrow lifetimes, and final drops
remain on that side. The two negative allocation variants are deliberately
host test operations. K chooses the reuse and buffer size, physical page
and count, the merge passes, which keys to borrow, and whether scratch
can be omitted. K writes the row words and returns lengths to publish.
A caller discards an unpublished candidate on a trap. This module has
no asynchronous work, credit, host I/O or cancellation callbacks.

The private store join uses the existing SwRows and SwEdit declarations
and the API byte comparison and copy helpers. The native binding sees
flat u32 words. Lengths count words in those loans.
The binding rejects lengths above u32 and the merge keeps wider totals. Neither huge configurations
nor system allocator failure were exercised. Lean's remaining sites keep
their runtime checks. Functional equality depends on the replay.

The benchmark includes synchronous Rust to K calls, the Rust heap,
zeroed loans, the scan and drop. The allocator meter does not count
stack memory. Both binaries use the optimized settings of the harness.
The large variation across pairs prevents a shipping inference. No
compiler change, substitute review or language extension is proposed.

## Short-loan control

After changing the emit helper to unit, kmutate sampled a new branch.
The second pass reported `40 seeded, 39 refused, 0 timed out, 1 SURVIVED`
in order.lsrk. It forced `src.len%6!=0` to false. The 1,541-word
fixture also lent space for two pages, so the capacity guard still
rejected the 256 complete entries left after truncation. Lending exactly
one page isolates the incomplete sixth word. Both the single-run and
malformed-row faults now have directed controls. I stopped an in-flight
check after the integrated tests and restarted to include the revised
fixture throughout.

## Timing and memory

[Raw samples](oracle/bench.csv) cover 11,262 entries in the first
Indexed log. All nine pairs matched on the scan digest, entry count,
put bytes, longest key, maximum live put key and buffer count. Rust's
median was 3.360 ms and K's was 8.421 ms.
K took longer in all nine pairs. The median paired ratio was 2.12.
Rust ranged from 3.277 to 4.341 ms and K from 6.978 to 9.501 ms.

Both paths made 36 measured allocations and peaked at 1,712,976 live
heap bytes per sample. This includes the reusable gathered array
and the additional merge array. Both paths use the same Rust allocator
and the adapter supplies K's backing storage. The measurement combines
code generation, algorithm and boundary costs. It cannot attribute
the gap to any one of them.

## Audit changes

Sourcing the initial shell entry point from another directory reported
`python3: can't open file '/usr/bin/oracle/check.py'`. Resolving the
script directory from BASH_SOURCE fixes both invocation modes.

The initial rerun on the environment pin passed 42 K cases, 34 directed
faults and 22 default bypasses. The new comparison runs a reproducible
million fresh generations twice, with overflow checks enabled and debug
assertions disabled, then the opposite settings. It compares binary keys,
values, buffer contents, lookup, mixed-end ranges, all work counters and
historical and live totals. It exercises empty and duplicate keys, every
first byte, the 1,024-byte key and a 4 MiB value. A mismatch prints the
case, generator state and input. This module treats bytes as opaque.
It uses no text parser, float, serde derive or base snapshot.

A missed call can have the right answer. Each instrumented binding emits
its return and its edited slices only after a successful foreign call.
After the Rust comparisons pass, the runner substitutes these outputs
for a single call site throughout a fresh executable. The last assertion
must report a missing visit. This is a fixed transcript of the agreement
case. It is not a second implementation of K's internal loan protocol.
Each export also has a separate default-return control.

K refuses a host size whose flattened loan would exceed u32 or whose
value would alias a delete. The largest six-word loan has 715,827,882
entries and 4,194,303 whole handle pages fit a separate word loan.
Tests use synthetic boundary counts. The store's validated key limit
fits Rust's u16 handle field. The low 16 bits in the private projection
mirror that field even for an artificial 65,537-byte key, while the
historical maximum retains all 65,537. Replay publishes historical counts
before a missing buffer, short tail or truncated prefix causes a panic.
The Rust driver catches these panics on both paths and compares state.
K computes wrapped work and entry totals. Rust checks the carry under
its active arithmetic policy before exposing the new total.

The checked adapter uses the existing SwRows and SwEdit declarations,
byte helpers and shared join order. The original log lends buffers and
calls order once on the pending generation. The independent audit also
applied edits before ordering and called order twice. These are valid
private calls. K now appends to the existing padded directory and keeps
the histogram and charge across batches. Rust
owns physical allocation and drops, plus the test-only allocation faults.
The check does not exercise allocator failure or allocate multi-gigabyte
tables. Counter tests start next to the carry boundary. Two high halves
in word 14 preserve the low words at 10 and 11. At most 30 passes of
the largest representable merge fit these counters.

## Fault review

The first audit sweep stopped with `rows.lsrk: 40 seeded, 36 refused,
0 timed out, 4 SURVIVED`. A one-word leaf loan tripped two guards.
Three- and four-word loans for a single planned page isolate the odd
and wrong-count branches. The second sweep refused that fault. It then
stopped with `order.lsrk: 40 seeded, 39 refused, 0 timed out, 1 SURVIVED`.
Forcing the pair-zero block repeats the unchanged endpoints on later
pairs. [The equivalence table](mutation-survivors.tsv) records that
case and the three equivalent rows mutations. A timeout, a missing
report or any survivor without an exact matching entry fails the check.
The current check verifies each cached result against its input hashes.
Both mutation paths start with the committed vectors in development
Wasm. The release stage runs for survivors. The latest outcomes are in
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

## Composition

The separate group join verified 795 sites on each target and retained
551 runtime checks. Reusing the lead's source order and shared module
import step in scratch, the 97-source join passed Lean verification
on native64 and wasm32 with 4,678 of 7,325 sites approved across 772
functions. Runtime checks remain active. Verification does not establish
Rust equality. The parent inventory still adds a final empty field to
each file. Its mismatches with the required wc counts for B are
393 versus 392, 453 versus 452 and 176 versus 175. Only the lead can
change the shared inventory. See [NOTES.md](NOTES.md).

## Order review and directory size

The first audit-response sweep reported `order.lsrk: 40 seeded, 38
refused, 0 timed out, 2 SURVIVED`. Both faults read the boundary
after an unpaired run. The replay had lent its entire 97-word directory.
A read of the next zero word left the same output. It now lends only
the requested prefix on each step. The unchanged replay passed, while
forcing the condition true or admitting equality each failed. Both
faults also have directed cases. This changed the common replay used
by both implementation files.
