# Response to the independent door audit

The review covered f871cbfb9. This response uses compiler 9d7587d8
and rustc 1.100.1. The [coverage table](coverage.csv) keeps the
reviewed breakdown of two complete sources, five partial sources and
two replayed test files. All nine are at rung 3.

## 1. Stale base files and missing freshness check

[The Unicode regression](oracle/private/unicode.lsrk) failed with
the old table. It now checks both U+A7DD to U+0277 in lowercase and
the reverse in uppercase. All five stale files and three additional
dependencies match snapshot 006. The grants and schema copies flagged
by the audit were refreshed from the integration branch.

[The driver](oracle/run.py) invokes base/refresh.py in check mode before
every build, including the Rust-free and benchmark modes. The full run
checks both case directions and Debug escaping against pinned Rust for
all 1,112,064 Unicode scalars. [Evidence](evidence.json) includes the
snapshot name and each vendored base digest.

## 2. Integer acceptance and journal slot one

[The integer trace](oracle/extra.rs) calls the public method with both
signed endpoints, adjacent integers, larger unsigned values and a
floating-point input. Rust admits i64::MAX with LeaseId(4). The audited
`>=` change failed at step 9. [The journal test](oracle/private/views.lsrk)
puts a command directly in slot one so skipping it also fails, even
though the adapter normally puts a target there.

Both edits are in the [40 directed controls](oracle/mutations). Each
unmodified case passes and each compiled edit causes a test failure.
The supplemental [kmutate results](oracle/mutations-report.tsv) cover
all 17 implementation files. Of 643 mutations, 640 were refused and
none timed out. The [three remaining edits](mutation-survivors.tsv)
preserve behavior. The two audit survivors have regression tests.

## 3. Completed calls and long-session cost

[Storage management](storage.lsrk) replaces repeated nth-row scans
with a forward cursor, reclaims retired and temporary rows and relocates
only pending JSON trees. Events and resolved IDs are separate from
active lookup. A byte occupies one byte in the string and binary arenas.
K repacks durable replacements and staged and frozen snapshots. A
released handle retains its release ordinal in its original slot.
Transferred lease and coordinator owners clear their previous tables.

[Native checks](oracle/native_checks.py) remove one of two pending
trees, verify the other context, nested key and payload, and exercise
duplicate and cancelled replies. They also check relocation of support,
predicate and durable packets and cloning snapshot payloads.
[The K limits test](oracle/private/storage.lsrk) and
[packet tests](oracle/private/symbols.lsrk) use small budgets to force
failed writes and check exact fits and rollback.

[The release workload](oracle/scaling.rs) runs 200, 800 and 1,600
scoped call pairs with distinct paths and URLs. After **each** pair
K had 53 active rows, zero temporary bytes, 461 symbol bytes and
1,311 binary bytes. All three trace lengths matched Rust. See the
[timings](oracle/scaling.json) and [report](REPORT.md). The gate checks
results and live sizes. Timing is descriptive.

Trace history, resolved IDs, permanent names and reserved capacity
can grow. The compiler still caps an arena and an owner slice at
i32::MAX elements. A failed general row allocation still aborts the
owner. The [compiler reproduction](BLOCKERS.md) records that limit.
There is no claim of parity at arbitrary memory exhaustion.

## Remaining partial files

K now manages snapshot lifetime, release order, loan replacement,
active calls and lossless terminal status. Rust still implements generic
serde traits for 18 public types across the five partial files, retains
borrow targets, stores generic stream payloads and invokes callbacks.
The interactive-auth method calls K at runtime and lacks Rust constant
evaluation. [The blocker inventory](BLOCKERS.md) lists the exact types
and reproducers. The former Wasm arena failure is resolved. All 145
replays now execute on Wasm as well as native O3, sanitizers and Pilot.
