# Independent audit response

The [ledger](coverage.csv) covers six Rust files. Both implementation
files remain partial. The [check](check.sh) records the exact compiler
and Rust versions, measured counts and input hashes in [evidence.json](evidence.json).
The [reproduction instructions](README.md#reproduction) also cover the
separate Rust-free build and the independent mutation sample.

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

The current six-file kmutate run rejected 235 of 240 substitutions,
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
