# Response to the independent dash audit

The reviewer examined aa1a78cb3 on Laser 2f0700f0. All nine Rust rows
were confirmed at native rung 3. The four source rows remain complete
and the five Rust test rows remain replayed. The packing and session
limits below are part of the interface. No Rust parser, derive or
geometry implementation supplies results for the K adapter.

## 1. Phase rounding, M15

The original cutter agreed with Rust. The missing coverage was a period
larger than the exact sum. The new `zz_rounding` observer uses
[16777216, 1.5, 1.5, 1.5, 1.5, 1.5]. Its f32 period is 16777226.
The line from (0, 0) to (10, 0) uses offsets 16777222, 16777224 and
16777226. At the middle value, Rust returns the whole line and no dots.
The trace is [976, 14, 1, 1]. Frame 1516 records that answer. Removing
the return to the first gap now fails the credit check. The private
`test_dash_rounded_credit` also checks the last failed and first paid
arrival with six and seven credits.

## 2. Rectangle seam rounding, M16

The same pattern starts at zero on three closed squares. Their sides
are 4194305.5, 4194306 and 4194306.5. Frame 1517 is the middle square.
It has three runs, one dot at (0, 0) and trace [9929, 32, 4, 7].
Returning true after consuming the gaps adds a corner and fails the
credit check. The six appended frames keep the old 1,514-frame stream
as a byte-identical prefix. They compare the instrumented measurement
against the separately linked stock crate, then replay on K.

In a focused run on just the six new frames, clean K passed all six.
M15 failed with `frame 2 trap 0 mismatch 4` and M16 with
`frame 3 trap 0 mismatch 4`. Both faults are now in `oracle/mutate.py`.
The two equivalent reviewer changes have no differing output. For M14,
the clamped start and stop are ordered numbers on reachable contours,
including when either input is NaN. For M17, an earlier failed interval
arrival leaves zero credit, so a retry cannot advance the cursor.

## 3. Freestanding wasm32 arenas

Open compiler blocker. The check still attempts the full cutter build
and records its exit and output under `wasm_cut`. On 2f0700f0 it exits 1
with `<stdin>:1676:24: error: unknown type name 'LaserArena'`.
The lane's BLOCKERS.md contains the single-push reproducer and diagnostics.
The coordinator requested no workaround. The 174 status cases exercise
only the allocation-free wasm32 interface. There is no wasm32 cut claim.

## 4. Loan limits, iterator consumption and M19

The Rust binding limits an individual slice to i32::MAX elements.
The public adapter now drains the iterator without using its size hint.
It feeds K successive batches. K keeps the rounded sum and validity,
stages whole verbs, reads them on paid arrivals and publishes the reply
in one or more loans. The adapter uses batches of 4,096 to exercise
these paths routinely. It converts the count before staging and K adds
batch counts in u64 before storing an item in a u32-indexed arena.

The old 2,147,483,645-word payload ceiling is now a dispatch boundary.
`dash_outcome` selects a full read at the boundary and split reads above
it. The exposed size includes the header in u64. The private status test
checks both sides and error precedence. Removing the guard (M19) fails
that test. A scratch build with a three-word single-read payload limit
forces an actual four-word result through status 5 and two partial reads.
The same owner still publishes an empty result in one loan.

`oracle/loans.rs` checks an exaggerated hint and a long invalid iterator,
compares stock and K on 20 cuts spanning 4,095, 4,096, 4,097 and 8,194
verbs with 8,194 intervals, and compares one million seeded acceptance
inputs. Restoring the old size-hint shortcut in a scratch copy made
the first exaggerated-hint assertion fail with `Option::unwrap()` on
`None`. `oracle/owner.rs` checks cancellation, malformed batches, offsets,
empty ranges, split reads and reuse. No multi-gigabyte object was
allocated. K retains its u32 arena representation, and allocation
failure can refuse a request. The private measurement transport uses
single loans. These bounds matter for direct calls outside the painter's
4,194,304-point recording budget.

## 5. Arena budgets and evidence

Update 2 fixed the byte interpretation of `arena_new(n)`. The nonzero
budgets intentionally force storage failures in private tests covering
intervals, reply flags, points, staged verbs and pieces. All production
arenas are growable. The bounded tests run under Pilot, optimized native
and forced sanitizer execution. No failure of the system allocator is
claimed.

The observer, private Rust tests and integrated suites now take their
counts from the executed binaries. Cargo library paths come from
compiler-artifact messages. The check runs the untouched Rust suites
as a negative control and requires the K runtime-call gate to reject
both. It then verifies the adapter runs the same test counts and reaches
each required K entry. The compiler pin and executable hash, Rust version,
host and commands appear in [evidence.json](evidence.json).

The [new fault log](oracle/kmutate.tsv) records all eight implementation
files' searches, with no row needed for the declaration-only file.
Of 256 faults, the check refused 243 and timed out on three
nonterminating loop changes. The other ten are [equivalent survivors](mutation-survivors.tsv). Each affected
file was searched again after adding tests. [Research notes](research.md)
list file counts and the additional boundary cases.
