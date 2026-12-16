# Origin publication

Run `./origin/check.sh` from the toolchain directory. Use `build` for
the isolated K library without Rust, `replay` for committed observations
and `harvest` to regenerate the observations for review. The default
run also compares the native bridge with the pinned sources, checks
generated inputs and requires a wrong-answer assertion from each
targeted mutation. The joined check exercises the Unix workspace.

## Sequence and time floors

Keep the two words of `xtc_origin_merge` with one 32-byte digest.
Word zero distinguishes absent (0), sequence only (1), and sequence
with digest (2). Word one holds the sequence. Only a timestamp can
omit a digest. Supply either the full hash or an empty loan and at
least 64 bytes of scratch text. A zero result publishes the updated
state. A conflict leaves the state intact and returns the length of
the immutable-conflict message. Release both loans on completion.
Use the digest only for tag 2.

Pass the head sequence, wall time, prior sequence and authenticated
time floor to `xtc_origin_clock`. The present bit distinguishes an
absent floor. A live floor advances even from zero. Without a trust
directory, a zero signer floor means no prior timestamp. Success
writes the next sequence, prior floor and effective time. On overflow
read the returned number of bytes from the 32-byte reason loan. Both
functions return 255 for invalid storage.

`xtc_origin_marker` writes one of the three versioned witness names
into 48 bytes. Kinds 0, 1 and 2 denote active, previous targets and
timestamp-bound targets. Return zero on invalid kind or short storage.

## Staging a prepared publication

Initialize five zeroed u64 words and call `xtc_origin_stage` with
action zero. Set flag bits 0 through 2 for an existing directory
handle, an existing root and a timestamp to publish. Supply the
same flags on subsequent calls. Action 1 completes one request with
its ticket and success bit. Action 2 cancels at the ticket boundary.
A bad ticket, operation or loan returns 255.

| Request | Effect |
|---|---|
| 1 | Open the trust directory |
| 2 | Lock it and transfer the descriptor to the prepared handle |
| 3 | Create the root stage |
| 4 | Create the targets stage |
| 5 | Create the timestamp stage |
| 6 | Sync the trust directory |
| 7 | Sync the origin directory |

The words hold the operation, ticket, terminal tag, flags and retained
resources. The resource mask uses bits 0 through 3 for the descriptor
and the root, targets and timestamp stages. A zero operation ends the
job. Tag zero succeeds, 99 cancels and a failed operation number
preserves its host error. The bridge keeps an uncommitted descriptor
until the lock succeeds. On failure it drops that descriptor and
leaves earlier stages with the prepared handle. The finish job
handles each rename, the final sync and destructor cleanup.

The oracle uses the pinned private merge and marker functions and
the two timestamp calculations from origin_floor_state_with_signer.
It invokes the unchanged stage_files method with recording file
operations and compares errors, ordered calls and retained objects.
All eight combinations of initial flags are tested with no error
and with failure of each operation. The separate integrated run
performs the real filesystem calls.

## Original tests

[Case replay](oracle/case-replay.json) records the Rust source
digests, linked artifact, individual K call counts and the audit
controls for the Unix run. Both origin unit tests and all eight
trust_recovery_edges cases passed individually. They each reached
the K staging, marker and floor merge operations. This is separate
from the 96-test Cargo run. Rust still carries out immutable exposure,
checkpoint replacement, timestamp unlink and the outer publication
transaction.

## Trust directory scan

Call `xtc_origin_scan` with twelve zeroed job words, 64 bytes for
a reason, action 0 and the active root version. Keep the mode and
active version fixed. Mode 0 lists canonical root versions. For this
mode supply 4,096 u64 values and 4,096 u32 sort indices. Mode 1
checks for existing metadata without counting temporary stages.
Mode 2 includes them. Mode 3 cleans stale records and requires 8,192
u32 indices. Retain the names read from the directory in original
order during cleanup. The index returned by K addresses that list.

Resume with action 1 and the current ticket. Action 2 cancels.
Status 1 succeeds, 0 ends iteration, 2 reports failure and 3 is
reserved for a file that disappeared before unlink. Drop the live
iterator on any terminal response. Operation 255 rejects a protocol
violation. A terminal tag of 1 preserves the host error, 2 rejects
more than 8,192 directory entries, 3 rejects more than 4,096 roots
and 99 cancels. Only tag zero publishes the result.

| Operation | Requested effect |
|---|---|
| 1 | Open the directory relative to the held descriptor |
| 2 | Read the next raw name or an end or error indication |
| 3 | Drop the iterator before mutating the directory |
| 4 | Unlink the name indexed by job word 10 |
| 5 | Sync the held directory |

Job words 0 through 5 hold operation, ticket, terminal tag, mode,
active version and entries consumed. Word 6 counts root versions
or obsolete snapshots. Word 7 counts stale checkpoints. Words 8
and 9 record the cleanup phase and cursor. Word 10 also returns the
metadata presence bit in modes 1 and 2. Word 11 is the reason length.
K classifies names, handles invalid UTF-8, orders roots with base_sort64
and chooses both cleanup passes. A failed sync in the first pass
prevents removal of superseded checkpoints. A crash discards these
loans and a restart enumerates the files still present.

The Rust comparison uses the original scan functions with a recorded
iterator and injected errors. The sixteen native capacity checks
include an iterator error coincident with the entry limit. The fixed
K replay checks all selected indices, operations, versions and terminal
tags. The original integrated tests exercise actual directory effects.

## Signed floors and timestamp bounds

`xtc_origin_signer` accepts an empty checkpoint or four u64 words
for root version, targets sequence, timestamp sequence and time.
Borrow the three hashes separately. The hash at the signer version
of the active root chain is empty if absent. The mutable state holds
two tag and sequence pairs followed by time. Tag 0 means absent, 1
means sequence only and 2 includes the corresponding 32-byte hash.
Only timestamps accept tag 1.

Mode 0 checks just the domain, channel, root version and chain hash.
Mode 1 also enforces the stored floors and migration. Mode 2 permits
repair. Equal-sequence digest conflicts still fail in repair mode.
A successful targets merge survives a later timestamp conflict.
Only success advances time. Supply 160 reason bytes.

`xtc_origin_bound` accepts three pairs of counters. Each contains
the observed value followed by the checkpoint bound, in issued time,
timestamp sequence and targets sequence order. Pass both timestamp
and targets hash pairs, and room for the label plus 128 reason bytes.
At a matching timestamp sequence a missing pinned digest is a conflict.

For both entries a zero result means success, and 255 denotes a
malformed loan. Otherwise the upper word selects trust-refused (1)
or immutable-conflict (2), and the lower word gives the UTF-8 length.
Only the named prefix is published on refusal. Rust still authenticates
the metadata and supplies the correct chain and snapshot inputs.

## Rename, final sync and recovery

Give `xtc_origin_finish` six fresh u64 words and the same four
resource bits as staging. Set bit 4 for observer callbacks. Kinds
0 and 1 publish targets and timestamp respectively. Kind 2 syncs
the origin directory then cleans up stale files. Kind 3 drops any
remaining stages. Start with reply false and ticket zero. Complete
each request once with reply true, the ticket in word 1 and its
success bit. On refusal keep the original OS or observer error.

| Request | Host action |
|---:|---|
| 1, 2 | Take and rename the targets or timestamp stage |
| 3, 5 | Observe the rename or destination sync |
| 4 | Sync the destination directory |
| 6, 7 | Sync the origin directory or observe that sync |
| 8, 9 | Clean up stale files or observe that cleanup |
| 10–12 | Take and unlink root, targets or timestamp stage |

Zero ends the job. Word 2 names the failed action, word 3 holds the
remaining resource bits and word 5 identifies a failed rename whose
source still needs preserving. Missing stages produce no rename.
Destructor cleanup ignores individual unlink errors and continues in
the original order. It requires an owned trust directory.

For `xtc_origin_forward` concatenate the failed targets, retained
targets, failed timestamp and retained timestamp names in that order.
Pass four exclusive end offsets and corresponding presence bits.
Call with an empty destination to reserve space. The full call writes
the recovery reason including the original cause, exposed root or
committed checkpoint, and all preserved names. Only then clear the
retained slots named by the release mask. The root stage remains
eligible for cleanup. A zero length rejects a malformed or short loan.
