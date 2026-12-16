# Text engine flow handoff

The flow group covers the three assigned paths at Exact3 fa6a2bcc and
Laser 3214567e. Two source rows remain partial at rung 3 and one test
row is replayed at rung 3. No rows moved to complete. No other rung
has a row. The [coverage table](coverage.csv) counts 1,130 source lines
and 65 replayed test lines. The merged lead inventory now accepts
these physical counts.

## Independent source endpoints

* In cd8e98fba7, the collector adopted te_mapped_item_add from
  shared/mapped_sources.lsrk. A reversed source pair can no longer
  bypass checks on the byte span, tag or payload. Native-width
  exceptions are applied in order with one lookup per page.
* In 3cddcc5fd3, the paragraph seal adopted te_mapped_column_push.
  A separate K session retains Flow's optional source and style
  columns, including edits through te_mapped_column_change. Rust
  passes bounded pages, retains a handle, length and flags, and
  drives comparison, cloning and public Debug formatting. The
  builder and its paragraph scratch can drop immediately.
* The shared endpoint request is resolved for both rows. The
  [remaining ownership requests](NOTES.md) still prevent promotion.

## Audit revision

The [audit response](AUDIT-RESPONSE.md) describes the two wrong results,
their failing fixtures and the repairs in c14470a882 and 380ffcffc0.
The owner preserves the stored break bytes on clone. Compaction treats
a reversed range as empty. Both errors reproduced before the changes.
The generated test now includes one million additional cloned graphs.
Changing only the second K call's output bytes or length must affect
the public answer. Returning the Rust answer after the probe fails
this control. The separate [2 GiB run](large.json) matched stock for
both borrowed and owned results.

## What changed

* In items.rs, TeItemsOwner owns box payloads, atomic alignment,
  native-width source and style exceptions, and the release page
  lengths. The descriptor no longer asks Rust for node or paint data.
  The Rust adapter dropped a second, paged copy of the item vector.
  See commit faba23f28e.
* In whitespace.rs, TeFlowOwner requests the next input, the plain
  probe and completion. Its window method scans for a borrow and
  revisits transparent bidi controls after resolving adjacent spaces
  across bounded UTF-8 loans. The window method uses u64 cursors.
  Both tests in collapse_normal.rs ran with all 31 input strings.
* No lead files, vendor files, stock tests or compiler sources changed.
  The explicit return controls are in commit 8ff1137c01 and the
  extended whitespace witness is part of the whitespace change.

## Evidence and limits

The [main evidence](evidence.json) records both pins, host, commands,
vector hashes, Lean sites and linked results. The [additional guards](guards.json)
cover page boundaries, private failure paths and Unicode transitions.
The current differential passed 263 tests per arm. All 92 directed
mutations failed comparisons with no reuse. The two [published sibling
tests](mapped.json) passed on each arm and on Wasm with six
approved sites and zero residual sites per target. The K-only check
also passed all 15 committed audit tests per arm without a Rust tree.
Wasm replay passed 34 exports. The extra guards
passed six tests per arm and six Wasm exports. Lean reported 150
approved and 73 residual sites per portable target, 385 and 231 for
the paragraph owner and 360 and 123 for the item owner. The native
checks include 9,668 byte queries, six retirement traces, eleven
cancellations and 805 matching supplemental values. The default
command includes the generated check and private guards. The release
benchmark and joined check are separate commands.

The [generator](generated.json) matched stock Rust on one million
valid cases and another million cloned graphs. Both normal-collapse paths
and the item decoder rejected
one million malformed sequences. It also checked 2,078 alignments,
including raw NaN payloads, and 39 overflow cases in each of two
builds with opposing overflow and debug-assertion settings.

All 66 entry controls rejected a skip and a wrong post-call result.
For each entry an independently linked selector masked a one-bit
challenge with a stock answer. The control detected all 66 masked
faults. The 31 portable and 35 owner entries include internal
methods without a matching Rust signature. For those the test uses
the status, ordinal or length of the corresponding stock operation.
It changes the scalar return and preserves writes to borrowed output
buffers. The return audit separately refuses removal of each of
the 31 portable records. Three additional controls alter the
successful map_read output at the source start, source end or style.
Each triggered the required comparison failure. Separate controls
still detect changes to the dirty fill byte and length.

The [combined check](joined.json) exercises the lead's integrated
adapters. It built 1,572 symbols with 2,225 approved and 1,250 residual
Lean sites per target. It matched 325 lead, 805 flow and 316 break and page
probe values. The joint audit observed 161 native returns. It refused
the omission of each of the 160 required entries. The additional
te_hidden return is outside that manifest. The engine suite includes
81 passed and 7 ignored. Balance
passed 3 and typeset 12. Three ignored engine cases ran separately in
release. Four full Unicode conformance cases require external data
absent from the lane. No full Unicode claim is made.

The ten [mutation samples](oracle/sweeps) cover 375 changes.
Only store, item_owner and owner changed. Their new seed-1 runs
refused 37, 33 and 37 of 40 changes respectively without timeouts.
The other seven reports match their pinned inputs. The total is
355 refusals and 20 initial survivors. There are seven documented
[equivalence arguments](mutation-survivors.tsv) and 25 nonzero
[follow-ups](oracle/sweeps/recheck.tsv) including multiple operator
positions and a historical whitespace retry. A full replay rejection
can include a process failure. The owner fast passes recorded
[66 distinct native panics](oracle/sweeps/native.json).
See [the study](research.md)
for limits and the measured timing regression. The [Cow benchmark](bench.json)
showed the same requested peaks of 0 clean and 6,274 dirty bytes for
both paths. These exclude the paragraph and item arenas.

## Failures and corrections

Before adopting the shared calls, test_te_item_mapped_endpoints and
test_te_seal_mapped_byte_checks each failed once. The previous raw
pushes accepted bad metadata with a backwards range. Both fixtures
now pass. Directed mutations also restore the unchecked seal and
change its byte bounds to confirm the tests fail.

The first owner mutation runs could count a link failure as a refusal.
The fixed driver expected the original `_laser_host` symbol prefix,
but each mutant generated a different module hash. These results are
superseded. The driver now checks the complete generated binding
after normalizing its identifier, renames that identifier in the
temporary library and reindexes the archive. Uncertain links go to
the full replay. Follow-ups exercise page registration, copied bidi
and empty-inline rows, exact bounds, and allocation of wide exceptions.

The combined inventory initially omitted itemize/buffer.lsrk. The
wrapper adds its manifest entry only in scratch. The next combined
audit reported `missing native K return: te_parts_index, te_parts_last_index`.
A new paired probe initially stopped in stock linebreak.rs at line 363
with `called Option::unwrap() on a None value`. Stock keeps an empty
tail page after removing row 257. The probe now asserts that empty
tail, pops again and compares the prior page on both builds.

### Earlier runs

This audit rerun first stopped the optional combined check at
`AssertionError: .../text/engine/src/bidi.rs`. Bidi records physical
lines for three files, and the lead counts an additional terminal
field. An earlier scratch wrapper translated this difference. The lead
now handles physical line counts, so the translation was removed.
The first K-only attempt built the modules, then stopped at
`TypeError: run() got an unexpected keyword argument 'failure'`.
The wrapper now accepts the test reporter's flag and rejects any
requested failure. The rerun passed 15 tests per arm.

After the line count correction, the combined suites passed but the
return audit reported `missing native K return: te_break_allows,
te_break_push, te_lb_unpack`. A scratch-only test now compares the
token stream and break decisions of the two private cursors after
the original suites finish.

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

The new overflow harness initially lacked the Cargo build output
directories. The shared command stream also included progress messages.
The diagnostic and the three first failed stock controls were

```text
error[E0463]: can't find crate for `exact_text`
error[E0463]: can't find crate for `exact_layout`
JSONDecodeError: Expecting value: line 1 column 5 (char 4)
SyntaxError: closing parenthesis ')' does not match opening parenthesis '{'
RuntimeError: challenge missed paragraph.properties: reached 39 1 1
42 0 reached 42 0 0
RuntimeError: challenge missed paragraph.ingest: reached 37 0 0
```

The driver now extracts the dependency paths from Cargo's artifact
messages. Its stock witness checks every source span, observes the
counter before resuming the first yield and requires an unscheduled
job to finish on the first poll.

The first request-driven adapter looked up a mode too early. Plain
text with no style table is accepted by the original Rust. The
standalone probe and initial generated control build reported

```text
assertion failed: self.collector.0.borrow_mut().descriptor(0, i.try_into().unwrap(), mode,
        &mut row).unwrap()
error[E0425]: cannot find value `a` in this scope
error[E0425]: cannot find value `b` in this scope
te_cell_ch 1 -6 injected 1
first mismatch (case, seed, input) (0, 0, "") panicked at adapter/items.rs:547:72:
called `Option::unwrap()` on a `None` value
```

The plain probe now reads only the item descriptor. The adapter
fetches a style on a normal item request. Seven empty-table cases
exercise the distinction. The control script matches the typed
stock call specifically. A subsequent control reached a seeded
fault before installing its panic handler. The handler now precedes
every case and the expected comparison exit is still required.
Only Rust inputs changed in these corrections. The generator,
controls and linked stages were rerun separately. Their counts
matched. All 344 commands in generated.json matched the final
successful stages. One manual retry of ./overflow yes exited 101
because the last build was for overflow-checks=no. Rebuilding for
each setting as in check.sh passed 39 cases each.

## Repository checks

The endpoint revision passed the complete wrapper in a separate
source copy. It reused the 92 fresh directed results recorded in
evidence.json. The generated, guard and shared source reports matched
byte for byte. Rung 1 and rung 3 matched exactly. Rung 2 differed
only in command history and the list of reused mutations. The 2 GiB
check also passed again. The existing benchmark's source hash and
compiler pin still match the portable Cow path.

The first endpoint `npm run check` passed the budgets, all 22 cap
tests and issue format, then reported

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

The standalone `python3 ref-check` passed with 337 LLP documents,
2,549 references in 83,009 files, zero errors and zero unchecked
references. The full `npm run check` retry passed in 43.26 seconds.

### Prior wrapper runs

An earlier wrapper run completed all seven budget categories, all 22 cap tests
and the issue format check, then reported

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.00s.
```

All four commands then passed individually. Reference validation
checked 337 LLP documents and 2,371 references in 66,372 files with
zero errors and zero unchecked references. A full retry of
`npm run check` passed in 38.01 seconds. The previous revision passed
in 39.37 seconds with 22 cap tests, 337 LLP documents, 2,371 references
and 66,391 files. It reported zero errors and zero unchecked references.

The first audit-revision wrapper run passed all seven budget categories,
22 cap tests and issue format, then hit the same reference timeout at
60.02 seconds. The independent `python3 ref-check` passed with 337 LLP
documents, 2,475 references in 74,417 files, zero errors and zero
unchecked references. The full `npm run check` retry passed in 28.02 seconds.

## Remaining requests

* For the 787 physical lines of items.rs, K needs a checked loan over
  a live typed prefix. Rust keeps one contiguous Item view, text and
  publicly editable Flow vectors. The exact authored percentage is
  opaque. Clone, debug presentation, projection and the last layout
  hold still involve Rust.
* For the 343 physical lines of whitespace.rs, K needs to hand off
  initialized UTF-8 storage to Cow and ShapeParagraph with a matching
  deallocator. Rust still constructs those objects and polls the host
  future.
* Native loans stop at i32::MAX and shared byte indices at u32.
  Windowed normal collapse and wide source and style storage address
  part of this gap. Giant item arenas, paragraph publication, allocation
  failure and panic parity across all paths remain open. The multi-gigabyte test
  covers only normal collapse.

See the [lead requests](NOTES.md) and [compiler probes](BLOCKERS.md).
The next step requires typed loans and a layout ownership interface.
