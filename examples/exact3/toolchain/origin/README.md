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
leaves earlier stages with the prepared handle. Rust still manages
the later exposure, recovery and destructor.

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
rollback decisions, checkpoint installation, stale cleanup and the
recovery that follows a failed stage.
