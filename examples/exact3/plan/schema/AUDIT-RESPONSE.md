# Response to the audit of the complete build row

The four assignments keep their audited rungs. The [coverage note](coverage.csv)
now distinguishes the diagnostic and generated-source comparisons.
The [clean run](evidence.json) passed 100 commands on 3214567e.
The 18 million generated comparisons included 410,401 schema refusals.
After the extra cases the new diagnostic sweep refused 38 of 40 edits.
In total, 712 of 729 were refused and 17 have equivalence arguments.
The current [research](research.md) also records the separate repository
wrapper timeouts and the results of running each component directly.
Prior audit responses follow this one.

## G1 — preserve refusal causes

[observed] The first stock/overlay driver comparison failed on field_bad
with “format: unknown codec `bad`” versus “schema refusal -5”.
[The K diagnostic](reason.lsrk) now decodes rejected names and emits
the original cause in validation order. The adapter relays the UTF-8
and the operation selected by K. The 129-table codec limit comes after
the three collection writes. A new file comparison first found all
three missing on the hosted side. The repaired path matches stock.

[The driver](oracle/probes.py) compares panic causes, Cargo events and
published files against the real build binaries. It also omits the K
diagnostic or changes its bytes and requires a different result.
[The replay](oracle/diagnostic.py) uses 109 stock answers including
the mixed-error regressions. The native harness probes exact space
and one byte short. A separate check runs the small cases on all
three backends. [The generated comparison](oracle/grammar.rs) checks
the cause on one million inputs including success with no message.

The contract compares the message that build.rs supplies. It removes
compiler locations, backtraces, assertion value dumps and library
suffixes after the three read, parse and shape expect messages.
The read failure comes from the host call. The 29 source sites do
not imply 29 separately reachable errors. For example, split always
produces at least one substring for the “a type” expect. Typed schema
validation already established the array for “format declares tables”.

## G2 — compare the generated format module

[The product checker](oracle/products.py) examines the actual format.rs
files assembled with the Rust companions. The pin has 546 public
items in stock and 538 in the overlay. The comparison accounts for
nine stock Rows items supplied through the separate bridge and the
additional Opcode::name. It matches public kinds, names, multiplicity,
88 typed constant values and 137 struct and enum definitions on the
pin. The same tests run on all ten accepted cases among 86 real
build variants. The digest changes across variants. Source bytes,
comments and method bodies differ. The unmodified Rust suites exercise
the pinned implementation. Faults changing FORMAT_DIGEST, renaming
each_code and changing a field's type must all fail. The optimized
build comparison also checks those products outside the timed interval.

## G3 — bind the fault records to the running compiler

The historical TSV contains 609 edits for the 17 files called out
in the audit. I repeated all 609 on 3214567e. The same 594 were
refused. The 15 others have individual [equivalence arguments](mutation-survivors.tsv).
Driver and handoff keep their separately hashed 80 refusals on the same
compiler. The first reason sweep left seven changes. I added cases for a valid
header reference preceding a bad codec, numeric and literal defaults,
an object in place of a list, the u32 version limit and a malformed
enum container with a bad version. Two conditions are equivalent.
The first extension must have its flag set, and the general failure
pass repeats the same ordered checks as the later error groups. The runners
use a fast K stage, two workers at most and at most 40 edits per file.
[The gate](oracle/check.py) checks the source pin and SHA-256 of the
running binary before accepting local records. A platform change
requires a matching local sweep and comparison of every stable TSV
field. Timing is excluded. A missing or stale record cannot pass
as a current one.

# Response to the closed third audit

The independent audit of 3b5476346 found the previous six issues fixed.
This round covers its four remaining findings. The coordinator retains
the independent verdict. The new runs are local to macOS arm64. The [receipt](evidence.json)
records 91 commands at 8ab742c86 with compiler 9d7587d8. The separate
Rust-free emit passed and the archive stayed clean. [Research](research.md)
records the coverage, earlier failures, timing and allocation counts.

## R3-1 and M4

[The stock build comparisons](oracle/validate.py) and
[the native K replay](oracle/refusals.py) now include 0..=0, 0..=1 and
1..=0 with a second number parameter. Only the descending range is
invalid. The same pair of harnesses accepts an opcode operand of type
enum:Stdlib and refuses the undeclared type as a table field. The M7
and M8 mutants must each fail a validation probe. The check records
the first failing test in [evidence](evidence.json).

[The small K cases](oracle/small.lsrk) check the ASCII lowercase boundaries
including z and the bytes immediately outside a through z. M4 now fails
the K replay as well as the exhaustive Rust comparison. For M15 the
parameter grammar already rules out a leading backslash followed by
anything except a quote. The default check now calls plan_schema_quoted.
The direct replay tries both bytes independently. A mutation dropping
the second comparison must fail without relying on grammar reachability.

## R3-2

[The Rust harvester](oracle/harvest.rs) records both the scalar false
table with a null opcode extension and the same input with a false
extension. The first panics when Rust tries to install an opcode list
on the scalar. K returns status 2 and leaves the result word untouched.
The second produces the reference digest. Both fixtures run in the full
and short replays. Dropping the explicit null branch is mutant M16.

## R3-3

[The binding probe](oracle/probes.py) now checks the answer as well as
the call. It modifies the scalar result or the output slice after a
successful call while preserving the original invocation. An unchanged
adapter answer fails [the probe](oracle/bypass.rs). Each operation also
runs with the original call omission. A negative control substitutes
the stock Rust digest. A second calls K, discards the Pascal result and
returns the stock Rust spelling. The probe requires the latter control
to fail specifically at the discarded Pascal answer. The initial probe
used a bit flip on remaining length. Changing two to three preserved
the nonempty predicate, so the probe now changes the count to zero.

## R3-4

I added the 33-byte, width-seven loan to [the row tests](oracle/rows_test.lsrk)
before changing K. The native runner printed test number 2, the new
test_plan_schema_ragged. The fix in [rows.lsrk](rows.lsrk) materializes
the longest whole prefix, as Rust chunks_exact does. The decoder still
rejects an incomplete wire section. The regression checks all four rows
fit, the last cells are correct and the next cell stays untouched. Lengths
six, seven and eight straddle the first row. [The generator](oracle/grammar.rs)
also compares the adapter's actual mutable vector against the Rust rows
body for lengths zero through sixty at width fifteen.

## Additional coverage and ownership

The sweep found more uncovered cases. The final tests include two
directions of invalid descriptor comparison, unequal row counts, a
ragged descriptor, nonboolean component flags and unknown defaults
for a quoted parameter. The reruns include every join using the changed
fixtures. The [survivor ledger](mutation-survivors.tsv) explains the
remaining behavior-preserving changes.

I refreshed the four files listed for plan/schema in STALE-BASE.tsv.
All four already matched snapshot 006. The check prints and verifies
the snapshot of all eight files, with published hashes for plan-only
copies. Compiler update 4 removes the old Wasm arena build exception.
[Store checks](oracle/store.js) now require successful compilation,
unchanged inputs, correct cells and no writes on insufficient credit.

[The typed digest encoder](value.lsrk) accepts scalar and container
nodes from the Rust Value interface. It builds the table envelope and
encodes the JSON in K. The host lends tags, numeric bits and string
bytes. There is no Rust serializer in that path. The build adapter
also uses the validated K index instead of a second serde parse. Rust
still projects that index for the companion generators. The initial
overlay removed every derive and failed because collection and account
read Vec<Field> from collection.json. The overlay now keeps Field's
Deserialize for those two consumers. Rust owns the file operations and retains the unrestricted mutable Vec loan in Rows.
[Coverage](coverage.csv) separates those two partial files from digest.

---

# Schema response to the second independent audit

[Coverage](coverage.csv) remains at rung 2. Rust owns the mutable vector,
file operations, and part of the conversion between typed values and
bytes. Three sources are partial and the test file is replayed. The Linux
reviewer confirmed the previous link fix. The local checks below ran on
macOS arm64. The coordinator's final review is outstanding.

## F-S5 — Unicode 18

The initial [edge test](oracle/edges.rs) found 21 differences in 1,112,064
scalars. The first was U+0277, which stayed lowercase instead of becoming
U+A7DD. Commit 87f813dc6 added the failing vectors before the fix. All
eight vendored dependencies now come unchanged from base snapshot 006.
The full check compares Pascal conversion and both scalar case mappings
against the executing Rust toolchain for every Unicode scalar. The K
fixture checks a three-byte result and a two-byte destination.

## F-S6 — underscore-prefixed enum declarations

The old generator accepted a number and an empty list as underscore
enum definitions. It also rejected a valid reference with status -5.
The Rust build rejected the first two and generated the third. The
accepted fixture adds a field on the last extension table so it preserves
the separate collection generator's layout. Changing a collection field
instead had failed an unrelated assertion in collection.rs.

[Generation](generate.lsrk) now validates the full declaration map.
Prose removal happens for hashing. [The schema cases](oracle/validate.py)
run the stock build and K on the same documents. The [native emitter](oracle/emit.rs)
also checks that compatibility output contains the enum declaration.
The hosted build restores all five Cargo change notifications and grows
its scratch on a capacity refusal.

## F-S7 — constructed Values and depth

The old adapter panicked at nesting 125 and 126 in a table and 128 in
a constructed Value. These cases expected 662b6b3e5b5535fc,
379821215507c620 and 0b90a248fc540a73 respectively. The new bridge
accepts compact, sorted serialization of an already constructed Value.
K checks structure using caller scratch and temporarily stores parent
links in the token index. The table envelope no longer consumes the
raw parser's depth budget. The independent source parser keeps Rust's
127-container limit. The edge program compares all three operations
at 11 depths through 512. The direct K probe checks depth 128, incomplete
input, short scratch, a missing answer slot and unchanged output on error.

## F-S8 — mutations the first replay missed

* The s4b vector selects a table with A followed by a prose key and no
  opcodes. It requires 464b39e75524a4ea. No insertion can hide the extra
  comma. The short replay seeds the change in the table writer as well
  as the original s4 change in the full-document path.
* The stock build and K agree on 128 tables accepted and 129 refused.
  Reduced K fixtures independently reject n4 and n4b. The runner changes
  the upper bound in each direction and checks which limit test fails.
* The full sweep and rerun of the three joins that use the digest fixture
  exposed and closed additional gaps in a short table hash, a missing
  ordinal and an object containing only prose. The final sample rejected
  557 of 569 edits. [All 12 equivalences](mutation-survivors.tsv) refer
  to the [current mutations](oracle/mutations.tsv).

## F-S9 — sorted objects

Snapshot 006 replaces repeated ordered insertion with merging runs of
decoded keys. A forward-sorted object requires one run. The
[scaling test](oracle/scale.rs) compares the complete digest to Rust and
records time at 200, 1,000, 4,000 and 10,000 keys. The bridge avoids
sorting a serialized Value a second time. See [the research notes](research.md)
for timing limitations.

## R9 through R12

The [bypass test](oracle/bypass.rs) records successful ABI returns in a
separate test binding. Each of 25 paths is exercised normally, then with
its K entry returning immediately. The stock Rust digest substitution
also has to fail on a missing call, even if it returns the right value.
The unmodified Cargo tests run with the plain bindings. Their pass and
ignore counts are compared with stock tests on the same machine.

[The seeded generator](oracle/grammar.rs) compares one million inputs per
tested entry with the Rust digest module, build helpers, schema validator
and generated row implementation. It checks refusals and panics as well
as successes. Raw and constructed JSON use different boundaries. See
[the receipt](evidence.json) for the case counts and accepted/refused
split. Rust still supplies serde conversion for companion generators,
Value serialization, actual owned row edits and file operations.
The lane has no adoption or integrated performance claim.

---

# Schema response to the first independent audit

The audit refuted the rung 3 claim. [Coverage](coverage.csv) now stops at
rung 2 for all four files. Three sources are partial and all five cases
in the Rust test file are replayed. The Cargo checks exercise a mixed
implementation. Shipping Rust stays in place pending independent review
and evidence of performance parity.

## F-S1 — duplicate base symbols

The auditor's Linux link failed on laser_base_ascii, laser_base_scalar,
laser_base_validate and laser_base_case. Removing export annotations left
global definitions in both archives. On macOS, nm confirmed the duplicates
even though the linker accepted them.

The hosted generator, reader, row store and base now compile together.
The Cargo overlay links only librows.a. The portable generator still
has a standalone library for its own clients. In [the check](oracle/check.py),
nm verifies exactly one definition of each reported symbol, the digest
and the row unpacker, and rejects duplicate public Laser definitions.
[The overlay](oracle/integrate.py) builds the unchanged plan and observe
suites and the native boundary tests. This lane has macOS arm64 only.
The coordinator's Linux rerun remains outstanding.

## F-S2 — digest results and refusals

Commit 47285b427 recorded the reproductions before the K fix. Seventeen
of the 32 audit and short cases failed on all three backends. After
618e99938 all 32 passed. The original pinned constants were unchanged.

| Input and operation | Before | Rust and corrected K |
|---|---|---|
| Pinned schema plus a table with null name and empty fields, table digest | fabc869856c168d1 | f91670d8033a61a7 |
| Empty object, core digest | dce6caab94258acb | d403b73618be3f14 |
| Only a tables array with one table named a, core digest | 03d18ddc82f506b2 | c6ed28fc052c9b56 |
| Same document, table digest | K status 2 | K status 2, adapter panics like Rust |
| Number 7, core digest | 44343f2d32d18a2b | K status 2, adapter panics like Rust |

Core indexing promotes null to an object, inserts null at missing keys in
sorted order and refuses other scalar and array roots. Immutable selection
treats an absent name or extension like null. Table selection precedes
recursive prose removal. The ABI preserves the output sentinel on refusal.
The [Rust harvester](oracle/harvest.rs) captures both digests and panics.
The check compares its entire output to committed vectors, executes those
vectors in K and repeats the harvester through the hosted adapter.

An extra [cross-product check](oracle/cross.rs) initially found 18 failures
in 10,800 comparisons. Commit 2958f22f6 added failing scalar and nested
signed-zero cases. K now treats the two floating zeros as equal during
selection and preserves both spellings when hashing. The same check also
covers numbers inside strings, integer zero, nested objects, existing
opcodes and last-key prose. The tested input domain is the K JSON reader's
supported depth and slice sizes. These comparisons sample that domain.

## F-S3 — four accepted mutations

The short replay now applies all four changes separately. A mutation
must build and fail a test in the three-backend run. The check records
each reviewer ID and its failure count in [evidence](evidence.json).

| Mutation | Vector that distinguishes it |
|---|---|
| s1, retain only false table extensions among present keys | mixed_ext includes null, a string, a number and true |
| s2, keep every non-string opcode extension | nonnull_ops includes false, a number, an object, an array and null |
| s4, retain a comma before a final prose key | last_prose places an uppercase key before the prose |
| s7, never match an absent name | missing_name selects both missing and null extensions |

## F-S4 — ownership at integration

The direct K replay exercises arena allocation, edits, rollback and
materialization. In the Cargo overlay the Rust caller obtains an
unrestricted mutable Vec reference. Rust owns allocation, resizing,
edits and the typed row values. K checks indices, decodes lent rows and
steps iterators. The Rust build bridge also deserializes declarations for
companion generators. Its digest adapter serializes a Value and constructs
a single-table document. The [coverage notes](coverage.csv) identify
each remaining responsibility. Successful Cargo runs cannot promote
these rows while that division of work remains.

## F-E1 — rerunnable evidence

The full check runs kmutate on all 16 owned K files, or validates fresh
separate runs as documented in [the README](README.md). It checks the
compiler and input hashes, exact fault sites, mutations and outcomes.
The [fault log](oracle/mutations.tsv) records timings separately from
the [survivor explanations](mutation-survivors.tsv). A direct message
writer test now reaches the scalar-table refusal hidden by the public
entry's earlier guard. A second test compares present and absent tokens
in both orders. The cursor file declares a record only.

The runner takes pins and tools from the environment and uses Cargo JSON
artifact paths. The lead's generated constants and typed rows are checked
in under ../generated. The emit command regenerates them from the local
compressed schema and verifies byte equality without a Rust source tree.

## First audit local rerun

Clean archive 166150558 passed on macOS arm64. Each K backend ran 129
distinct tests and 38 short repeats. All 19 explicit mutations failed.
Of 569 sampled kmutate changes, 560 failed and nine were equivalent.
The two Cargo suites passed 164 and three tests with three existing
plan ignores. All five adapter boundary tests passed. A separate emit
with RUST_TREE unset reproduced the generated files. Neither run changed
the archived schema directory. See [the receipt](evidence.json) for the
commands, compiler checks and unsupported hosted Wasm probe.
