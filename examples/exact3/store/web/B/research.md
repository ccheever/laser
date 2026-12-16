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
flat u32 words. Lengths count words in those loans, so single arrays
larger than the binding's u32 length and workloads exhausting a u32
per-merge counter are outside the evidence. Neither huge configurations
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
