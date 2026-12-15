# Partition writer experiment

## Admission

The writer consumes a recovered checkpoint. The collection dependency
validates and hashes submitted rows. K asks for that comparison only on
a candidate retry. This preserves precondition errors on malformed rows
that were never eligible. The Rust observer in a disposable tree calls
the original private function on page test traffic and seeded edge cases.
A row stores the input metadata and comparison completion, decision and
acknowledgement. Deduplication loses frequency. The recorder also computes
the comparison for irrelevant inputs, outside the measured operation.

The K scratch block is 15 u64s. A request returns before changing the
checkpoint. Only retry and stage publish an acknowledgement. The tests
join sources so record ABI support is unnecessary. The comparison and
acknowledgement mutation checks catch a changed reload threshold and a
reversed final flag. Rust still owns the other operations at this step.

## Pages and worker

On a held commit the new sequence is tentative. The action after the
commit either reads the held head, publishes the successor or retains
the attempted first page. K keeps these in eight u64s. The adapter lends
a separate three-word slot array. On a worker handoff, a queued read
becomes free while other kinds remain taken until answered. The worker
stores the six states and the FIFO in twelve u32s. Its host still owns
the synchronization, generic payloads, panic isolation and callback calls.
The trace records actual FIFO changes under the original lock. Race order
and hence the set of observed transitions can vary between runs.

The first nine optimized samples in samples.json alternated the call
order. A loop of 4.5 million admissions took roughly 5 to 6 ms in Rust
and 52 to 54 ms through the generated K ABI. Both reached 2048 KiB
maximum RSS. This is a material slowdown in the scalar call experiment.
It includes dispatch and binding overhead and says little about a whole
worker under contention. No replacement decision follows.
