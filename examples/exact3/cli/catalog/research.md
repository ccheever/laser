# CLI catalog study

**Type** Research

**Status** Draft

Before timing, compare compact JSON, text, ordered diagnostics and
refusal branches against the original handlers. The first workloads
are repeated version and help requests including return construction
and drop. Use the same pinned optimized Rust and the same grammar for
both. Report alternating pairs, a repeated Rust control, bootstrap
intervals and peak RSS. Retain shipping Rust on a regression or an
unresolved interval. Time full invocations separately. No independent
reviewer is available under the lane's local-only brief.

## First comparison

[observed] The [15 pairs](oracle/baseline.json) use the original table's
function pointers and the adapter, returning and dropping a complete
Outcome. The original and K observations matched on all 63 cases
before timing. The two paths use pre-parsed requests. The same startup
and output checks precede both. RSS is the maximum child peak in bytes.

| Calls | Rust median ns | K adapter median ns | Rust / K peak RSS | Paired change and 95% interval |
|---|---:|---:|---:|---:|
| 2,000 version | 544,500 | 1,595,333 | 10,256,384 / 10,223,616 | +75.25% [+71.35, +863.09] |
| 610 help | 2,103,834 | 5,692,625 | 10,420,224 / 10,469,376 | +211.46% [+170.46, +218.56] |

[observed] Repeated Rust controls changed by +0.40% [−5.50, +2.88]
and +10.62% [−1.75, +288.57] respectively. All intervals use 10,000
median resamples seeded at 20261215. This busy machine produced large
outliers. No parity claim is supported. Keep Rust.

[inferred] JSON quoting, re-materializing a Rust Value and allocating
three help buffers are plausible costs. Timings include all three.
A direct typed result for use by the final K renderer would avoid the
Rust conversion. That requires its own ownership and error checks.
No new language construct is needed for these two functions.

## Schemas

[observed] The K parser uses base 006 for scalar JSON conversion, key
comparison, string escaping and the final canonical document. The
diagnostic schema is the original data file from diag. The immutable
envelope is a quoted K byte constant checked against the pinned
source. Neither schema builder looks up a saved answer. All 52 input
and 52 output schemas matched the original functions on the three
arms. Wasm also exercised short destinations, invalid JSON, escaped
and duplicate object keys, alternate result types and collisions with
the definitions of record, range and fix.

[inferred] The field cursor is a packed pair of byte positions.
A checked lookup of a short-lived subslice would simplify the code,
as in the parser. Keys in this use come either from an immutable
schema or from K's canonical representation. The final sorted writer
keeps the last value for a repeated key. The temporary document can
therefore override the template at the same nesting level. The
approach pays for another pass over the whole envelope. Measure
that cost separately from the help renderer. No language change
is proposed. Invalid input from synthetic specs still needs an
exact comparison of the panic messages at the Rust boundary.

## Complete handler and schema calls

[observed] The [second run](oracle/pin4.json) includes the complete
operation list, every selected row and seven unknown targets. The
operations workload repeats those 60 requests twice. Input and output
each build and drop all 52 schemas ten times. Each result is consumed
through a black box. The same handler, schema and row comparisons run
before each timed loop. The checks allocate large results, so the
whole-process peak includes preflight costs. The timer excludes them.
Each row uses 15 rounds, the same seed and the paired method above.

| Workload | Rust / adapter median ns | Rust / adapter peak RSS in bytes | Paired change with 95% interval | Repeated Rust |
|---|---:|---:|---:|---:|
| version | 471,959 / 884,125 | 29,507,584 / 29,589,504 | +87.29% [+57.81, +90.86] | -1.35% [-7.95, +1.27] |
| help | 2,342,708 / 5,581,500 | 29,671,424 / 29,736,960 | +137.18% [+18.33, +176.62] | -12.74% [-56.06, +4.96] |
| input | 1,466,125 / 3,678,625 | 29,671,424 / 29,638,656 | +150.20% [+98.51, +165.61] | -0.73% [-2.95, +2.65] |
| output | 15,126,042 / 67,111,917 | 29,704,192 / 29,638,656 | +301.38% [+236.09, +416.99] | -6.48% [-32.71, +4.08] |
| ops | 18,969,041 / 27,713,833 | 29,458,432 / 30,441,472 | +48.09% [-7.72, +81.98] | -11.45% [-35.99, +4.55] |

[inferred] Reprojecting each row and converting finished JSON to a
Rust Value are charged to each standalone schema call. The operations
handler reuses one grammar and one scratch allocation across rows.
Output construction still takes multiple passes over nested objects.
A profile of an integrated listing should separate those passes from
allocation and conversion. Four intervals show regressions and the
listing interval includes a regression. Retain Rust for all five.

## Mutation results through the schemas

[observed] The first 96 automatic seeds rejected 84, left 11
survivors and timed out once. The timeout at output.lsrk line 34
replaced the end-of-input break with false. The loop consumed 600
seconds. It is excluded from the detection count. The initial
survivors were replayed with exact-capacity help scratch and direct
failure tests for quoted fields. Five more were detected. The six
remaining cases are listed in mutation-survivors.tsv. The first
retest tried to replace the letters or inside record and failed to
compile. The corrected replay replaces the operator token.

## Diagnostic and operation fault checks

[observed] Each file had 24 further automatic mutations. Of these,
38 were refused. The Wasm probes caught seven more by checking failure
propagation, minimal buffers, a full unsigned budget and invalid JSON.
The remaining three cases are in mutation-survivors.tsv. One tests
a root that cannot be invalid for the committed 61 diagnostic records.
This is a constraint on the evidence. Changing the immutable data
requires repeating the comparison.

[observed] The original help fault selector became ambiguous when
explain used the same target locator. The check stopped with
“AssertionError: let at=xcli_target_at(line:, target:)”. The revised
driver selects both the implementation file and the expression. This
keeps the other callers unchanged while testing a fault.

[inferred] Reconstructing the diagnostic table from TOML for every
invocation adds work. Measure it before proposing storage changes.
A single private pool for the row and record works with the existing
language. The separate table builder uses that port's event indices
and projects declaration order directly. No additional shared record
was required.

## Explanation cost

[observed] The [first diagnostic run](oracle/explain-baseline.json)
used 138 requests in each timed child, comprising two repetitions
of the list, all 61 ids and seven unknown names. The Rust median was
1,685,458 ns. The K adapter median was 50,461,584 ns. Paired time
increased by 2,872.04% [1,896.71, 4,887.24]. The repeated Rust control
changed by +2.08% [−3.33, +64.60]. Peak RSS was 30,359,552 bytes for
Rust, 30,474,240 for the adapter and 30,228,480 for the control.
All three include identical correctness checks before timing.

[inferred] A complete TOML parse and table validation on every call
is a poor match for the static table in Rust. A cache of the immutable
K table can be shared by calls if each call retains its own document
nodes and output bytes. Do not use one shared mutable buffer. Measure
preparation and warm calls independently before changing this boundary.

## Revision and linkage

[observed] The K driver and original build script produced the same
30 table outcomes through their separate host executables. Five more
cases compared the complete Cargo output after replacing the fixture
directory with ROOT. The tests include no repository, a symbolic
branch, a detached revision and both Windows stack arguments. The
unmodified script read a minimal local HEAD fixture. The Windows cases
used Cargo target variables on macOS. They do not test Windows paths.

[observed] The first 24 automatic build mutations yielded 19 rejections,
one timeout after 90 seconds and four survivors. Three more failed the
expanded integer, unknown-field and exact-capacity list tests. The
remaining change leaves the final capacity check in force. One exhausted
buffer must never publish its partial table.

[inferred] A query transcript is small for this particular build. Its
maximum is two Git queries followed by three pairs of location and
existence checks. The host performs each read once and replays the log.
There is no need for persistent compiler state between builds.

[observed] Of the 24 revision changes, 20 failed the first sample.
The remaining four failed after adding a padded revision, an empty
root, invalid completions and an incomplete query. Across the eight
catalog files the sample now rejects 180 of 192. The ten unchanged
outcomes have individual explanations in mutation-survivors.tsv.
Two runs timed out. The [initial log](oracle/kmutate.tsv) and
[follow-up](oracle/retested.tsv) keep them separate from rejections.

[observed] The standalone catalog used a 2 MiB Wasm stack. The
joined driver initially left the stack at 64 KiB, so its larger build
failed even though the same functions passed individually.

    <stdin>:27277:10: error: stack frame size (65808) exceeds limit (65536) in 'laser_xcli_explain' [-Werror,-Wframe-larger-than]

The whole crate now requests the same stack as its catalog. The linker
setting changes Wasm memory use. It leaves Lean and the frame check on.

## Precomputed diagnostic frames

[observed] The new diagnostic snapshot supplies the table as K
frames. The [repeat of the same workload](oracle/precomputed.json)
on 9d7587d8 passed 331 cases across all three arms, including the
69 diagnostic queries. The median time for 138 calls moved from
50,461,584 to 3,847,333 ns. The new Rust median was 1,644,666 ns.
The paired slowdown remained 134.02% [99.83, 185.68]. The Rust
control moved +2.31% [−3.68, +370.18]. Peak RSS was 30,015,488
bytes for Rust, 29,900,800 bytes with K and 30,097,408 bytes for
the control. The build drivers still compared all 35 examples.

[inferred] This removes the dominant repeated parse. It still
reconstructs the table's linked nodes and copies the strings on
each request. Measure a prepared table and its separately allocated
invocation state, including preparation and release, in the integrated
profiling pass. The uncertainty and remaining regression rule out adoption.

## Catalog follow-up on compiler 3214567e

The lead's implementation and tests were present at the branch point.
Before changing behavior I reran the 331 committed cases (native O3,
ASan/UBSan and Pilot). All passed. The native Lean report counted
3,445 approved and 1,994 residual sites. Wasm counted 3,461 approved
and 1,996 residual with 1,478 calls. These numbers describe the inherited
code only. The full replay took 1,480,262 ms on a heavily loaded machine.

The catalog now borrows the fixed-width grammar and XcliOp records
from shared.lsrk without redefining them. The CLI still combines
private helpers and exports via the lead's manifest. The first attempt
to use both TOML layouts in separate sibling modules failed with
LSR0203 for the three duplicated exports and LSR0202 for an unused import.
Using one 007 reader removes the conflict. ingest.lsrk adapts the two
13-word strides in the previous diagnostic import. Its original is
retained unchanged in vendor/diag. The reader, diagnostic and position
sources come from base/toml unchanged. The reader stages as dg_reader.
The CLI-specific typed walk and field descriptors live in types.lsrk.
The private Rust string Debug and number writers there derive from
base/toml/projection.lsrk. The JSON error labels in failures.lsrk are
shared vocabulary with fix/records.lsrk. The failure position is the
original UTF-8 byte column from the base pull reader.

The primary timings remain the six optimized trial workloads in
oracle/timing.py. Compare the median paired percentage over fifteen
alternating orders and peak process RSS. The repeated Rust control
measures noise. Count identical calls and output sizes before accepting
each pair. Integrated timings on a loaded host cannot establish parity.

The additional oracle entries include 85 schema panics and 32 more
build-script inputs. The initial vector capture used the unchanged Rust
schema.rs and spec.rs with a synthetic help row, plus the unmodified
build.rs executable. Both linked the locked serde, toml, exact-op and
exact-diag dependencies built via exact-governs. The full check calls
the pinned crate with its real help row, including its registered
handler, and compares these captures byte for byte. Two earlier attempts
to select external Cargo packages directly failed on feature resolution.
The locked workspace package supplies those dependencies.

The mutation driver copies the affected K call path per fault into a
single test translation unit. Each test has an independent name and
calls only its own changed functions or unchanged common functions.
The driver requires a completed test report, no entry errors and a
failed test for every named fault. No compiler error counts as a kill.

The early three-arm replay rejected the generated shipping table on
both platforms and the minimum, integer edge and debug cases. The
first Wasm build failed the position module's no_alloc certification.
The original 007 modules now stage together so the verifier sees
base_validate. Wasm then measured 126,042 bytes versus 126,181
expected for the Unix table. Its first differing field was engine.
The missing offset is zero and the new reader keeps a child count at
root word 8. Boolean generation must check absence before reading
the payload. The new directed fault changes that default.

The fixture archive contains 33 CLI ids. The original parse.rs,
spec.rs and generated table supplied the preliminary parser capture
for 44 invocations. In that local parser-only experiment the unused
handler slots were traps. The full oracle links the real crate and
checks this file independently. The unmodified fixture test exercises
all actual dispatch paths. Process failures before parsing (panic,
output error and bad argv) still belong to the process group.

After correcting Boolean defaults, 492 cases passed on all three arms,
including 44 fixture commands and 85 malformed schema cases. The
native Lean count was 3,826 approved and 2,177 residual. The Wasm
test image has additional probe exports. It gave 3,842 approved and
2,179 residual, with 1,826 calls. This run is in k-only.json.
The larger residual count covers additional code and changed readers.
The original error log was truncated by the lead runner. A direct
rerun of the same generated test file captured all five failing names
before the fix (scratch/results.json).

## A second JSON reader changes the accepted inputs

The original Rust code parses result and refused independently. Its
Value constructor can nest either result inside the envelope even at
the reader's maximum depth. A second parse of the whole envelope
added levels. It could also round a floating-point token a second time.
The current join sorts placeholder keys and copies completed values
into place. It drops a supplied input definition and preserves
user keys on either side of it. The adapter receives constructor tags,
so only individual scalar spans cross a foreign JSON reader.

The first new Wasm probe produced “AssertionError [ERR_ASSERTION]:
output” with ABI status 1 instead of 0. A single definition named a
and valued 4 reproduced the failure. The comparison with the seven
bytes of the quoted input key extended past the source. Guarding it
with the key length fixed the failing case. The revised Wasm probe
passed 1,839 calls, with 3,881 approved and 2,217 residual. Two more
vectors compare Rust's exact bytes at depth 127. The standalone
harvest used the same original schema.rs, spec.rs and generated
help row as the parser experiment. The linked release oracle checks
the archive again.

The first sampled run stopped after the schema changes invalidated
its digest. Eight faults in the first four files were refused. A fifth
file, ingest.lsrk, accepted a flipped test for the location sentinel
at line 16. The original suite replayed compiled diagnostic frames
and never observed the importer cursor. Two new Wasm calls to
dg_compile now check both fields on malformed source, including the
end of an unfinished array. They give 1,841 calls in total.

## Table failure transfer

At integration 9103dc16d5 the shared module only declares the record.
The catalog uses the joiner's direct import and retains the events
from the original parse. The typed walk can report the same span
that it uses to print the caret. A short failure buffer causes a retry
before any host effect. The host receives the same status and payload
layout for parse failures and semantic refusals. The first Wasm check
passed 1,986 calls with 3,897 approved and 2,221 residual sites. It
checked the original stderr, both text references, exact span samples,
and the last short and first sufficient lengths. Native checks remain
separate. No performance conclusion follows from the Wasm check.

## Schema failure transfer

Both consumers now import the same record from cli_transfers.lsrk.
The schema reader keeps the original JSON label and message in a
separate failure loan. Its byte cursor supplies both the line and
column in the panic and the half-open span. The Wasm check passed
2,386 calls with 3,909 approved and 2,225 residual sites. It checked
every parser span against the location in the captured Rust panic,
including whitespace, UTF-8 and EOF. Definition collisions are
semantic errors and keep their original message. The native control
changes the first byte returned by xcli_schema_error before raising
the panic through the actual Rust adapter.

## Generated comparisons and the byte boundary

The direct Rust builder and the K host compared all 62 sandboxed
tables and five Git and Windows cases in scratch. Replacing one reply
at a time from xcli_metadata, xcli_git_text and xcli_build_table
changed the observed outcome in each control. The standalone Rust
builder used the locked dependencies of exact-governs with the
original build.rs. It did not require a working exact-cli release.

The first generated run stopped with Utf8Error at byte 115 of the
rendered message. The untyped probe sends malformed bytes past the
point where read_to_string normally refuses them. Copying the offending
line into the diagnostic also invalidated the message. K now keeps
the first rejected byte offset and reports invalid UTF-8 without that
line. The build script still calls read_to_string on the host as the
pin does. The host file error and the raw reader status are different
interfaces. The fixed raw probe compares status, offset and every byte
of the UTF-8 diagnostic. The generated comparison checks the offset
against str::from_utf8.

The K replay started before the byte-boundary correction. Its 494
cases passed under native O3, ASan/UBSan and Pilot. The new malformed
byte assertion in wasm.mjs then ran against the older compiled image
and failed with `125 !== 65` at line 320. The clean control of the
new types.lsrk sweep passed that assertion. The earlier three-arm
count cannot attest to a later edit.

An isolated native replay compared all 52 input and output pairs,
two depth-limit outputs and 85 panic payloads using the original
schema.rs. Replacing the last byte of the K panic changed all 85.
The first generated pass after the raw UTF-8 fix matched 62,500
accepted tables and 937,500 refusals, 209,951 accepted JSON documents
and 790,049 refusals. Of one million Git replies 746,983 contained
invalid UTF-8. The scratch harness used the pinned Rust sources,
the generated help row with an unused trapping handler and the locked
dependencies from exact-governs. The release driver uses exact-cli.

The first two-file sample killed both types faults and one of the
failures faults. Replacing base_accept(s: refused) with false at line
102 survived because the adapter calls the error projector only on
failed rows. The Wasm replay now calls the projector on valid rows
with and without a refused schema and checks the tape boundary.
The pinned Table reader also distinguishes a missing span at exactly
81 dotted keys from a zero-width span at offset zero. Its neighbors
at 80 and 82 keys give 0..1 and 162..163. Code 107 now returns both
all-ones fields. The generated check compares the actual Rust spans.

## Verified record consumers

At 288e928219 the repeated sample refused all four faults on the two
edited K files. In particular, the check now rejects returning false
in place of base_accept on the valid refused schema. The directed
check also refused all 55 variants, including the EOF span, table path
and status, and schema label. Both reports have the same input digest.
The fresh K run passed 494 cases on all three arms and 2,399 Wasm
calls. Native Lean reported 3,892 approved and 2,229 residual sites.
Wasm reported 3,908 approved and 2,231 residual sites. The difference
from the previous native image is the missing span branch in
xcli_build_table. It adds a reader code test and splits the arithmetic
for the start and end offsets. The tests cover both branches.

The repository gate timed out in all four subprocesses at 60.79 s
on the shared machine. Each command passed alone. The budgets inspected
seven categories, the cap tests passed 22 of 22, the issue format
passed, and ref-check resolved 2,475 references without errors.
