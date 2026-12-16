# Session waits audit response

The independent review found gaps in the checks. It reported no
difference in returned answers. I kept observed.rs complete at rung 2
and the four other coverage rows at their reviewed status. The
[coverage table](coverage.csv) now spells out the type and error
projections in the observed adapter.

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
14 modified programs failed. The current check retains the refused IDs at 91ed8193 while the
corresponding files, vectors, tests and audit edits are unchanged.

A larger kmutate sample exposed four more gaps. `test_ses_alias_limits`
uses an alias whose target ends one byte outside the pool, then an
exact fit, then a short and exact publication buffer.
`test_ses_loan_limits` checks the slot binding buffer with zero and one
available rows and verifies that a refusal publishes nothing. It also
checks malformed names. I split out the scalar index test so that a
short lowering table cannot hide a missing reserved-index check. The
test passes the largest u32 count without allocating a 4 GiB array.
Each of these four guard deletions failed a separate replay after the
changes. [Mutation results](oracle/mutations.tsv) and
[the equivalent cases](mutation-survivors.tsv) cover the final sample. Of 293 mutations,
291 were refused. There were no timeouts. The only survivors are the
two equivalent changes the reviewer confirmed.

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

With compiler 3214567e the pre-edit check reproduced the 143 portable
passes. After changes, the build with RUST_TREE unset and the full
check each passed 149 tests on all four targets. The version 2 report
checked every test name, the path and the complete entry status. All
21 vendored base files matched snapshot 007. The new mutation runs
rejected all 80 changes to compile and snapshot after three added
boundaries. The [manifest](oracle/mutation-pins.json) keeps per-file
source and rendered-test digests and compiler pins, plus the digest
of the ledger. The [evidence](evidence.json) separates those results
from the 213 sampled changes and 14 reviewer edits retained at 91ed8193.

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

The full check rebuilt the CLI and finished both Cargo runs. All 32
test targets matched the stock counts and individual failing names.
There were 446 passes, 11 failures and 73 ignored tests. The ten wait
units, three engine CLI cases and 14 host-engine tests passed. The two
separately invoked browser tests also passed. Cargo returned 101 and
the full check returned 1 for the eleven existing failures. No rung 3
credit is claimed. [The report](REPORT.md) and [evidence](evidence.json)
retain the failure excerpts.

The benchmark median for 20,000 presentation decisions was 3.923 ms
in Rust and 4.601 ms through K. See the report for allocation counts.
[All nine timing pairs](oracle/samples.csv) are retained. The dedicated
iOS case requires a simulator unavailable on this Linux host. The
Contract driver entry is still absent in the merged K sources. See
[the two remaining capabilities](BLOCKERS.md).
