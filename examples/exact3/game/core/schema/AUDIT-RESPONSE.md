# Independent audit response

The [ledger](coverage.csv) covers six Rust files. Both implementation
files remain partial. The [check](check.sh) records the exact compiler
and Rust versions, measured counts and input hashes in [evidence.json](evidence.json).
The [reproduction instructions](README.md#reproduction) also cover the
separate Rust-free build and the independent mutation sample.

## Review of 03cc742837

The reviewer found no new Rust mismatch. The report confirmed
the six status and rung assignments and left three verification
gaps. The earlier F1–F7, G1–G4 and H1 responses below give the
original reproductions and changes.

### E1. Run the entire check past the Cargo build

I used a clean Git export of 586287aa16 with KPORT and LANE_ROOT
unset, the original game tree supplied through RUST_TREE and
compiler 3214567e. The export contains the shared providers, including
the wire input, and excludes live Content and Game Data. The separate
build with RUST_TREE unset approved 743 sites with 498 residual on
each target. The original 170 vectors matched. All 209 cases passed
on the three native arms and Wasm. The full core join approved
7,441 of 13,367 on each target and exported all 886 public functions
on Wasm. The three direct import tests covered seven native cases
and built on Wasm.

The complete check passed. The unmodified suites passed 887 cases
with 19 ignored in core and 16 with none ignored in Drift. The
alternate entry passed six data cases and one derive_names case.
All 25 instrumented entries detected skipped calls, changed answers
and discarded answers. The comparison covered 21,400,130 inputs,
including one million custom saved runs and 130 extra fixed edges.
Six million scalar inputs had a separate paired encoding check.
All 168 targeted changes and eight Camp changes were refused.
Camp passed 1/1 on both targets and matched 6,300 Pack values and
nine resources. I independently checked both tool hashes, five
artifacts, the imports, the replay and the new [receipt](evidence.json)
against the logs. These are Linux x86-64 results. The macOS run
reported by the reviewer ended during compilation.

I forced the ignored location test separately in both builds. Stock
Rust and the integrated suite each exited 101 at declarations.rs:348
with the same actual core/src/warn.rs and expected
core/tests/declarations.rs. This remains a blocker for declarations.

### E2. Test the unrun substitutions and the caller's dependency on K

I seeded the reported changes against the relevant K tests. The
auditor's unrun script was outside this checkout. The reproductions
below use the described substitutions. The [targeted checks](oracle/mutate.py)
include the six non-equivalent P mutations.

| Site | Observation |
|---|---|
| P1 and P7 | The list with deadlines and a resource at local entry zero after two earlier resources distinguish both errors. |
| P3 | Dropping the initial zero-claim test still passed the three payload cases. The read checks the same immutable root a second time before any output. The tests cover absent and present empty values of kind zero and a stale generation. |
| P4 | Increasing the ceiling by one accepts the first excessive single-page allocation. The adjacent exact 16 MiB case passes. |
| P5 | Dropping the payload guard traps on u64::MAX. The original returns the budget error at byte 12. The mutation test requires this particular overflow on all three arms. |
| P6 | Omitting a derived column from the preceding slot count fails the kinds case. |
| P8 | Skipping the starting index passed all 57 relevant cases before the repair. The new adjacent-supplied case now fails on all three arms under that change. It also checks a computed entry, the end and u32::MAX. |
| N6 | The saturation change passed all 79 relevant tests. The existing saturation test checks both neighbors and the exact boundary. Generation pages already exceed the limit for the only counts that could distinguish these values. |

I repeated P3, P8 and N6 independently in copies of the final
209-case program. P8 failed exactly the starting-index test. P3
and N6 each passed 209/209.

The engine sweep also found that requiring *both* name inputs to
be invalid escaped testing. The new denial case rejects either
invalid input independently and checks an exact and one-byte-short
destination. Both new samples refused 40/40 substitutions apiece.
The [ledger](mutation-survivors.tsv) records the P3 and N6 arguments.
[Sample inputs](mutation-inputs.tsv) retain the earlier pins for
unchanged test sets. The seven equivalent outcomes in the 368 sampled
cases are separate from the independent auditor substitutions.

The new [differential](oracle/fuzz.rs) adds 130 fixed checks and
1,400,000 generated standalone decodes across ten types. Each
compares the exact error or canonical re-encoding with the pinned
Rust API. There are also a million saved-slot and a million supplied-ID
comparisons, alongside the million resource selections. The engine
now streams cold resource digests in the integrated overlay. A
million comparisons include empty inputs and both neighbors of
the 64 KiB chunk boundary. This is a new harness for the described
domains. I have no results from the reviewer's private executable.

The [discard controls](oracle/adapter/fallback.py) exercise each
binding independently. An altered K answer must change a specific
caller observation. Calling K and then selecting the original
Rust body must restore the stock output and fail that same test
of dependence. The test restores the normal overlay before the
unmodified suites run. Separate checks cover the four-game bind,
the structural reader and scalar encode and decode.

G1 remains a disclosed ownership boundary. K checks the budget
before calling Store. Rust Store independently checks the charge.
The normal and deliberately undercharged runs observe K's return
before that second check, which can hide incorrect acceptance.
The open codec and typed page storage remain in the registry row.

### E3. Compare the private inputs by content

The check selects the newest numeric Base snapshot and compares
the three Base inputs used by core with their published bytes.
All three matched 007. It compared each of the eight private inputs
with every one of the 36 files in that snapshot. None are copies of
Base. Game Data and Content inputs retain their separate manifest.
In scratch the same bytes under a higher snapshot number passed,
and changing a single byte in each Base input and each private
input was detected in all eleven trials.

## Review of 549c1a092f

### H1. Use one reader layout throughout the private replay

I reproduced LSR0106 at line 3102 and the three LSR0104 errors at
3275, 3308 and 3319. The live wire and view helpers expected an
absolute cursor absent from Delivery's GDReader. The replay now reads
[fixed inputs](oracle/vendor/README.md) from the last compatible
evidence revision, verifies each SHA-256, and takes the Base helpers
from snapshot 007. The current prelude already supplies scalar and
digits. Older integration revisions obtain them from the snapshot.
No private test reads the live Game Data or Content lanes.

With only this fixture repair overlaid on 549c1a092f and the live
Game Data directory removed, the three-arm replay passed 199/199.
The full current check also runs without that directory. The reviewer
found no differing Rust result. R3 is the already recorded equivalent
saturation change in [rows.lsrk](mutation-survivors.tsv). The private
saturation test covers the limit and its two neighbors. A distinguishing
count fails the page budget before the ratio test can observe it.

### Clean check after H1

The complete check passed from an export of 0fc31172cc on compiler
3214567e with KPORT and LANE_ROOT unset. Both live sibling directories
were absent. The lead supplies the library and published shared types.
Each of the eight private inputs failed its checksum after a one-byte
change. The [receipt](evidence.json) records 202 native and Wasm
replays plus Camp, nine million generated comparisons, 160 targeted
mutations and eight Camp mutations refused, 887 original core tests
passed with 19 ignored and 16 Drift tests passed. The separate
Rust-free and combined builds also passed. This run used Linux x86-64.

### Payload follow-up

The integrated schema now selects resource slots through K. A separate
closed specialization uses the published payload records, validates
kind and generation before reads and distinguishes absence from empty
values. The check compares a million ordinal lookups and a million
payload cases against Rust, including unmodified output on refusal.
The open typed factory, reader and live World are still Rust. Coverage
remains partial for registry.rs.

The first sample found a missing assertion on the absent binding's
fields. The strengthened test checks all three. An exhaustive rerun
refused 61 of 62 changes. The only surviving initialization is overwritten
before any read, as recorded in mutation-survivors.tsv. The six older
files retain their previous 235 refusals and five equivalent changes
under 91ed8193. The new sweep ran under 3214567e. The [combined log](oracle/kmutate.tsv)
keeps the individual results.

## Review of 513a16a27

The second reviewer confirmed the six rows. The earlier cases remain
in the check. I used the Update 5 compiler and Lean checker
for this rerun. The earlier reviews below refer to their own runs.

### G1. Check the planner before the store

The [registry row](coverage.csv) now explicitly says that Rust
repeats the budget check and can hide a K decision to allow too much.
The [control](oracle/adapter/calls.py) records the return code, offset,
reason and bytes written directly at the generated K binding. The
[runner](oracle/adapter/test.py) compares them with the stock public
API for both accepted and refused runs. The budget witnesses include
64 and 65 pairs of empty bounded strings and a table over 16 MiB.

A second run reports zero payload to K for multirow calls only.
The original typed layout still goes to Rust. The control requires
the same final Rust output and a mismatch at the K boundary on every
oversized table. [The receipt](evidence.json) keeps these observations
under `rung3.calls.budget`. Rust still owns the scratch store, custom
typed readers and canonical re-encoding.

### G2. Keep the requested compiler and link on the host

[Tool selection](oracle/toolchain.py) now prefers the explicit compiler
and Exact3 pins from the environment, with pin files as a fallback.
The runner hashes both executable files and checks them again after
building and before writing evidence. A Rust-free build with a stale
compiler-pin file and the selected current compiler passed both targets.

On Darwin the runner tries a small Clang link using the same lld
selection as Laser. If that fails, it asks xcrun for the SDK linker,
sets up a local ld64.lld alias for this run and requires a successful
retry. The same K source and tests run in either case. I exercised
the three control paths with simulated linker results on Linux.
A real macOS link remains unverified here.

### G3. Verify the bytes in the Camp comparison

[The comparator](oracle/camp_history.lsrk) now checks each byte of
the encoded prefix after checking its length. [The replay](oracle/camp_replay.py)
also flips the first and last bytes of an otherwise correct resource
without changing the length. The mutation gate disables the byte check
or changes the Pack label by one byte. Both must fail independently.

### G4. Exercise equality at capacity

The audit's N2 mutation passed all 186 previous cases on all three
native arms. I added eleven [Rust-derived vectors](oracle/values.rs)
for Str with capacities 0 and 4 and Seq with capacity 2, using both
zero-width and one-byte items. They cover equality and one past the
limit, and one below where possible. The four-byte scalar is U+10FFFF.
All 199 expanded cases pass unmodified. N2 now fails rows 140, 143,
147 and 148 on each native arm.

N3 also changes an observable result. A two-node option shape fits
exactly in sixteen words. With eight words the full reader reports
the short workspace at byte 1 after consuming the child. If the child
is missing, it reports end of input at 1. Dropping the last iteration
loses those details. [The private tests](oracle/private.lsrk) cover
these cases and the u32 saturation boundary. N6 is equivalent for
the reason in [the ledger](mutation-survivors.tsv). [The mutation
gate](oracle/mutate.py) seeds N1 through N5 and N7, in addition to
the existing M3 through M5.

### Further registry work

The live `Registration::supplied_ids` iterator now calls K to find
each supplied entry, including after a computed initializer. The
[example](oracle/effects.rs) supplies two resources with a computed
resource in between. The return control forces the first search
to return no slot. The core suite separately exercises the iterator
through its original content initializers. Rust holds the typed
initializers and the iterator's descriptor buffer.

## Review of d3a131274

This review found an incorrect replacement of a registered decoder
and two gaps in how the port demonstrated its behavior. The previous
review is retained below for the original cases.

### F1. Preserve the column's own reader

I added the [public API cases](oracle/limits.rs) first, in 06bb8ddc3.
I ran them against the previous integrated library with and without
the stock reader. Both descending and duplicate PagedMap keys were
accepted as 20 bytes. A Limit of 1001 was accepted as four bytes
and 7 stayed 7. A second invalid row after 7 was also accepted.
When a custom error preceded trailing data, the structural decoder
reported the later error at byte 20 instead of the custom error at 12.

The [adapter](oracle/adapter/read_rows.rs) now uses the K saved-column
lookup and [run planner](rows.lsrk). K handles the zero-row case,
allocation and row-count refusals, and encodes the dense run header.
The byte count crosses the ABI as u64. The original source bytes go
straight to Store::decode_column so the registered reader decides
which values to accept. Only after finish succeeds does the adapter
append the registered encoder's bytes. Rust owns typed decoding,
canonical encoding, the scratch store and its own allocation checks.
Structural K replay is separate and cannot certify arbitrary callbacks.

The repaired probe matches stock Rust. Both key errors are at 24.
The limit refusal is at 12, 7 becomes 6 and 1000 succeeds. A bad
second Limit is reported at 16. A preexisting byte survives every
refusal. The check compares a further million generated saved runs
through the public API in both executables. It checks each result,
error location and message, output bytes and input, and reports the
first differing line. The seed is 0x375d4e31.

An additional factory counter in aa8edbc70 exposed two calls for
zero rows where stock Rust calls the factory once. The empty case
now creates the kind for lookup only. A nonempty run creates a
second kind with its store before checking limits. Both zero-row
outcomes and the nonempty refusal match the reference.

### F2. Derived columns may read resources

[The private replay](oracle/private.lsrk) uses the audit's exact LRD
descriptors. A resource with id 5 satisfies the derived column's read.
Replacing it with a look gives code 6 and indices 2 and 3. The
[mutation gate](oracle/mutate.py) seeds A4 verbatim. It must return
false in all three native modes. The generated registration pool now
includes a derived column with a resource in its own list, a missing
resource, and a resource supplied in another list. The Rust and
integrated [observation programs](oracle/effects.rs) also register
a derived column that reads a resource and exercise it in a real Sim.

A11 affects rows.lsrk at the subtraction in gc_schema_next_value.
This path enters only a parent with a positive pending count. A zero
count immediately leaves that parent, so wrapping and checked subtraction
have identical results. [The equivalence ledger](mutation-survivors.tsv)
records this separately from [the kmutate sample](oracle/kmutate.tsv).

The earlier six-file kmutate run rejected 235 of 240 substitutions,
with zero timeouts. The five survivors are the three earlier truncated
layout checks and two redundant error checks at rows.lsrk lines 75
and 86. The ledger also keeps A11 and the previous sample's unreachable
return at line 104. The first new sample accepted two additional
mutations that continued after a bad string or enum tag. The new
two-row tests preserve the first error on both paths.

### F3. Require the caller to use K's answer

The [binding controls](oracle/adapter/calls.py) compare the ordinary
output of the same program in the original and overlaid libraries.
A small [observation bridge](oracle/adapter/observe.rs) exposes private
calls in both builds. The check restores the integrated library
and removes the example before testing the core public API.
A separate run for each binding alters one
successful return after the generated ABI status check. The program
must exit successfully and the corresponding caller output must
change. A panic or missing observation fails the check. This covers
the audit's layout, owner, cue and name probes as well as read_rows.
The receipt stores the before and after lines.

The [overlay](oracle/adapter/overlay.py) also reproduces the specific
fault. It runs the integrated candidate on a throwaway writer and
returns the original Rust answer. The ordinary output and return
markers match. The injected refusal at 37 disappears, so the result
check must reject that adapter. The alternate data entry independently
injects an End at 37 and requires that error to reach the Opt65 caller.
The original skip controls and positive unmodified suites still run.

## Earlier review of aa1a78cb3

### F2. Store allocation limits

I committed the four counterexamples in [limits.rs](oracle/limits.rs)
before changing the reader. Both oversized tables succeeded in K.
Rust refused both at byte 12 with “table allocation exceeds remaining
input budget”. The successful K calls produced 520 and 16,842,752
bytes respectively.

[rows.lsrk](rows.lsrk) now charges the synthetic generation table first,
then checks the row count and the column table. It accounts for 64-row
pages, slots, alignment, run headers and generation backing. The 64×
limit applies across multiple pages. The 16 MiB ceiling applies even
to one page. K owns the calculation and refusal order. The scratch
adapter asks the store for payload size and exposes its existing offset
as metadata. The calculation models the pinned 64-bit store.

The check compares stock Rust, direct K and integrated registration
for 65 pairs of empty Str<255> fields and 16,448 arrays of 1,024 bytes.
Both refusals must leave the Writer empty. The private
`test_gc_schema_store_limits` covers the limits at equality and across
the boundary, including generation refusal at byte 16, single-page
grace, zero-width rows, row-count precedence and overflowing metadata.

### F1. Declared shapes beyond 64 levels

The original Opt65 input failed at byte 64 and Deep64 at byte 80,
both with reason 7. The declared-type reader now calls the shared
node grammar for each declaration, with parent indices and pending
counts in caller storage. The depth limit on untrusted save headers
is separate. The row reader reserves reason 7 for trailing data with
zero rows. It traverses values without a fixed-depth local array.

The same Rust probe requires Opt65 to round-trip all 66 bytes and the
Deep64 registration to write 65 bytes. The alternate data entry also
decodes Opt65. `test_gc_schema_declared_depth` checks depths 64, 65 and
200 with complete and truncated input on native and Wasm.

### F3. Portable replay

[replay.py](oracle/replay.py) and [camp_replay.py](oracle/camp_replay.py)
check equal column lengths before using ordinary zip. This preserves
the mismatch check on Python 3.9. All Python scripts parsed with the
3.9 grammar. I exercised Python 3.12 on Linux x86-64. I could not run
Python 3.9 or macOS here. The exported checkout used environment tool
and pin settings with the lane root and KPORT unset. The separate
`./check.sh build` also ran with RUST_TREE unset. Cargo dependencies
come from its JSON artifact messages.

### F4. Runtime calls and skipped adapters

[calls.py](oracle/adapter/calls.py) marks a generated binding after its
successful return from K. [test.py](oracle/adapter/test.py) requires
these returns from the actual core and Drift test binaries. The default
suites miss the saved-run reader and the derived capability lifecycle.
A separate example in the same integrated workspace exercises saved
column lookup, read_rows, checkpoint cost, restore and load, and compares
the results with stock Rust.

The check forces each required binding to return before the K call and
requires its return check to fail. It also rejects the stock executable
and a real Rust-only read_rows fallback even though they produce the
correct answers. The separate [typed entry](oracle/adapter/data.py)
requires K acceptance and refusal codes and checks that a Rust-only
repeat of both test binaries produces none. Stock tests remain
unchanged. The extra probe and repeated test cases do not increase the
reported core and Drift totals.

### F5. Surviving mutations

The [private tests](oracle/private.lsrk) cover a descriptor before a
list (M3), excess maker rows (M4) and kind 17 with an otherwise valid
payload (M5). The [mutation gate](oracle/mutate.py) seeds the original
three changes and requires each witness to return false in all three
native modes. Additional tests cover the new allocation and depth
checks and preserve the first failing row for invalid bool and option
tags. A corrupted parent walk is bounded by the node count.

The independent `python3 oracle/check_mutations.py` run sampled 40
changes in each of six files. Of 240 changes, 236 were refused and
none timed out. Three equivalent layout changes reject an incomplete
input earlier and one row change affects an unreachable return.
See the [raw outcomes](oracle/kmutate.tsv) and the [four explanations](mutation-survivors.tsv).
The independent command-exit metric is separate from the strict
three-arm mutation gate.

### F6. Generated comparisons

[The seeded generator](oracle/fuzz.rs) runs inside the check with seed
0x20c3b10d. It compares a million inputs each for typed data, store runs,
layout checking, registration, SimError text and engine denials.
It checks both acceptance and rejection and prints the input on a
difference. Stock Data and registration supply the row results.
[The driver](oracle/fuzz.py) exposes the original private schema routines
in a scratch copy. It takes the denial format arms from engine.rs and
renders the panic payloads without unwinding. Invalid UTF-8 and short
output buffers use the K transport contract. All six counts come from
the run. No serde adapter or platform math is involved.

### F7. Coverage and shared files

Removed all five private game/data copies. [The test join](oracle/audit.py)
uses game/data, the newest published base snapshot and the shared
content helpers directly. No private base file remains in this group.
The lead's change 9caac8d8e removed the parent duplicates. A scan of
all Exact3 coverage tables found each assigned path exactly once.

The data test row stays partial at rung 2. Rust hydrates the generic
types and owns Sim persistence and world hashes. Gauge and Camp have
specialized differential replays. The declarations row still depends
on live history and the missing authored source location. The registry
and engine notes identify open callbacks, live storage and typed loans.
