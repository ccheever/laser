# Looks audit response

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
