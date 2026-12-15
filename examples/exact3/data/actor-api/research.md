# Stateful actor evidence

The stream table uses mixed u64 keys, linear probing and doubling at half load.
One lookup can involve multiple probes. W10 checks the reported lookup count
at 10 and 1,000 streams, and gives no bound on collisions or the separate linear
cursor scan. Key bytes and paused payloads use one word per byte. K recycles
frames and keeps cancelled identities. Old tables, sign-out cursor storage and
retired handle nodes remain allocated until door drop. A long-lived door can
use more memory than Rust. Capacity requests precede callback publication.
Credit arithmetic models the pinned 64-bit build, including saturation.

The hand-written table, free list, cursor list, FIFO, length-prefixed map lookup
and continuation protocol are local helpers. The unchanged model and wire copies
come from the sibling Exact3 ports. No external Rust crate supplies logic.
The scalar-only function ABI and mutable storage shared across functions still
need slices. Plain record imports at dc92ac9b do not remove the dependency join.

## What ran

The differential harness shadows the door at the input site of the four stream
cases, leaving Rust in charge of the decisions. It records the output and progress
of each operation, including callback order and refusal. It expands strict
issuance to 312 state/event pairs with boundary and seeded IDs. Extra tests
exercise predicates, diagnostic bytes and stream rejection paths. The snapshot
has 30 groups. With five wire groups, all 35 passed optimized, sanitizer, Pilot
and Node wasm32. Lean approved 331 sites with 297 residual. All 16 mutations
were refused. An earlier duplicate mutation survived because an older sequence
is still less than the last one. Repeating the most recent sequence distinguishes
the boundary. W10 needed an explicit 4 MiB wasm stack for its fixed region.

The scratch adapter passed all five unmodified crate tests. It keeps the
caller-facing data declarations and converts error tags to public variants.
The original forbid-unsafe attribute is removed in the scratch crate so generated
bindings can link. No shipping files change. The full dependent runs are red.
The JS carrier passed 52 and failed 2, including the missing runner directory and
the retired-runtime wakeup. Session verify passed 113, failed 7 and ignored 16.
All four tests of its direct actor consumer s4_protocol_validate_scene passed.
The handle test failed with an empty Option at cli.rs line 134 and passed alone
on retry. Stock Rust failed the same two JS tests and the other six session tests.
See evidence.json for the failed names and panic lines. These include notes
fixture drift, a retired boolean operator and an unlisted ACCOUNT_SOURCES static.
Both rows stop at rung 2.

## Baseline

On this shared arm64 Mac, six alternating pairs of 200,000 begin, commit,
authorize and send checks took the following nanoseconds. The K side includes
four calls per operation. Peak RSS for the combined process was 1,982,464 bytes.
This measures neither a full door nor allocation under sustained queue traffic.

```
Rust,K
228958,1157291
238625,1156125
244333,1231458
244000,1236708
260125,1216250
244125,1205750
```

With one side per process, peak RSS was 1,966,080 bytes for Rust and
1,982,464 bytes for K. Both include process startup and the same linked code.
