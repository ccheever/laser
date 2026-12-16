# Policy study

The baseline is 33,000 longest-prefix queries on the pinned owners table.
Alternate Rust release and native K release first, compare checksums and
keep all eleven elapsed pairs in ns. Exclude parsing and projection. Count
the backing bytes of the projected path column. This measures a read-only
call including the generated boundary. It cannot establish shipping parity.

The lookup medians across the eleven samples were 22542638 ns
for Rust and 10882954 ns for K per 33000 requests. Shared-machine
timing is a baseline for this workload only. This is a storage
accounting estimate, excluding allocator metadata and process RSS.
The first lookup run (oracle/bench.csv) used 1,438 bytes plus 133 u64
spans, 2,502 bytes total excluding spare capacity. Neither scan allocates
on a hit. Rust also constructs a String for each miss. K returned a sentinel,
so these timings do not compare error construction. The initial Rust
probe needed proc-macro paths from Cargo JSON and the workspace's panic
strategy. All 33 queries agreed after linking.

## Revision and bounds

The 34 originals passed in the Rust control and through the first pieces
adapter. The capture added a boundary probe and initially recorded 59 distinct
revision, public transition and bounds vectors. The pure planning pass
recomputes the revision for consumption. K selects the prefetch set and
link targets. Rust supplies storage and performs inventory reads. The
first adapter collected all blobs up front. That could read later files
after an error. The current adapter lends one blob to lo_policy_observe
and stops on K's first refusal. The final pass consumes counts or the
first read failure. The common u32 projection now contains metadata and
at most one error message. Each source loan is independently u32 sized.

The current base TOML reader uses 16-word events. The initial local
parse16.lsrk adapted an older piece-table fragment to those offsets.
It was deleted when the 16-word piece-table implementation landed. All vendor copies are
unchanged. The earlier piece port had incomplete syntax diagnostics. The current
version delegates syntax formatting to the shared K diagnostic routine.
Splitting validation, counting and reporting into separate helpers cleared
a Lean cutpoint failure. Wasm test builds use a 2 MiB stack after the
default stack trapped in bt_path with the test arrays.

## Owners and shared tables

The TOML projection includes Owners and ownership Unit as schemas 6
and 11. Reuse avoids a second schema interpreter. The original adapter exposed
Rust public fields and serde derives. The second version removes them. K parses the
documents and checks owner paths. The initial invalid-path formatter missed some
Unicode controls and combining marks. The K implementation now looks
up str Debug's escape boundary table by binary search. The table is
committed as data and checked against the pinned Rust compiler by
oracle/escapes.rs. Shared rows use the sorted TOML value renderer for
identity and retain raw lines separately. The renderer is a proxy for
Rust Debug. It needs additional evidence for unusual nested values,
float spellings and date/time values. A successful parse retains only the
word and text prefixes reported by lo_policy_freeze.

Both adapters passed all 34 selected Rust originals together. The test
for an Apple scalar merge calls the Rust TOML reader directly. The
other 23 growth tests reached policy. Their Git operations and the
surrounding queue, admission, timing and gate implementations are still
Rust. The thin adapter writes a per-entry trace and deliberately stops
at each disabled entry in a separate run. A panic here detects reachability,
while the vector mutations test sensitivity to wrong answers.

## Capture and replay

The archive has no .git. The harness creates a disposable index from
the archive and verifies the four original test files byte for byte
before each selected cargo invocation. The control installs the two
unmodified source files. A separate instrumented build renames stock
methods, wraps them, and records the exact results including submitted
text, package requests and response order. Extra test functions probe
the boundary. The adapter starts from the original sources again and
replaces their method bodies. Nothing is installed into the pin.

oracle/owners.jsonl holds the added owner probes. oracle/pieces.jsonl
started with the piece probes and now includes the captured queue
calls to both modules, sorted and deduplicated by entire record. The
capture may ask for the bytes of an unused fixture to preserve its
input. Only the test capture does that. All 52 distinct revisions
exercise both raw bytes and the split plan, observe and finish calls.
The separate Git scalar probe feeds the exact union result and the
Rust duplicate-key message into base_toml. It is the only one of
the 24 growth cases with no production policy call. The other 23
run through the native adapter. This evidence covers policy inputs
only. The neighboring groups own the enclosing queue behavior.

During the wider replay, laser_test_lo_policy_pieces_shared_119
returned false on Wasm. The generated test for a table with no shared
rows passed the one-element backing array as a whole. Projecting
its actual zero length fixed the harness. All 301 exports then agreed.

The vendored base number, fields and text files match snapshot 007.
The five TOML files match base/toml at integration. The production
order now uses the upstream parser unchanged. Its calendar routine
expects private bw_calendar. The local compatibility function renders
the same calendar via the public TOML value renderer.
The local helpers cover path components, formatted path diagnostics,
typed Unit measurement, sorted row matching, framing, and ordered
permission and ceiling publication. No platform math is needed.

The native differential generator uses seed 0x5ed3b64d. One million
cases per operation compared owner parsing, replay bounds, validation,
ceilings and public transitions. Respectively 580881, 461616, 461616,
461616 and 731047 were refusals. Each accepted document is checked
including shared fields or ceiling values. Every Unicode scalar
(1112064 total) was also used in a TOML escape following a leading
slash, comparing the complete invalid-path error with Owners::parse.
This covers Unicode formatting on the native build. It does not
exercise all combinations of malformed TOML on all targets.

## Sensitivity

Named source changes run one at a time through the same Wasm vectors.
The independent kmutate run samples ten candidates from each of the
eight local implementation files. It excludes unchanged vendor data.
This is sampling. It does not show exhaustive branch sensitivity.
One intermediate loop reversal timed out when the first empty table
hit the broken traversal. Visiting a captured over-limit file first
and reporting the first mismatch made that same mutation fail on
the wrong answer. Subsequent samples also exercised short buffers,
empty tables, invalid tags, missing storage for projection, and a
diagnostic that fits exactly. One retirement capacity check is
redundant for tables decoded into the same loan. See the derivation
in oracle/sweep/core-survivors.tsv and the smaller post-parse loans in the
private tests.

The second integration merge changed the piece-table parser and
growth equality code. The policy graph went from 3732 to 3627 Lean
sites, with 2021 approved and 1606 residual on each release target.
The change included removing the local parser adaptation. Four Rust
transition cases cover equality of calendar and string reasons,
reason changes and duplicate detection. They exercise the calendar
compatibility function in bridge.lsrk.

## Archive and Git controls

The first unfiltered Rust run used a forced index without a commit.
The flags selected every target and a single test thread. Summing the
last summary of each Cargo target, excluding nested runner output, gave
621 passed, 9 failed and 12 ignored. The adapter runs the same command
and starts from the same index. The test tools do not change Rust tests.

For the retry controls a separate workspace uses a local main commit
whose tree is the exact index of the archive. There is no parent history.
Both builds then passed repository discovery. Both still failed the other
seven original library failures. The defects census reached its actual
audit and reported the identical 20 findings in oracle/census-findings.txt
on the two runs. Keep the Git failures in the original comparison.

The full adapter run also failed the low-address-space formatter
test. Stock passed it in the first run. The nested rustup command
reported "OS can't spawn worker thread: Resource temporarily
unavailable (os error 11)". To distinguish the shim from the
underlying tools, the direct control put the explicit 1.100.1
toolchain first on PATH. On both runs cargo metadata then reported
"rustc: error while loading shared libraries:
librustc_driver-4f6ebaf8368ebbbd.so: failed to map segment from shared object".
This reproduces failure in stock under the address-space limit.
It leaves the original discrepancy unresolved.

## Original group check on 3214567e

All 296 captured and boundary records, the 33 lookup queries
and 13 private checks passed in 310 tests on native O3, sanitizers,
Pilot and Wasm. All 16067 indexed paths matched the Rust owner
row in 126 additional batches on the three laser test arms.
The 34 originals passed in both configurations and all 38 tests
passed in the instrumented build. The trace recorded 935 entries
across 11 operations. Disabling each separately broke a selected
original. The named changes to the K program were rejected 26 of
26. Of 80 independent sample faults, 79 failed and one was
equivalent by the capacity argument above. No timeout remains
in the samples. The test arms reported complete entries and zero
entry errors. The evidence records the compiler and Rust toolchain.
Cargo metadata found 203 workspace packages and zero direct
dependents of exact-loop. No integrated rung is claimed.

The hourly sleeper timeout and daily cache publication tests also
failed in the unfiltered adapter library run. An isolated paired
run of both original tests using the unmodified timeouts and the
normal toolchain selection passed in both configurations. The
first isolated run of just the hourly timeout also passed in both.
These retries do not prove that the original failures were caused
by load. The full comparison retains the difference.

## Full suite result

The unfiltered command exited 101 in both configurations. All 12
Cargo targets reported results. Their final summaries count 642
tests in each configuration.

| Build | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Stock | 621 | 9 | 12 |
| Adapter | 618 | 12 | 12 |

All nine stock failures recurred through the adapter. The three
additional failures are described above. No failing test is in
the six-file policy group. See oracle/full.json for every name and
oracle/full-failures.log for the Cargo failure blocks with scratch
prefixes normalized. Neither the separate paired retries nor the
record graph check replace these results.

The first summary script counted individual lines beginning with
the word test. Nested runner output interrupted three lines in each
configuration. The committed summary code reads the final result
of each target instead. Both methods agree on every failure name.

## Ownership revision on 3214567e

The complete unedited rerun matched oracle/baseline.json. The owner
adapter used to decode every string into a Vec and re-pack all rows
for every lookup. K now freezes the parsed table and UTF-8 pool,
returns spans for just the requested row and shifts merged spans
without touching the published main or merged table. No serde derives
remain in the adapter. The Rust field view borrows the pool. This
changes the exposed Rust type, so the original public mutable fields
and traits remain a compatibility gap.

The five callback slots use local K rows containing a tag and LoSpan.
K records the pending operation and rejects duplicate or out-of-order
responses. A retry after a capacity refusal consumes no further effect.
The real queue supplies submission and package data. Seed 0x771b4de3
compares decisions, ordered callback names and arguments, refusals,
prefix results, repeated misses and wildcard matches. The oracle links
the pinned owners.rs and pieces.rs directly. It extracts the unchanged
Unit, command, measurement, file_unit, path and diagnostic definitions.
The serde-skipped workspace field has a unit stand-in. The separate
in-memory inventory supplies ready bytes and a no-op prefetch. Original
tests use the actual tree host.

The first nested input to disagree was owner=[[0]]. K now handles
positional struct fields, defaults, trailing elements and short-row
diagnostics. The boundary corpus also covers controls, 80-level nesting
and growth beyond 65535 bytes. A surviving mutation that truncated text
when the last label ended before the final path now fails the reversed
field-order test. The other survivor changed a non-list into a list.
A direct event test checks that a nested array in a map stays unchanged.

In the substitution check the first source fixture held its ceiling
constant. The host therefore had no reason to read a blob. Lowering
the ceiling made the observation reach K. The check now requires both
the ordinary and redirected binding results before compiling each
separate post-call substitution. An unrelated panic cannot pass it.
The optional unfiltered suite compares failure names, totals, targets
and exit status with the paired control. The original discrepancies
remain recorded in oracle/full.json.

The owner revision passed 317 tests in each replay runtime, 34 stock
and 34 adapter originals, 38 capture tests and 126 indexed batches.
The four new million-case comparisons included 765207 callbacks and
379734 authorization refusals. All 11 substitution controls and 11
disabled-entry controls failed as intended. The nine-file sample
refused 89 of 90 faults. The remaining retirement guard is unchanged.
Both release builds approved 2092 sites and retained 1688 checks.

## Inventory revision on 3214567e

K now enumerates the validated sorted piece rows and publishes a text
span and a numeric limit per key. The host converts this to the Rust
BTreeMap type. The old decimal parse and escape handling are gone.
The existing retirement and link resolution logic supplies the new
K batch and read operations. K chooses the prefetch indices, advances
the cursor, handles read errors and stops before the first missing
link. Rust keeps borrowed handles for Git IO. Its adapter converts
the results and forwards requests. A final pure pass publishes the
combined message. The two static host replay location constants must
still be usable at Rust compile time.

The source loans can span byte windows. A partial input consumes
complete lines before a trailing fragment, retaining counters and
the Rust lexer mode. The generator with seed 0xb3a47e6d compares
source_lines after Rust UTF-8 validation, checked revision outcomes
and the entire sorted ceilings map. It includes all tag bytes, links,
changed and retired paths, read errors, missing source, nested comments,
quoted and raw strings, growths and control bytes in path names.
A test splits a long comment at 127 bytes. The earlier implementation
counted the continuation as code. The regression now checks the
continued comment and the following line. Additional K cases exercise
split words and storage positions and counts beyond 2^32 without
materializing a 4 GiB array. Individual documents, metadata and extreme
tokens remain constrained as described in the lane blockers.

This sweep replaces the earlier sample of transition.lsrk. The previous
retirement argument remains in oracle/sweep/core-survivors.tsv with
the old sample. New tests reject a lost newline between failures,
an uncounted partial word and a reply for a missing target. The sweep
scripts use separate file replays, up to two jobs and ten faults per
sample. The check verifies the original joined input for every retained
sample, including earlier owner and transition bytes reconstructed with
the recorded reverse patches. Current files have independent hashes.

## Final group check

Both release targets approved 2139 Lean sites and kept 1780 checks.
All 325 tests passed on native O3, sanitizers, Pilot and Wasm.
The 126 indexed batches covered 16067 paths. The original, capture
and adapter runs passed 34, 38 and 34 cases. The adapter recorded
934 calls. Each of 11 disabled entries broke an original test and
each of 11 post-call stock substitutions broke the paired probe.

The pieces comparisons included 544752 revision refusals, 187272
unreadable inputs and 153550 ceiling errors in one million cases
each. Together with the four owner operations and the five original
comparisons this is twelve million generated comparisons. Separate
cases covered 1112064 Unicode scalars and 287 boundary documents.
All 26 named faults were refused, with seven owner and eight transition
results refreshed. The nine current independent samples refused 90
of 90. Sixty results were retained from unchanged files.
The unfiltered historical failures above are separate from this run.
The combined lead check still fails at duplicate policy rows. The
scratch-only import correction and record results are in NOTES.md.

## Independent audit on 3214567e

The Linux audit checkpoint ran 360 replays on the three test arms
and Wasm, 126 indexed batches, both production targets, 12 million
comparisons and both sets of eleven controls. Stock and adapter
passed all 34 selected cases, capture passed 38. The synthetic gate
exercise refused six inconsistent results. A separate transition
fragment test added during that run passed focused Wasm and the
second transition sweep. The next group run includes that test on
all arms. See AUDIT-RESPONSE.md for the findings and outstanding
macOS rerun.

## Paged lookup and read error loans

A frozen owner path has at least one fewer byte than the retained pool
because every row has a nonempty owner. The first page need not fit the
longest prefix. A separate head loan, bounded by the pool, supplies every
candidate and its boundary byte. A successful lookup needs no later
pages. On a miss K streams the diagnostic and the host collects the bytes
for the Rust String. Coverage no longer copies the entire iterator into
a Vec of packed spans. The cost is one K call per short path. The earlier
benchmark measures lookup alone.

The read cursor already stops at the first unreadable target, so the
adapter can retain a single returned String. The address never crosses
the ABI. K publishes its ID for the failed original file. The unchanged
packed-error interface remains available for vector replay.

The reduced release run compared 2000 cases in each of seven families,
27 paging cases and a successful 4294967312-byte lookup and coverage.
The same Rust process reported 5888 KiB maximum resident memory under
GNU time on Linux x86-64. The large path has a valid prefix and a
demand-zero tail. It exercises input narrowing, with no huge diagnostic
allocation. The test does not measure storage for a randomly populated
4 GiB path. The largest separate read error held 262146 bytes.

The initial isolated wide sweep failed to link lo_policy_view because
the focused join excludes unrelated extensions. The new entry calls
the common lo_policy_row scan and projects just the three fields.
A mutation treating the minimal two-word empty owner table as invalid
survived. The new empty-table test checks the complete diagnostic. The
repeat refused all ten seeds.

The current lead script first stops on duplicate inventory rows.
In a disposable copy I invoked joined.combined with launch set to
False, leaving the join logic unchanged. All 19 policy fragments
matched the staged hashes. The six-group graph passed both production
builds with 6596 Lean approvals and 6240 residual checks each. The
89-record, 503-field probe passed native O3, sanitizers, Pilot and
Node. The Wasm checks covered 978 scheduler and 4897 unit observations,
286 process cases and 17 process text cases. The earlier BaseJsonStep
workaround is no longer needed. This run isolates the graph and does
not certify each group's check.

## Clean Linux check after paging

The staged checkout used the Exact3 pin via EXACT3_BASE and rebuilt
its selected workspace from scratch. Cargo and Laser caches were warm.
Stock and adapter each passed 34 cases, capture passed 38, and all
142 distinct calls were recaptured. The adapter traced 934 calls.
The independent test and the original cases each refused all eleven
disabled entries. The binding probes refused thirteen post-call
substitutions. A synthetic trace with both audited gate cases absent
still found eleven original witnesses.

Both production targets gave 2156 Lean approvals and 1796 residual
checks. All 363 replays passed the three arms and Wasm. All 126 indexed
batches agreed on 16067 names. Five million generated and seven million
paired comparisons passed, along with 1112064 path scalars, 287 boundary
documents, 35 reviewer vectors and the window cases above. The seed 41
samples retained 90 refusals and added ten for wide.lsrk. Seed 73
reported 37 refusals, one timeout and two explained equivalents.

The checked driver now lives unchanged in oracle/run.sh behind a
temporary-cache launcher. With neither cache variable nor Rust tree
set, both release builds and all 363 Wasm tests passed from another
clean staged copy. The review and wide manifests check the original
driver bytes and separately verify the launcher. Five tampered inputs
were refused in a disposable copy using the host-independent manifest
branch. A real macOS rerun remains outstanding.
