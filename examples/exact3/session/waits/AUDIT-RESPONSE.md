# Session waits audit response

The independent review found gaps in the checks. It reported no
difference in returned answers. I kept observed.rs complete at rung 2
and the four other coverage rows at their reviewed status. The
[coverage table](coverage.csv) now spells out the type and error
projections in the observed adapter.

## H1. Current compiler and mutation inputs

The [runner](oracle/mutate.py) now verifies the compiler pin, each
implementation digest, the shared records, the vendor tree, the source
order, the replay scripts, the vectors and tests, the joined candidate
and the mutation ledger. The old manifest could reuse a sample across
compiler changes. It lacked those inputs, so I ran all five samples
on 3214567e. The [manifest](oracle/mutation-pins.json) and
[evidence](evidence.json) record the actual pin, samples and commands.
A subsequent unchanged checkout checks the hashes and reuses the rows
as required by the coordinator. A missing or corrupt ledger fails.
In a separate copy I changed the pin, shared record file, a vendor
file, a script, a private test, a valid presentation vector and a
source individually. Each requested a sweep. I stopped these probes
at dispatch to avoid repeating the samples. A blank vector failed
parsing and a changed ledger failed its digest check.

Each sample uses seed 41, 40 faults and two jobs. The fast stage builds
and runs the direct K tests for the file against the committed answers.
A survivor then runs the full small replay, including indirect calls.
Compile, condition and snapshot each refused all 40.
Observed and schedule each refused 39 of 40. No run timed out. On observed line 47 equality has already returned.
On schedule line 46 the lookup never inspects the region flag.
See [the three equivalences](mutation-survivors.tsv).

I added the fourteen second-round edits A01–A14 to the
[targeted replay](oracle/audit.py). A09 changes checked subtraction
to wrapping subtraction. [The offset test](oracle/observed_tests.lsrk)
exercises equal and increasing offsets and refuses decreasing offsets
before the subtraction. The other thirteen edits must fail. The same
replay checks both earlier equivalent edits explicitly as E01 and E02.
It refused 27 edits, with just A09, E01 and E02 equivalent. E01 and
E02 repeat the two sampled survivors.

## H2. Effect of a successful K result

The earlier call counters could accept the reviewer's F1 adapter. It
ran K and returned the original Rust answer. The new
[control](oracle/reference.py) alters results in scratch bindings
after successful calls. For paths and paths_table it changes a positive
path count to zero. For observed it clears live slot bindings. Both
operations preserve the success status. The other entries receive a
one-byte refusal on success. A scoped selector limits injection to the
entry under test. Every trial must reach the change and return different
public answer bytes.

The paired discard trial makes the same change, runs the whole adapter,
throws its answer away and returns the original Rust result. It must
recover the reference bytes with the original call count for that
entry. These pairs and the older skip and substitution controls run in
the native stage. See `rung2.native.result_controls`.

I independently changed the adapted paths_table in a scratch driver
to call K, discard the answer and return the original Rust result.
I repeated this for observed in another driver. The new check stopped
with `('paths', 'K result not used')` and
`('observed', 'K result not used')` respectively. The unchanged
adapter passed all nine pairs.

## H3. Exit status and the unfiltered suite

The full command compares the adapter with the [control](oracle/stock.json).
[The comparator](oracle/gates.py) checks every target, including both
empty documentation targets, every failure name, pass, failure and
ignore counts, wait unit count, completion status and separate browser
results. A renamed failure, missing target, additional failure, aborted
run, missing wait unit or missing browser target must all be rejected.
The command returns zero for a complete match. Cargo status and
`passed_gate` remain separate. Existing failures still block rung 3.

The fresh stock run returned Cargo status 101. The full check from a
clean export exited 0. Both runs had 446 passes, 11 identical failures
and 73 ignored tests across 34 targets including the two doc targets.
All ten wait units, three engine wait cases and fourteen dependent tests
passed, as did both separately selected web cases. In a separate copy
of these results I changed one failure name while preserving all counts.
The evidence writer exited 1 and reported the new and missing names.
The genuine result had `matches_stock=true` and `passed_gate=false`.

## Scope of the review

The reviewer found no answer differences on 1,888 edge cases or
1,000,000 generated trials. Those were the reviewer's inputs. The
lane's own comparisons are described below. Sorted insertion of
distinct paths can take quadratic time in reverse order. The sample
timing for presentation decisions does not measure path insertion.

The K snapshot interface now retains a typed SesRequest and validates
its operation, serial and capacity along with the other completion
fields. Tests cover invalid operations, short and exact capacities,
cancellation, stale and repeated replies and incorrect loan lengths.
All 21 base copies match snapshot 007. The [coverage table](coverage.csv)
keeps the Contract calls and simulator case partial.

## Earlier audit

## G1. Two accepted mutations

I reproduced M12 and M13 individually. The earlier native replay
returned success for each modified program. Both now fail
`test_ses_load_limits`. The test uses projected instructions because the
Plan decoder normally rejects an invalid derive index before the walk.

* M12 changes `ix>=n` to `ix>n`. The one-row table admits index 0 and
  rejects 1 and 2. The same test exercises the slot, resource and
  mutation limits. A refusal must return the expected status.
* M13 makes opcode 54 a refused resource read. Both resource demands,
  54 and 55, must pass without publishing paths. Their neighbours 53
  and 56 must produce the named resource refusal. The previous named
  refusal tests remain in place.

[The reviewer replay](oracle/audit.py) applies M01 through M14 to the
joined program one at a time. It first runs the unmodified copy. All
14 modified programs failed.

A larger kmutate sample exposed four more gaps. `test_ses_alias_limits`
uses an alias whose target ends one byte outside the pool, then an
exact fit, then a short and exact publication buffer.
`test_ses_loan_limits` checks the slot binding buffer with zero and one
available rows and verifies that a refusal publishes nothing. It also
checks malformed names. I split out the scalar index test so that a
short lowering table cannot hide a missing reserved-index check. The
test passes the largest u32 count without allocating a 4 GiB array.
Each of these four guard deletions failed a separate replay after the
changes. See [the current results](oracle/mutations.tsv).

## G2. Returning the correct answer from Rust

The original eight early-error controls remain. A ninth covers the
packed-table path entry used by compilation. The check also
builds the original Rust functions in a separate namespace and injects
each one as a replacement in the adapter. Two joint substitutions replace
paths and observed, first as in the review and then with the table
entry included as well. The harness requires the same
answer bytes for each replacement. A change to stdout would invalidate
the experiment.

[The harness](oracle/reference.py) instruments a scratch copy of the
compiler-generated bindings. [Counters](oracle/calls.rs) advance after
a successful FFI call and status check. For each replaced entry the
matched K counter must fall from the baseline. This also fails if the
adapter already returns the original Rust answer and the replacement
therefore removes no calls. The normal and substituted counts are in
`rung2.native.rust_substitutions_refused`. The two compile entries
share the read operation, so replacing only the public entry still
leaves the direct private admission probe. The check now also requires a drop in the raw
source, draft, augmentation, type resolution and publication calls
for both compile substitutions. Replacing paths, paths_table and
observed together reduced the two counts from 40 and 27 to zero.

## G3. Reproducibility and load

The reviewer saw one failed unchanged copy and could not reproduce it.
I could not establish the original cause. Mutation runs now use their
own workspace and per-candidate output and temporary directories.
They read the shared record source directly without rewriting it while
Cargo is building. The native driver gets 60 seconds. A timeout fails
the stage, including when kmutate would otherwise treat the failing
command as a rejected mutation. A missing baseline or incomplete
sample also fails the stage.

The version 2 report checks every test name, the path and the
complete entry status.

## G4. Generated comparisons

The native generators count completed checks independently. The
private offset-table corruption checks are explicitly separate from
the differential. The [wait workload](oracle/workload.rs) sends the
same seeded inputs through two separately linked executables. The
original records its ordered answers before the adapted workspace
is built. The second program compares each record and requires EOF.
This keeps the Rust observation decoder on the control side.

The comparison covers lookup against the original private derive
function, plus a million calls apiece to paths and observed. It checks
the returned vectors and exact refusal strings. Inputs include live
and damaged plans, repeated and missing names, prefix and Unicode
lookups, duplicate and absent state paths, malformed and extra values,
and mutation reads. A disagreement reports the trial, plan, exact
byte change, names, paths, values and both answers.

Two additional million-input checks compare raw file reception to
Rust Read::read_to_string and the complete augmented source and name
table to the original insertion block. Eight filesystem cases compare
the public diagnostics. The instruction generator adds six explicit
floating-point cases and checks non-NaN values by bits.

The separate [Plan codec test](oracle/damaged.rs) uses five images,
including a minimal Plan, arithmetic and alias derives, a mutation,
nested bounded lists and an enum record. It compares error text and
re-encodes each accepted result. This check is distinct from the
public wait comparisons.

The Rust and adapted runs agreed on the following counts and every
individual answer. The wait workload included 19,867 changed inputs.
The codec comparison used 200,000 inputs per source image.

| Operation | Successful | Missing or refused | Differences |
|---|---:|---:|---:|
| Derive lookup | 580,518 | 419,482 | 0 |
| paths | 373,604 | 626,396 | 0 |
| observed | 295,635 | 704,365 | 0 |
| Plan codec | 15,848 | 984,152 | 0 |

## G5. Cargo and timing

[The report](REPORT.md) and [evidence](evidence.json) retain the
Cargo results and failure excerpts. [All nine timing pairs](oracle/samples.csv)
are retained. The iOS case requires a dedicated simulator unavailable
on this Linux host. The Contract driver entry is still absent in the
merged K sources. See [the two remaining capabilities](BLOCKERS.md).
