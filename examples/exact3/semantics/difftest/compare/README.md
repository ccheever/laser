# Contract difftest comparison group

See [the crate API](../README.md) and [ownership plan](../PLAN.md).
Run `./check.sh` with the same environment as the crate. Pass `k` for
a portable replay with no Rust checkout. The root check also builds
the joined library and runs the unmodified crate tests in scratch.

## Shrinking

The event tags follow DtEvent. Keep a job of twelve u32 cells and two
disjoint u32 buffers as long as the input. All must stay alive and
private to one job. Call dt_shrink with reply 10 for runner, 11 for
divergence or 12 for normalization. Keep the tags unchanged until
completion. The caller implements only the requested operation.
Each continuation consumes the previous request exactly once.

| Request | Action and reply |
|---|---|
| 1 | Boot a driver with the trial events and retain the opening observation. Return 0. |
| 2 | Run the event indexed by job[11], append its lines and return settle's delivered flag. |
| 3 | Report to seen and return the predicate result. Drop the driver. |
| 4 | Compile the trial. Retain the plan on success and return the success flag. |
| 5 | Run one trial through check. Notify seen if observations exist. Return 0 for other verdicts, 1 for divergence or 2 for error. |
| 6 | Transfer the trial observation to the retained result. Return 0. |
| 7 | Propagate the original check error. |
| 0 | Finish and release all scratch. |

The trial prefix has job[6] entries. Normalization returns that prefix.
The retained best has job[5] entries. Both hold original event indices
in order. The attempt counter is job[9] low and job[10] high. An
unaccepted observation is scratch. The caller retains the original
until a publication request. All case metadata remains immutable.
dt_shrink_groups publishes exclusive group ends for direct consumers.
