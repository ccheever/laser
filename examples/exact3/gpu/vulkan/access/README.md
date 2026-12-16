# Vulkan access

This group owns the six source files and three test files in coverage.csv.
The table specifies the target interface. The ledger distinguishes the
implemented portions from the remaining host work. All native identities,
byte offsets, masks and timestamps use u64. The queue retains the backing
loans and native objects across calls. It may discard an unpublished
recording, and only queue acceptance publishes changes or quota.

| Rust module and items | K counterpart | Owner and lifetime |
|---|---|---|
| hazards Stage, Access, Layout, Scope, shader_stages | u64, u64, i32, GvScope, gv_access_scope | Recorder borrows the admitted device stage tag |
| TRANSFER_WRITE, TRANSFER_READ, HOST_READ, SHADER_STAGES, SAMPLED, COMPUTE_SAMPLED, COMPUTE_STORAGE_WRITE, COMPUTE_STORAGE_RW, COLOR, DEPTH | gv_access_scope | Immutable native masks |
| Hazards, commit, remove_image, remove_surface, remove_buffer | gv_access_table, gv_access_publish | Queue holds committed subresources until removal or replacement |
| Accesses, new, changes, initialize_transient_image, initialize_image, swap_image, image, define, stored, buffer | gv_access_table, gv_access_enter | Recorder borrows a private snapshot and K changes touched keys and their eleven visibility masks |
| buffer_barrier, host_reads, flush | gv_access_flush, gv_access_dispatch, GvBarrier | Pending barriers live until dispatch on the borrowed encoder |
| ffi/legacy_barriers Encoder::legacy_barriers | gv_access_lower, gv_access_batches, gv_access_legacy | K groups by lowered stage pair, host encodes each group |
| transfer Belt, quota, accepted, finish, abort | gv_transfer_accepted, gv_transfer_collect, gv_transfer_finish, gv_transfer_abort | Queue holds idle buffers and accepted per-size quotas. Completion releases the flight after ordered replies |
| Transfers, reads, Span, Read::Texture, Read::Buffer | gv_transfer_push, gv_transfer_bind, gv_transfer_publish, gv_transfer_reads, gv_transfer_replies, GvStagingChunk, GvRead | Recording hands chunks and ordered read descriptions to flight |
| reserve, prepare, read_chunks, buffer, write | gv_access_reserve, gv_transfer_reserve, gv_transfer_prepare, gv_transfer_reads, gv_access_window | K selects and prepares chunks. Host lends mapped bytes |
| ffi/buffer Buffer, size, raw, read, write | gv_access_window plus native buffer | K checks mapping, window and trace charge. The host lends the native byte range and retains its allocation |
| timestamps MAX_TIMESTAMP_PASSES, Timestamps, begin, finish, clear | gv_timestamp_begin, gv_timestamp_loan, gv_timestamp_finish, gv_timestamp_clear | Queue keeps up to three free pools. Each loan stays with one submission |
| Submission, begin_pass, end_pass, convert_ticks | gv_timestamp_pass, gv_timestamp_edge, gv_timestamp_bind, gv_timestamp_claim, gv_access_ticks | Submission owns ordered pass and overflow lists |
| ffi/timestamps QueryPool, capacity, Context::query_pool, read_timestamps, Encoder::reset_query_pool, write_timestamp, Drop | gv_timestamp_query, gv_access_effect | K supplies query parameters. Host dispatches Vulkan and holds the device reference |
| Context::buffer allocation result, refusal and release | gv_transfer_reserve, gv_transfer_error, gv_access_effect | K selects size and checks the completion. The native allocator belongs to the objects group |
| Queue completion and loss inputs to transfer and timestamps | gv_access_retire, gv_access_observe, GvFlightLoan, GvReadbackSlot | K determines the releasable prefix, loss transition and idle retention. Queue supplies completion events and native objects |
| tests/support/hazard_tests | oracle/enter.in | Pinned Rust tests drive K state |
| tests/support/trace Seed, Delay, Late, Threads, Trace, injected and methods | Rust test instrumentation | Faults, observations, thread scheduling and recorded effects stay in tests |
| tests/support/indirect_readback draws_indirect, inline, draw and comparison | Rust fixtures | Needs both native and wgpu executors on the same adapter |

## How to run

Source the port environment, set RUST_TREE to the pinned Exact3 tree and
run `./check.sh` from this directory. The command rebuilds both comparison
sets, tests the release library and runs the integration attempts. It
writes [evidence.json](evidence.json). Exit zero certifies the differential
gate. Check `integration.passed` for rung 3. Known host failures still appear
with their exit codes. `./check.sh integrated` runs only the strict Cargo
gate, writes integration.json and fails if any target fails or is unavailable.
On macOS the pinned library excludes the Vulkan backend. The differential
checks and fixture comparisons still run. The report lists each unavailable
integration target and keeps `integration.passed` false.

- `./check.sh test` rebuilds and checks the expanded vectors and lease tests.
- `./check.sh record` refreshes the expanded capture from Rust.
- `./check.sh sweep` forces all mutation trials. The default checks the saved input hashes and reuses
  each unchanged campaign.
- `./check.sh bench` measures ten alternating convert_ticks pairs, then
  table operations and sorted read lists at three sizes. Linux also
  reports peak resident memory for idle, Rust and K conversion runs.

To check the combined archive, run `./check.sh test` here,
then `python3 oracle/combined.py build` in the parent directory and
`python3 oracle/joined.py` here. This separate comparison requires
all group manifests to include their production files. See BLOCKERS.md
for the current limits of the parent build.

Each expanded export has three negative controls. One skips the call.
One flips the returned status after K edits the output. The third returns
the original Rust status and edited words after K runs. In this last
experiment the binding marks the returned status and first word with
reversible bit flips. The comparison undoes both flips. A positive
run checks every marked answer first. Substituting the identical unmarked
Rust answer then fails the comparison for each entry. The marks are
absent from ordinary captures and from the integrated application.

The fixture target uses Cargo's `surface-tests` feature. Only its scratch
manifest moves the web fixture to unconditional dev dependencies. The
runner checks that dependency with Cargo metadata. It compares both legacy encoders using
the same unmodified trace filters and a recording sink. It also compares
both K timestamp paths against the original conversion using the exact
binary32 period bits. For indirect draws, the original fixture constructors
supply direct and indirect pairs. The offline test compares the readback
paths with known bytes in the mapped buffers and checks counter overflow
with independent Rust overflow and debug settings. The live comparison
needs actual rendered pixels from both executors. Use `python3 oracle/support.py` after a build for a
reduced run. The group check also runs the small K inputs in repro/
with the shared-record tests.

The targeted check uses four exports and 494 vectors. The expanded
linked comparison includes those cases. Its 1,610 rows cover 36
exports, including the private overlay, staging and query operations.
The group library imports the published modules. Separate lease tests also check them together.
All test and adapter sources are scaffolding. Excluding generated output
and the lead's shared runner, the harness has 1,464 Rust lines including the
benchmark, 659 Python lines, and 784 K guard and import test lines. The
adapter has 1,128 Rust lines and 162 Python lines including qualification.

## Calling convention

Read join.txt and then owner/order.txt in dependency order.
The standalone build hoists sibling imports with oracle/owners.py. The
parent build imports the same declarations from its shared modules. Each
export edits one caller-owned u64 slice. Layouts and function-specific
return codes are by the declarations. Retain the output until the
corresponding operation completes. On a short loan, grow it before retry.
Abandon a recording by dropping its private hazard table and calling
gv_transfer_collect with action 2. Retain accepted transfers and timestamp pools through
the fence. Only then copy reply bytes or release the native objects.

The 19-word gv_access_effect loan starts with the eight GvRequest fields,
pending state and action, then the six GvCompletion fields and the result
triple of raw code, value and count. Actions 0, 1 and 2 issue, complete
and cancel. Status 1 requests a host effect. Status 4 leaves mismatched
completions unconsumed. A cancelled allocation needs its original reply
and, on success, a fresh ticket for destruction. The synchronous bridge
uses one generation per Context with a monotonically increasing ticket.

| Opcode | Host operation |
|---|---|
| 768 | Create timestamp query pool |
| 769 | Reset the clamped query range |
| 770 | Read 64-bit results with WAIT |
| 771 | Write a timestamp at the specified stage and slot |
| 772 | Destroy a query pool |
| 773 | Allocate mapped staging storage |
| 774 | Release cancelled staging storage |
| 775–778 | Reserved for barrier, image clear, read and write dispatch |

Query operation 5 projects metadata locally. Query operations 0 through
4 correspond to 768 through 772. The Rust adapter runs queries and
allocation synchronously. Ordinary buffer retirement still uses native
drop. Barrier calls, zeroing and mapping use direct synchronous loans.
For surface trace reads, gv_access_window returns a wrapped charge in word
9 and changes word 8 from 1 to 3 on carry. The shim observes the host
build's overflow policy before publishing that charge.
The cancellation protocol is tested separately. The live queue has yet
to adopt it. See [NOTES.md](NOTES.md) for the join constraints.


## Flight loans

At submission gv_transfer_bind replaces each descriptor ID with a
flight-local slot and writes its serial and full u64 ID to the lent
table. The first eight words carry the GvFlightLoan fields in the
order documented in owner/loans.lsrk. The next six carry the completion
identity, slot table length and held buffer. The read count and descriptors
follow, then the pairs of serial and ID. The standalone adapter lends
one array per flight, with one encoder lease and a slot base of zero.

gv_transfer_publish accepts only the confirmed front. It resolves the
buffer to its encoder index, checks retirement through gv_loan_retire,
and validates all descriptor slots through gv_loan_slot before changing
any output. Status 3 means insufficient storage. Status 4 rejects the
loan or event and leaves all slots and owners intact. The queue can pop
a flight only after successful validation. Native teardown remains with
the commands owner.

A timestamp submission lends the same 15-word header to gv_timestamp_bind
and gv_timestamp_claim. Words 15 through 19 give the query pool handle,
query capacity, measured count, overflow count and length of the pass
ID list. K stores the matching flight and busy lease in words 20 through
32. The claim checks the retired header against that binding and returns
the native query count in word 33. It consumes the busy state once.
An unaccepted flight or a mismatch cannot authorize a query read or
return the pool to the free list. The host checks both results before
popping the front or materializing either kind of reply.
