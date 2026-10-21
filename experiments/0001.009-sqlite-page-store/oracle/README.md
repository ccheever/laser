# Independent page-store oracle

`python3 oracle/run.py --binary /absolute/path/page_store --output /new/output`
runs the finite campaign without third-party Python packages. `--timeout 10`
bounds each child; every launch records its PID before waiting. The output
directory must not exist. `--self-check` tests the independent decoder, SQLite
fixture, and storage model without the native binary. `--enumerate-only` runs
the baseline and writes image counts before recovery cases are executed.
`--sanitizer-binary PATH` repeats access and malformed-input cases with that
binary, without timing it.

The decoder reads little-endian 512-byte pages independently of the native
implementation. It verifies every checksum, field limit, reserved byte,
separator maximum, child reference, unique ordered key, leaf-chain link,
record count, and complete page ownership. SQLite executes the overlapping
96-row initial transaction, rolled-back update, and committed 160-row update.
SQLite is a logical transaction oracle; its on-disk format is not used here.

For **every** native trace prefix, the storage model starts from the last
successful per-file fsync. Failed syncs explicitly marked `applied:true` also
commit that file's bytes. Unsynced mutations are tested lost, all retained,
retained in reverse order, and one mutation alone. Each pending write is also
tested with each 512-byte prefix, suffix, and individual sector retained, plus
byte cuts at 0, 1, 7, 8, 15, 16, 31, 32, 55, 56, 63, 64, half, end−1, and end.
Empty byte fragments have no effect. These finite sampled within-sector tears
do not assume atomic sectors, enumerate arbitrary byte subsets, or qualify a
filesystem/device against physical power loss. File creation and directory
durability are outside the model: initialized database and journal files
already exist. Per-file fsync is assumed to make its current length durable.

Identical images are deduplicated by a length-delimited SHA-256 digest, while
every prefix/schedule mapping is retained. An acknowledgement anywhere among
the schedules for an image requires that image to recover the new state.
Unacknowledged transaction images may recover either complete state. Recovery
starts with an independently validated old journal and a fully changed database;
interrupted recovery must finish rollback to the old state. The native process
also applies the same insert/update fixture and explicitly rolls it back;
every prefix of that operation must recover the old 96-row state and must
never acknowledge a commit. The native process is separately stopped after
each transaction, recovery, and rollback write, truncate, sync, and ack trace
boundary and killed by its recorded PID, then reopened. That process-kill test
preserves the operating-system page cache.

Every allocation and I/O boundary counted by fault-disabled probes of init,
transaction, hot-journal recovery, and explicit rollback is injected once and
persistently. A failed rollback may need close/reopen recovery; after failures
clear, only the old state is allowed. The native C-host regression separately
checks that same-connection reads or commit cannot publish stale dirty pages
after failed rollback.
The native report preserves the first close outcome and its retained ownership;
it disables the fault and retries close in the same process. Final resources
must be zero and that retry must succeed. After faults clear, reopening must
complete recovery. Failed initialization may leave an empty valid tree, the
96-row tree, or an incomplete bootstrap that safely refuses recovery; empty or
incomplete initialization is then preserved in `bootstrap-states.jsonl.gz`,
its two isolated fixture files are deleted, and a fresh init is required to
succeed. This replacement is counted separately; it is not same-file repair.
Transaction, recovery, and rollback
error traces additionally replay their terminal lost/all/reverse storage
images. **Every prefix** of both once and persistent after-effect journal-clear
sync failure traces for both commit and explicit rollback is replayed with the
full declared schedule set. Rollback failure images must recover old, even
without an acknowledgement; commit failure images may recover old or new.
This does
not enumerate every other combination of fault and crash prefix.
Missing-journal-sync and missing-database-sync controls must each produce an
oracle failure. The rollback-after-uncertain-clear mutant receives one
after-effect journal-clear sync failure; replaying every prefix must expose its
unsafe restoration of old bytes after the durable journal was cleared.
Stale-slot and alias controls must fail native access checks.

`metadata.json` hashes the source and binary and records the deterministic seed.
`initial-*`, `final-*`, `rollback-final-*`, `hot-*`, `hot-source.json`, baseline JSONL traces, and the
SQLite rows preserve the model inputs. Contiguous event ordinals and actual
write/truncate effects are validated; the modeled final volatile transaction
and recovery files must exactly equal the files the native process produced.
`model-counts.json` records schedule/image
denominators. `commands.jsonl.gz` retains argv, PID, exit, stderr, and full stdout
for every child; `cases.jsonl.gz` contains verdicts and command IDs;
`fault-traces.jsonl.gz` retains all injected execution traces;
`schedules.jsonl.gz` maps all schedules to image hashes. Failures retain bytes
and traces under `failures/`. `observations.json` reports aggregate counts,
all failures collectively, and explicit control detection. A failed case makes
the runner exit nonzero. An enumeration-only run is a plan, not a passing
campaign. No result establishes Laser safety enforcement or Laser performance.
