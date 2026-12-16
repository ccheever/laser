# Looks audit response

## Independent audit of 549c1a092f

The two confirmed files remain complete at rung 3. Seven test files
remain replayed at rung 2. The two open production files still require
game-specific operations, as detailed in [coverage.csv](coverage.csv).

### F1. Third-slot expiry

[The K boundary case](oracle/edges_restarts.lsrk) starts the observer
at serial 7 with cursor 6 and fills the third summary using the audit
sequence. At floor 9 a third serial of 9 makes the final restore fail
with status 3. At serial 10 that restore succeeds and writes tick 10.
[The refusal driver](oracle/refusals.rs) checks the original Rust and
the adapter for the panic text and the successful query respectively.

The clean focused test passed all six cases. Truncating only begin's
loop at two slots failed test_gc_looks_observer_third_expiry on native,
ASan/UBSan and Pilot. [The mutation driver](oracle/mutations.py)
requires that specific failure for M3. The boundary also runs in Wasm.

### F2. Returning a Rust result after calling K

[The probe](oracle/observer.py) compiles the live adapter and a second
copy carrying the original Rust observer as a shadow. It mirrors
events in the second copy and substitutes the shadow result only after
the K call. Both match the reference on four ordinary queries.
[The challenge](oracle/observer.rs) changes the returned tag and tick
after K has handled each query. The live adapter forwards all four
changes. The shadow returns the Rust answer and fails the explicit
assertion. Both outcomes are required, including exit 101 and the
assertion message for the shadow.

[The Cargo control](oracle/adapter/skip.py) independently changes the
query result after the native call. The original Core test
an_unused_observer_holds_no_history must fail. Returning the shadow
answer would make that test succeed and the check reject the adapter.
The other 30 controls still bypass one binding at a time.

### F3. Tool availability

The check retains the Wasm builds, Node replays and full registration
suite. The Rust checkout selects Bun through packageManager. The
adapter records the version used and honors BUN. An older Bun or a
missing linker still fails the check. The compiler and Lean checker
are fingerprinted repeatedly to detect a mid-run replacement.

### F4. Reproducible source identity

The auditor had 549c1a092f and could not inspect d1d647b060. The
current branch includes both histories. [The new receipt](evidence.json)
names the clean input commit in source.revision. Check out that
revision to reproduce this run, including the sibling joins. The
check computes the production, replay, fixture and Looks input
digests from the actual sources. It records no Git revision when
a checkout is dirty under Core or when an archive lacks Git metadata.
Evidence is generated in scratch, outside the tested tree.

### Additional expiry boundary

The log probe concern in the report was reproducible with a seeded
log of 1, 2, 3, 4 and u64::MAX. Before the fix the new K test failed
on all three arms. Rust returned cut 3 at bound 5 and panicked at
bound 6. [The probe](log_window.lsrk) now follows partition_point's
candidate retention through the final read. The refusal oracle checks
both outcomes. The generator compares both the sequence of probes
and the returned cut on one million logs for each predicate.

### Scope and mutation evidence

The new [scalar path](scalar.lsrk) owns the values and publication
history of a closed u32 game using the lead's shared providers.
[Six observations per frame](oracle/scalar.txt) cover 16 presentations.
Generic Indexed storage, erased game operations and open Data codecs
remain in Rust. Looks has no private copy of Base and no stale entry.
The parent build verifies its shared snapshot.

The updated [sweep](mutation-scan.json) covers 600 sampled faults.
It rejected 576. Each other edit has a specific equivalence argument
in [mutation-survivors.tsv](mutation-survivors.tsv). Restarts, log
window and scalar ran on Update 7. Nine unchanged files retain the
9d7587d8 pin and three retain 335a4d45 after input hash validation.
Details and the run totals appear in [research.md](research.md).

## Earlier audit at 49a000de2

The follow-up [receipt](evidence.json) comes from one clean archive
at 5bf3ad863 on Linux x86-64 with compiler 9d7587d8. The 138 main
and 77 fixture cases passed native, ASan/UBSan, Pilot and Wasm.
The run compared 13 million generated operations and 12 panics.
It rejected 80 production mutations and two fixture controls. The
original suites passed 887 core tests with 19 ignored and 261 session
tests with none ignored. All 20 bypasses failed their original tests.
The shared ledger now accepts all eleven Looks rows.

The reviewer verified the two complete rows, all nine other coverage
statuses and the prior fixes. All twelve independent mutations were
already rejected somewhere in the check. The following additions make
the two missing forms of evidence directly reproducible.

### 1. Native continuation across the slice boundary

[The wide-name test](oracle/wide.rs) runs inside the ordinary generated
comparison. The original Rust Names and the native adapter both insert
a 4,294,967,296-byte name. Lookups use its shorter prefix, its longer
extension and its exact bytes. These keys all agree through u32::MAX
bytes. The answer depends on the second window. The fixture compares
answers and work after each lookup, removes the name and verifies the
empty lookup. The native run observed three lookups, four charged
probes including removal, and a longest key of 4,294,967,297 bytes.
The K tests also force a short continuation, an offset overflow and
an unequal first window. Large synthetic positions still test index
width independently of allocation.

### 2. Targeted mutations

[The regular driver](oracle/mutations.py) now seeds D1 through D6 in
order, plus loss of continuation and an incorrect continuation offset.
The six restart edits following M3 are also the reviewer's R1 through R6.
Each change is confined to a production copy. The clean test program
must pass, and the changed program must fail during parity testing.

| Fault | K case exercising the distinction |
|---|---|
| D1 shift equality, D2 rebuild charge | directory_rebuild |
| D3 exact remaining reserve | directory_bounds |
| D4 last legal comparison and exhaustion | directory_odd, directory_rebuild |
| D5 last linear probe | directory_linear |
| D6 odd binary search size | directory_odd |
| Continuation decision and offset | directory_window |
| R1 coalescing at equality | observer_floor_capacity |
| R2 first free slot | observer_capacity |
| R3 retained AnotherHistory | observer_nonmonotonic |
| R4 previous tick | observer_0 |
| R5 absent cursor | observer_absent |
| R6 first minimum | observer_capacity |

### 3. Reproducing the mutation sample

Use `./check.sh scan` for the separate 40-edit sample per file.
[The scan report](mutation-scan.json) records the source, test join
and ordered sample hashes, counts and exact surviving edits. It can
also be assembled from per-file TSVs after verifying the source and
test join. See [the equivalence reasons](mutation-survivors.tsv).
On 9d7587d8 the twelve final samples rejected 466 of 480 with no
timeouts. All 14 remaining edits match the equivalence table by file,
line, original token and replacement. The older track entry remains
as historical documentation.

### 4. Partial and replayed rows

The review reported limited reading depth for these rows and found
no incorrect result there. I followed both remaining production rows
through the log reads and expiry code. K now selects each serial probe
and the returned index for both typed logs. The adapter supplies a
serial at the requested position and lends or drains the selected
range. K also checks presentation serial and epoch advancement.

The previous adapter returned false for `Looks::default().starts_over`
at u64::MAX-1 and u64::MAX. Rust panics when adding two, even in the
game's release profile. The regression failed against the old bridge.
[The reader check](log_window.lsrk) now returns status 2. The adapter
maps it to the original panic. A clear still takes precedence.
[Boundary cases](oracle/edges_log_window.lsrk) include u64::MAX-2,
the two overflows, ties, expired serials, empty and invalid ranges and
the last representable position. Five targeted faults cover the new
logic. The generated differential compares one million cases each for
reads, expiry, advancement and the reader decision.

The [coverage ledger](coverage.csv) keeps looks.rs and publish.rs
partial. Game-specific mutable equality, cloning, release, interpolation,
typed frame storage, Data codecs, shape matching, formatting and projection
handles still require Rust. The seven test rows retain their stated
specializations. The lead-owned shared data files are unchanged by this
group. STALE-BASE.tsv lists no game/core paths.

---

## Prior audit at f871cbfb9

The independent run at f871cbfb9 found two incorrect coverage claims.
I suspended both claims before making changes and committed the
regressions first (3450a6a8f). The current [ledger](coverage.csv)
records two complete sources, two partial sources and seven replayed
test files. The [evidence](evidence.json) covers the production join,
replay and two Rust suites. The mutation scan is a separate command.

## 1. Descending clear serials

After activation, begin 1, clear 10, restore 5, begin 20, clear 21,
clear 5, restore 3, then observe since 5. The old implementation failed
`test_gc_looks_observer_nonmonotonic`. It left a restore at tick 5
in the highest serial slot. The last clear can overwrite a different
slot. `gc_looks_restored` now writes AnotherHistory to the selected
maximum, clears its tick and preserves the last-on-tie rule.

[The direct K test](oracle/edges_restarts.lsrk) checks tag 2 and tick 0.
[The observer comparison](oracle/refusals.rs) makes the same calls to
the original and adapted Observer. The mutation driver removes the
write and requires a replay failure. The original Rust tests also call
the K observer. This restores the complete claim for restarts.rs.

## 2. Held and spare work

The old spare fixture derived a count without calling the production
join. I removed that model. [The membership index](spare_index.lsrk)
keeps the keys in two bitmaps. It validates ranges before editing,
publishes one bank and settles an incremental replay or a full copy
into the other. It retains pending work across delayed settlement and
charges contractions at the user or row boundary.

[Held](oracle/spare.lsrk) supplies edits to the joined index and
checks membership after each successful batch. The replay compares
84 observations harvested from Rust, including the 1,000, 8,000 and
64,000 cases, measurement inputs and the delayed 1,232-work spike.
[Boundary tests](oracle/edges_spare_index.lsrk) check conflicts,
bitmaps, dense and sparse edits, loan bounds and the quarter threshold.
[Fixture controls](oracle/fixtures.py) change the production threshold,
delay and bank switch. The driver requires each edit to occur in the
library and mutates only that library.

This is rung 2 replay of the game inputs and structural work. Wall
clock measurements, general game execution and the integrated typed
store remain Rust. The membership index specializes integer keys
and disjoint insertion or fully present removal runs.

## 3. Floor equality and other mutations

With begin and clear at 5, 6 and 7, a second clear at 7 must succeed.
The next separate clear exhausts the slots. The strict comparison in
M2 caused the second clear to fail before the fix to the tests.
`test_gc_looks_observer_floor_capacity` checks both results and the
surviving serials. The Rust observer comparison requires success
through the second clear. Both this mutation and the E1 write omission
run under `./check.sh`.

| Independent change | Rung 2 test that rejects it |
|---|---|
| M1, maximum tie | observer_tie |
| M2, floor equality | observer_floor_capacity |
| M3, name capacity | names_header |
| M4, equal name length | names_0 |
| M5, negative magnitude | limit_931 |
| M6, exact cap | limit_997 |
| M7, two serials | serial_edges |
| M8, zero fraction | request_endpoints |
| M9, last slot | projection_last |

I ran kmutate on each file in [join](join) with 40 changes per file,
including both new sources. The final per-file samples rejected 426
of 440 with 14 equivalent survivors and no timeouts. The
[survivor ledger](mutation-survivors.tsv) also retains the equivalent
track edit from before the scalar result changed. That replacement
scan rejected all 40. The scans straddled compiler updates 3 and 4.
Use `./check.sh scan` to repeat them. The full check separately runs
targeted faults. ProbeScene reports its two fixture switches separately
from production faults in the Frames counter and Looks birth selection.

## 4. Directory, track failures and shared data

### Borrowed names

The original reserve test failed with TryFromIntError in the adapter
where Rust reported capacity overflow. The native path now uses
[wide positions](directory.lsrk), borrowed static names and bounded
windows of each string. K selects the probe, compares the bytes,
counts work, checks descriptor capacity and specifies the move length.
The [adapter](oracle/adapter/names.rs) allocates storage, lends windows,
copies descriptors and maps error statuses. An edit shifts at most the
tail of the descriptor vector. It copies no name bytes. K also selects
the birth and swap repair for the native publication projection.

[Directory tests](oracle/edges_directory.lsrk) exercise capacity on
both sides of the limit, positions above 2^32, continuation windows,
counter exhaustion, rebuild and projection actions. They use synthetic
positions for the large bounds. The native comparison tests reserve
at usize::MAX and compares panic text and post-failure state. A million
operations per entry also compare native insert, get and remove.

The packed K projection still uses u32-sized loans and can move a
suffix of the packed name bytes. It is an alternative for contiguous
storage. The native Names path no longer uses this representation.
Rust owns live shape mapping, Data codecs, general diagnostic formatting
and projection handles in the partial publish.rs row.

### Track sample and retarget

The old request failed `test_gc_looks_phase_overflow` for 1e20 and
positive infinity. K now reports the debug fixed-point overflow as
action 3, including with fault 0. Scalar reads propagate an overflow
flag. The native adapter translates the failure to the original panic.
[The track cases](oracle/edges_tracks.lsrk) cover the adjacent tick
below the crossing, the crossing, zero elapsed, the elapsed cutoff,
NaN, both infinities and release mode. The panic comparison runs the
two offending phases against Rust Track::at.

The adapter asks K whether it needs the target's finiteness. Only
decision 2 invokes the user-defined predicate and resubmits the result.
K owns duration and fault precedence. Rust retains open value operations,
generic interpolation and integrated frame storage in partial looks.rs.

### Shared data

Looks contains no private base copy. STALE-BASE.tsv listed no game/core
paths. The lead-owned vendor/game/data text and digest files still
differ from game/data. I recorded both under [For the lead](NOTES.md).
The group joins the shared sources in place. It uses Motion's sampling
implementation and adds no private platform math.

## Reproduction

Run `./check.sh build` without Rust and `./check.sh` with the pinned
Rust checkout in RUST_TREE. Both use environment-supplied tools and
scratch destinations. All production K is committed. The harness resolves
Cargo artifacts from JSON, compares regenerated records with committed
data, and requires a failing original test for each individual K binding
bypass. See [README](README.md) for the commands and [research](research.md)
for run details and the two outstanding integration limits.

The final single-archive check at 6ceb72125 passed 138 main and 71
fixture cases, 887 core and 261 session tests, and all 18 bypass
controls. Core ignored 19 tests. The 11 group rows pass individual
ownership checks. The aggregate validator stops earlier on Delivery's
Update 3 compiler receipt. [The lead handoff](NOTES.md) includes the
command and diagnostic.
