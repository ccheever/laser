# Independent audit response

The [ledger](coverage.csv) covers six Rust files. Both implementation
files remain partial. The [check](check.sh) records the exact compiler
and Rust versions, measured counts and input hashes in [evidence.json](evidence.json).
The [reproduction instructions](README.md#reproduction) also cover the
separate Rust-free build and the independent mutation sample.

## F2. Store allocation limits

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

## F1. Declared shapes beyond 64 levels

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

## F3. Portable replay

[replay.py](oracle/replay.py) and [camp_replay.py](oracle/camp_replay.py)
check equal column lengths before using ordinary zip. This preserves
the mismatch check on Python 3.9. All Python scripts parsed with the
3.9 grammar. I exercised Python 3.12 on Linux x86-64. I could not run
Python 3.9 or macOS here. The exported checkout used environment tool
and pin settings with the lane root and KPORT unset. The separate
`./check.sh build` also ran with RUST_TREE unset. Cargo dependencies
come from its JSON artifact messages.

## F4. Runtime calls and skipped adapters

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

## F5. Surviving mutations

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

## F6. Generated comparisons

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

## F7. Coverage and shared files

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
