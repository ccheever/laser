# Text engine flow handoff

The flow group covers the three assigned paths at Exact3 fa6a2bcc and
Laser 3214567e. Two source rows remain partial at rung 3 and one test
row is replayed at rung 3. No rows moved to complete. No other rung
has a row. The brief counts 1,130 source lines and 65 test lines. The
lead inventory counts each terminal empty field too, giving 1,132 and
66 in coverage.csv.

## What changed

* items.rs now uses the published slot predicates, cell columns,
  TeItem and TeAtomicCell allocation, checked lookups and page FIFO.
  TeItemsOwner retains bytes, ranges, UTF-16 offsets, signed dimensions
  and open boxes. It supplies the descriptor, page ID, position and
  acknowledged release order. Layout executes the last typed drop.
* whitespace.rs consumes the owner descriptor, uses TeSchedule to
  charge and resume work, seals ordered slots and columns, and writes
  layout text and hash. The adapter has no separate payload index.
  Both tests in collapse_normal.rs ran with all 31 input strings.
* The two row commits following the steer are 7eff7c48cf and b2abdc0b87.
  The lead's sources, declarations and vendor files remain unchanged.

## Evidence and limits

The [main evidence](evidence.json) records both pins, host, commands,
vector hashes, Lean sites and linked results. The [additional guards](guards.json)
cover page boundaries, private failure paths and Unicode transitions.
The final differential passed 238 tests per arm with 81 directed
mutations refused. Wasm replay passed 34 exports. The extra guards
passed six tests per arm and six Wasm exports. Lean reported 150
approved and 73 residual sites per portable target, 334 and 203 for
the paragraph owner and 262 and 100 for the item owner. The native
checks include 9,668 byte queries, six retirement traces, eleven
cancellations and 100 matching supplemental values. The release
benchmark and generated comparison ran separately from the main
differential during this handoff. The default command includes the
generated check and private guards.

The [generator](generated.json) compared one million valid cases with
stock Rust and one million malformed sequences with Rust UTF-8
validation. The same control binary rejected 59 skipped calls and
59 replaced outputs across 31 portable entries and 28 owner methods.
It selects the faulty entry at runtime. These checks do not establish
that a separate build returning the correct stock answer for each
entry would always fail. The return audit independently rejects
removal of each of the 31 portable call records.

The [combined check](joined.json) exercises the lead's integrated
adapters. It built 1,431 symbols with 1,496 approved and 941 residual
Lean sites per target. It matched 292 lead and 100 group probe values.
The joint audit observed all 108 expected native returns and refused
each single-return omission. The engine suite includes 81 passed and 7 ignored. Balance
passed 3 and typeset 12. Three ignored engine cases ran separately in
release. Four full Unicode conformance cases require external data
absent from the lane. No full Unicode claim is made.

The ten current [mutation samples](oracle/sweeps) cover 375 changes.
kmutate classified 336 as refused and 39 as survivors. This includes
process failures and time limits. Nine survivors have invariant
arguments in [the equivalence list](mutation-survivors.tsv).
The remaining 30 received tests. Forty follow-up runs exited nonzero
because ambiguous operators were tried individually and one interrupted
whitespace change was retried. Previous samples for changed files are
kept separately. See [the study](research.md) for sampling limitations
and the measured timing regression. The [Cow benchmark](bench.json)
showed the same requested peaks of 0 clean and 6,274 dirty bytes for
both paths. It does not measure total application memory.

## Failures and corrections

The first isolated audit lacked a witness for styles_valid. The first
combined audit lacked one for ItemKind. The two reported diagnostics
were

```text
RuntimeError: missing native K return: te_flow_styles_valid
RuntimeError: missing native K return: te_item_kind_glyphless_interval
```

The joint command now runs the group's paired probe after the lead's
probe. The requested shared probe change is in NOTES.md. First runs
of the guard fixtures and generated driver also reported

```text
[LSR0010] mixing operator precedence classes requires explicit parentheses
[LSR1003] aliasing conflict on `item`: cannot acquire Exclusive access while Exclusive lock (from 495154..495176) is active (Law 1)
error: the crate `exact_text` requires panic strategy `abort` which is incompatible with this crate's strategy of `unwind`
ld: multiple errors: could not parse bitcode object file
error[E0425]: cannot find function `selected` in this scope
```

The fixtures now group the shift explicitly and use a separate output
buffer. The driver matches the stock abort and thin LTO settings and
qualifies the control selector. The first portable fault controls
returned normally on four injections

```text
te_cell_is_empty_inline 4 0
te_cell_is_empty_inline -4 0
te_cell_is_undecorated_empty 12 0
te_cell_is_undecorated_empty -12 0
```

An explicit empty inline now exercises those branches. The sweep
commands with survivors exited 1. The TSV files retain each change,
result, elapsed seconds and original source line. Two non-advancing
mutations initially required manual termination, on whitespace line
61 and store line 37. Retesting under time bounds produced a nonzero
whitespace exit and a store timeout. Neither manual interruption is
counted as a directed test failure.

## Repository checks

The wrapper completed all seven budget categories, all 22 cap tests
and the issue format check, then reported

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.00s.
```

All four commands then passed individually. Reference validation
checked 337 LLP documents and 2,371 references in 66,372 files with
zero errors and zero unchecked references. A full retry of
`npm run check` passed in 38.01 seconds.

## Remaining requests

1. Escaping owner slices are rejected. Rust still supplies borrowed
   strings, typed Items and atomic references, public mutable vectors
   and Cow allocation. The shared columns and item rows also reject
   crossed source endpoints. K preserves these locally.
2. Layout needs to expose stable handles for boxes, alignment,
   ShapeParagraph lifetimes, the real release queue and typed
   destruction. The executor still suspends the host future. A
   generic typed payload probe fails on the pinned compiler.
3. Native owner loans have an i32 maximum and the shared positions
   are u32. The Rust usize domain, giant paragraphs and full panic
   parity remain open. The generator does not close those gaps.

See [the precise lead requests](NOTES.md) and the lane root
BLOCKERS.md for diagnostics and reproducers. The next ownership step
requires a typed loan, stable layout handles and wider positions.
