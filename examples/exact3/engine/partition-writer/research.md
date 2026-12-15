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

## Expanding the adapter

The combined run initially gave the following output.

```
served_lost_tests::seeded_an_unknown_record_kept_past_its_answer_fails_the_check
called `Result::unwrap_err()` on an `Ok` value: ()
served_settles_tests::seeded_an_open_parked_in_the_replace_slot_fails_the_check
called `Option::unwrap()` on a `None` value
test result: FAILED. 201 passed; 2 failed; 20 ignored; 0 measured; 0 filtered out
```

The first fault needed an unknown record retained after an answer but
ignored during admission. The second needed the parked payload moved with
the wrong slot marker. Both original negative tests passed after changing
the test-only adapter injection. The first debug sweep of ignored tests
was stopped after the single-failure walk so the entire sweep could run
with the later adapter in release mode.

Adding the launch selection to the admission callback initially gave
`error[E0507]: cannot move out of selection, a captured variable in an FnMut closure`
and `error[E0382]: use of moved value: selection`. The selection is only IDs
and an optional rank slot, so the callback can copy it. A replay helper
named `out` also failed with `invalid lowered Beam [LSR0002] expected binding name; found out`.
The binding is now `verdict`.

On inspection, the flat writer's normal open/read path includes a
NotServed arm, but its replace slot actually dispatches to a served-only
path. A stock Rust probe recorded a panic for this misuse. K returns
request 28 to the adapter to reproduce it. This matters when comparing
the writer with a port deduced from API descriptions alone.
