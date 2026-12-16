# Producer

## Unavailable runtime

Stock and joined tests both report

    thread 'every_test_file_is_registered' panicked at render-core/tests/suite/registered.rs:12:10:
    run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }
    test result: FAILED. 414 passed; 1 failed; 5 ignored

The test starts Bun from PATH. The workspace pins 1.4.5, absent here.
The lane forbids installation or downloading. Keep the unmodified test
in both executions. Compare failures by name and diagnostic as in item 7 of the
31-review findings in WORKAROUNDS.md.
The two test programs require no change on a host with Bun.

## Friction

A local record array in a test does not support the same chained
mutable prefix expression as a scalar array. For rc_case_buckets I
wanted spans.as_mut_slice().take_mut(size). The test supplied the whole
array and checked every active span instead. The first run reported
[LSR0107] unknown method `as_mut_slice` for this receiver
[LSR0107] unsupported call target in K

## Foreign loans and callbacks

Reproduce with `$LASER check` on these independent programs.

    record Loan:
        data: Slice[u8]

    [LSR1001] Error line 1:1 (0..12): record `Loan` field `data` stores a second-class view type (violates Law 1/2)

    record Hooks:
        order: fn(u64, u32) -> u64

    K line 2: expected one typed field per line

The sources are LookRow::Known(&Owner,u64) in rows.rs, Changes::of and
Records in producer/sync.rs, Box<dyn Producer> and Registered in
producer.rs, and the pose order and pixel writers in producer/registrar.rs.
I wanted an externally typed, borrowed callback argument and a checked
signature for the stored operation. A private specialized visitor cannot
call a user-supplied Rust implementation with a mutable store loan.
Keep typed inputs on the host. K groups opaque indices and chooses
callbacks by tag. Full replacement needs renderer, game core and the
user producers to publish typed K operations or a scoped callback ABI.

The record prefix error above reproduces with this input to laser check.

    record Span:
        first: u32
    pub fn test_rc_array() -> bool:
        var a: FixedArray[Span,4]=fixed_new()
        let v=a.as_mut_slice().take_mut(2)
        return v.len==2

## Integration

The existing root manifest checker raises
`AssertionError: game/render-core/src/faults.rs` on 237 vs 238 lines.
Producer cannot edit the values ledger, shared order or direct probes.
The local check reads group order, verifies producer paths, stages
shared declarations and passes, and adds direct probes only in scratch.
See producer/NOTES.md for the corresponding lead changes.

## Update 7 retest

The four one-file reproducers below were checked under 3214567e with
`"$LASER" check repro/changes.lsrk` and the corresponding paths.
Counts are physical Rust lines held at partial by each file's remaining
boundary. They describe the size of the file, including migrated logic.

| Rust source | Lines | Reproducer | Capability still needed |
|---|---:|---|---|
| producer/sync.rs | 648 | repro/changes.lsrk | Scoped access to an external typed look or mutable store for the duration of a producer callback |
| producer.rs | 513 | repro/producer.lsrk | Dynamic dispatch on an externally implemented Producer with state and borrowed arguments |
| producer/registrar.rs | 419 | repro/registrar.lsrk | A stored user operation with a typed signature, selected after registration |
| rows.rs | 64 | repro/rows.lsrk | A lifetime-bound handle to a foreign Owner or LookChange that can be lent to the consumer |

    [LSR1001] Error line 1:1 (0..15): record `Changes` field `look` stores a second-class view type (violates Law 1/2)
    repro/producer.lsrk: K line 2: expected one typed field per line
    repro/registrar.lsrk: K line 2: expected one typed field per line
    [LSR1001] Error line 1:1 (0..18): record `LookChange` field `owner` stores a second-class view type (violates Law 1/2)

Even a byte borrow cannot be retained in these records. The compiler
suggests storing offsets and borrowing the original storage again.
That works for owned data. Game core keeps LookChange's store and
slot private, and a new Rust producer can supply any implementation
of Look. No list of known operation targets can represent this open set.

## Shared contracts

The shared payload lease covers generation and length. The borrowed
scope users, retained record data and canonical owner references are
still external. The shared slot directory can route ids without
exposing a LookChange's private store. The producer callback record
covers pending and deadline events. It lacks a general call taking a
borrowed layer or dispatching user draw, uniform and pose-order code.

The geometry descriptor and id are live. The separate asset cache
needs a data structure meeting the unchanged descending-insert test
in tests/unit/reaches.rs. Inserting 8,192 distinct ranges in descending
order shifts 8,192 × 8,191 / 2 rows with rc_reach_add. The maximum is
2 × 8,192 × 13. The assets provider still holds the measured KeyMap.
The producer group cannot change that contract or the asset tests.
