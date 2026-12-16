# Web records experiments

## Publication names

The first oracle covers the three nested and literal path cases in
provenance_tests.rs. It adds empty, Unicode, incomplete and malformed
names and 24 deterministic byte sequences. The adapter can pass an OS
path as bytes. K chooses the replacement character, consumes malformed
runs according to base_scalar from base 007, and maps separators only for
Windows. No pointer outlives the writer. On a short buffer the caller
discards all scratch bytes. The Windows flag has a K test only.

The [paired samples](bench.json) give median times of 41.8 ms in Rust
and 187.8 ms in K for 500,000 calls after one warmup, with median
process high-water marks of 2,268 KiB and 2,284 KiB from Linux VmHWM. The first
trial on the shared machine gave 10.5 and 47.6 ms and used wait4,
which included the launcher. Timing varied substantially with load.
Rust borrows valid UTF-8. K validates and copies to a reused 128-byte
array. Each sample checks output bytes before timing and accumulates the
length and first byte in the loop. The memory measurement cannot resolve
a buffer that small. This leaf regression gives no reason to switch the
shipping build.

## Locations and diagnostics

The replay compares all eight identifiers and titles, messages and
complete compact JSON including fix order and null fields. It compares
all four output words for the indexed and direct range against Lines
from the Rust module. The imported dg_range uses character columns.
BuildInput::changed instead needs byte columns. The Rust fixture uses
both an available and a missing source. File contents cross the boundary
as bytes so an invalid string behaves like an unreadable source.

Vendor sources come from diag (clamp and range), session/host (writer
and splice), cli/op (version and exit code) and base 007 (UTF-8, numeric,
digest and JSON primitives). The scratch join selects reachable vendor
declarations before the frozen types and group functions. No Rust body
is needed for that build. The Rust adapter converts a completed diagnostic
to the exact-diag carrier and owns the OS read. The first provenance
integration filter passed 12 tests including ignored declarations.

## Provenance and receipts

The typed readers use base 007 pull events, storing offsets into the
original document in an arena discarded at return. UTF-8 keys compare
after unescaping. An ordinary query checks the entire element table
before answering, even if an earlier key matched. Private Rust harness
modules in scratch exercise the original bodies. File stamps and
canonical paths are normalized *after* reading the Rust answer. The
first receipt fixture used a symlinked path and got the correct
different-app refusal. The harness now canonicalizes the input.

The lead's file_map adapter converts the Rust source map to the shared
flat format. Asset fingerprints lend their path and digest in the same
format. K loads both maps into WebFile arenas, merges them with source
precedence on equal paths, converts invalid UTF-8
to a SHA-256 identity, computes a two-pass ordered diff and appends the
Wasm change last. Receipt output uses the exact step and option order.
The K reader builds a typed field stream for the prior key, changes,
URLs, Wasm digest and desktop product. It orders input rows by decoded
key and replaces the previous entry on duplicate map keys. Fields borrow
offsets in a caller-owned UTF-8 pool. The adapter copies the typed
results into the caller's structs. It performs no serde decoding of the
receipt. Rust still owns the URL continuity call and carries the pending
publication between calls.

The synchronous request machine uses the shared WebRequest and
WebCompletion types. The caller retains the file contents and only
retries the writer on a short buffer. A host failure after temporary
file creation produces a release request. The K-only cancellation test
invalidates the epoch and rejects a late response. The original Rust
calls are synchronous and have no cancellation callback to compare.
A test-only caller exercises eleven matching outcomes, including a
missing output, wrong revision, missing app, wrong app, collision,
unchanged original bytes, successful read-back, reuse of earlier inputs
and removal on guard drop. The test verifies the real stamp, app, path
and timer type before normalizing those volatile fields.

Before the second repair the null provenance and seven-field positional
receipt [reproductions](repro/) both failed. Both now pass and are in the
regular replay. K reads receipt sequences with four through eight fields,
rejects repeated optional fields before projecting them and accepts the
named form. Provenance checks null and boolean types, short and long
sequences and duplicate fields with byte positions from Rust. The
provenance sweep also exposed untested messages for a truncated list,
a malformed literal and a missing range filename. All three are in
[the corpus](oracle/vectors.json). A typed visitor can stop at an invalid
field before parsing a later syntax error. The K reader tokenizes first.
General serde error order and nested schema validation remain partial.

## Contributor fixture operations

The Rust harvest includes the pinned records helper, which in turn includes
record-index and ratchets. It calls the original private filename function,
inline script extractor and byte ceiling checks. K encodes a key in one
pass, copies script content up to each close and reports a malformed
script separately from an empty one. The Rust probe checks the panic
payload for missing closes. The byte comparison exercises a missing key,
a value below, equal to or above its limit, and the maximum u64. The
caller still matches rows, compares key sets and orders results. This
covers a subset of each helper, independent of the consuming suites.

## Site projection and boundaries

The plan adapter lends nodes, regions, arms, bindings and baked
ordinals through the lead's plan_view. For each publication site K
follows the parent first. On entering an arm K asks web_view_baked_arm
and resumes at that region's parent. A bounded walk rejects cycles.
The CSS projection uses only Style bindings in the node's span. Tests
compare the original plan traversal for a nested conditional with an
empty baked map, both selected ordinals and one out-of-range ordinal.
The oracle injects the precomputed ordinals in a scratch test only.
The shared plan view has no selection program or theme rows. The
remaining Rust work is listed in [the lead note](NOTES.md).

The compiler's mapped opacity fixture runs once with publication omissions
and once with session selection. The harness keeps the program's own
lowered expressions, argument names, guard order and read lists. K emits
the expression source and compares the whole string with Rust. For each
node it compares the pre-candidate JSON object, including origins,
position and optional session declaration, with the original site before
the later candidate update. The candidate map and the final document
metadata are still Rust. Style bits 57 and 166 were harvested using
StyleId::from_bit. The private site writer consumes trusted JSON pieces
from the table owner. Its validation of text and frame lengths does not
make it an untrusted JSON ingress.

The nested input fixture and extra paths expose component boundaries,
leading dots, empty parents, exact: names and backslashes. Helpers for
OS path components, host payload framing, schema traversal, admission,
JS assembly and signed time fields live in this group. Contract and
expression lowering have no compatible group boundary here. The temporary
K helper for binding endpoints reads the line and byte column from a
borrowed source. The adapter supplies the selected file. Windows drive
prefixes and non-Unix host file identities were not integrated.

## Verification on Update 7

The first audit added 33 vectors before changing K. The old code failed
22 tests including the compiler refusal for a path ending in a slash.
The fixed path helper finds the end of the last retained component
without rebuilding interior bytes. For a failed match the diagnostic
keeps the original full name. The display helper preserves exact:
identifiers. The checks compare both relative and display bytes.

The second audit exposed an adapter retry at 2^32 bytes, an unchecked
exact-fit branch and a call trace that could accept discarded results.
See [the repair and checks](AUDIT-RESPONSE.md). The K writer now
also emits the public provenance struct and nested Range fields in
declaration order. It reads six u64 words per ordered entry, checks
both end offsets before narrowing and validates the key and file as
separate UTF-8 strings. The publisher lends the two byte pools and map
rows for one invocation. The original derive supplies the expected
bytes. Deserialize in the overlay is enabled only for the test module.

The clean full run passed 384 tests per build. The final replay
added one regression test for truncated prior input values, duplicate
keys and unchanged Wasm identities. All 385 tests passed on native O3,
native ASan/UBSan, Pilot and Wasm. The replay reproduced the same
module headers (`lsri_hash`) for records, plan_view and file_map and a
byte-identical installed archive. The third audit showed that
`lsri_hash` is an ABI identifier that a body-only change leaves
unchanged; see the round 3 results below. Lean approved 1,031 of 1,964 native production sites and
3,656 of 4,802 Wasm test sites. The remaining 933 and 1,146 sites
retain runtime checks.

## Round 3 results (after the second audit)

The clean-clone check at compiler 3214567e ran in 23m25s with only
`lane-env.sh` set and no `LANE_ROOT` or `RUST_TREE`, taking the Rust
tree from `EXACT3_BASE`. The harvest regenerated the 304 committed
vectors. 394 tests passed on native O3, ASan/UBSan, Pilot and Wasm.
Lean approved 1,044 of 1,987 native sites and 3,764 of 4,924 Wasm test
sites. The seven audit faults, N4 among them, each failed their named
test. Two independent builds gave equal emitted C and header hashes.
The N4 build had the same `lsri_hash` as the committed build but a
different `records.c` hash and archive hash. Twelve generated streams
of 1,000,000 cases each matched Rust, and the diagnostic grid matched
on 5,600 cells. All 39 ABI negative controls failed their own
assertions. Four large-diagnostic tests passed, up to a 2^32-byte
field. The web suite gave 1,033 passed, 51 failed and 250 ignored,
the same as stock. Both server suites gave 40 passed and 0 failed.
Details are in [the audit response](AUDIT-RESPONSE.md) and
[evidence](evidence.json).

## Differential evidence

The Rust oracle produced 297 vector groups. The build fixture includes
a missing range that becomes an explicit JSON null in the Rust result.
The initial raw object copy omitted the field. The reader now reinserts
it before returning the selected object. Additional cases check signed
stamps, changed inputs, malformed escapes, control characters, surrogate
pairs, missing line and column fields, a trailing comma, empty records,
invalid UTF-8, unavailable buffers and all four directory words.

Native generated inputs use seed 0x5eed. The independent example borrows
the pinned Rust declarations and post-read code in scratch. One million
cases matched on each of eleven paths, covering lossy keys, provenance
queries, receipt queries, compiler refusals, plain refusals, usage
envelopes, fixture filenames, inline scripts, byte ceilings and
provenance table encoding and publication inputs. The input generator
compares Rust source and asset maps against the shared map path. It
includes key collisions, arbitrary bytes and text. Compiler cases compare the actual Diagnostic against the
original body on present, missing and invalid files. A separate grid
covers 20 file choices, five app roots, four passes and seven spans,
including a 100,000-line file and the largest u32 column. Receipt successes also compare the typed K field tape. The generator varies raw bytes, lengths,
nested objects, key names, controls, Unicode, escaped characters, versions,
numeric values, truncation, binary versus text tags and single-byte
corruptions. A trial erroneously passed Some(app) to K and None to Rust,
first differing on input 393. Both sides now skip this optional check
in the generator. Fixed cases exercise the canonical app comparison.
These distributions do not exhaust serde's grammar. Counts are by
generated case and include repeated malformed prefixes.

Nine unmodified provenance cases passed including the hourly example.
The generated test binding logged 14,882 completed calls under their
test thread names, including 626 plan walks and 15 table writes. The
log checks that every case reached K. Separate
native negative controls replace one generated entry at a time with an
immediate default result. Each of the 38 controls is required to fail its
own output assertion. The full package suites use the installed adapter
without the bypass switch. A separate set of tests exercises refusal,
compiler refusal and usage. Each invokes the installed adapter and
compares its return value with Rust. For each of three runs the test
harness substitutes a Rust answer for one body. The missing successful
FFI calls must identify that body exactly, even when all values match.
Three additional installed probes change the returned bytes after a
successful K call. The plan CSS, published provenance and current
receipt input must each contain the marker at the caller. With the
marker suppressed all three assertions must fail for their own reason.
See [the audit response](AUDIT-RESPONSE.md). The partial sources
still contain Rust code outside these checks.

## Joining and compiler friction

The 3214567e assembly checks both dynamic needles with an explicit
length guard. The interior-mismatch test fails if the needle is treated
as an unconditional match. The full joined production text has no f32
type or Slice[i64]. Its largest fixed array has 135 elements. No
undeclared call, duplicate declaration or oversized Wasm frame was
reported. The joined group checks independently of any Rust source.

After merging 74a884c05 the lead supplies op, diag and host declarations.
Only the private SHA-256 helpers and shared type imports remain in
linked/private.lsrk. The lead join of embed, chunks, sanitize, facts,
images, styles, draw and records checks across four modules with zero
diagnostics. At aa4e82d684 the 42-group graph and the control without
records both stop at conflicting route declarations between bindings
and routing. See [the note for the lead](NOTES.md).

Discarding host_write's boolean directly triggered LSR0105. The local
unit writers bind it and rely on the sticky failure flag. Mutable slice
parameters each require their own edit marker. Generated keyword
arguments must follow declaration order. The Wasm runner uses the default
laser_ exports and a fresh return slot in the instance's linear memory.

## Other dependent trials

The exploratory [session-web test output](oracle/failures/exact-session-web-trial.txt)
shows six library tests passing and 62 failing. Browser setup reported a
missing playwright-core module. The CLI run was interrupted during
nested builds. The [session-verify trial](oracle/failures/exact-session-verify-trial.txt)
had six failures including Notes fixtures, an inventory check and a
retired boolean operator, plus rustdoc E0463. Neither trial counts as a
completed dependent gate. The designated dependent is exact-sdui-server.

## Mutation checks

The [per-file kmutate reports](mutations.json) cover 19 implementation
files. The combined total is 712 seeded changes, 699 refused and 13
equivalent on the input domain. The [ledger](mutation-survivors.tsv)
explains each survivor. The report retains the compiler and source
digest for each file. Ten sweeps use Update 7. Nine unchanged files
retain the previous compiler. The shared-module change reran only
plan_sites.lsrk and inputs.lsrk. Each refused all 40 mutations after
adding tests for nonzero binding offsets, incomplete tables, truncated
prior values, repeated keys and unchanged Wasm digests. The reader,
receipt, provenance and table sweeps also refused all 40 changes each.
The script searches cannot find a second tag at offset zero
because they start after an eight-byte opening tag. Other equivalent
changes include comparisons that differ only for an impossible
empty successful result. The writer bridge itself offered zero sites.
Three additional hand mutations replace its forwarded bytes, quoted
text and decimal value. Each fails a diagnostic or compiler test.

Counts use kmutate's classification. A runner timeout on a nonterminating
mutant is a nonzero command exit, counted as refused by kmutate, even
when the outer tool reports zero timeouts. Some path and reader loop
changes were stopped by the inner Node time limit. Do not interpret every
refusal as an observed differing byte. Initial survivors led to tests
for truncated frames, pool exhaustion, exact-fit buffers, invalid text,
clock fields, URL lists, absent ranges, surrogate escapes, directory
limits and sticky status on short returns. The new sweeps also exposed
unchecked EOF messages, a completion after consumption, multi-scalar
unquoting and receipt fields. To exercise row allocation refusal, one
test generates a second copy of the active reader with a one-byte
arena. This changes only the test build. The production reader uses a
growing arena. The script rechecks the
unmodified Wasm replay before each sweep. The [seed list](seeds.json) records
31 independent Wasm failures and six audit regressions applied separately
on both native builds and Pilot. The first 28 mutations together failed
171 tests on the final three-arm replay. A Wasm timeout on M9 motivated running
these six seeds via Laser, which reports the precise trap and test.

## Whole-package comparison

The [web log](oracle/failures/exact-static-web.txt) records 51 failed
tests. The full command passed 1,033 cases and ignored 250 across 88
targets including documentation. Counts take the last summary per Cargo
target. A nested browser test launches another copy of std_site. Its
failure is part of the enclosing test. Fifty top-level failures
occur in the lead's [unmodified control](../oracle/failures/stock-exact-static-web.txt)
at the same panic locations. This comparison checks the target, test
name and location. The one additional failure is at authored_data.rs
line 663. An independent [stock target](oracle/failures/stock-authored_data.txt)
reproduced the missing Rolldown native binding and the other failure in
that target. The check still reports the difference from the lead log.
The reviewer's intermittent mechanism_matrix failure did not recur.
All ten tests passed in this run.

The failures include unavailable esbuild, unavailable loopback servers,
Git input inventory in an archive without an index, old Contract boolean
syntax, changed fixture expectations, publication hashes and byte ceilings.
The source pin and expected outputs remain unchanged. The documentation test passed on
this run. Earlier trials had E0463 on rustdoc. The
[dependent log](oracle/failures/exact-sdui-server.txt) shows the only
failing target in the final exact-sdui-server run. Thirty-nine tests
passed, one failed and none were ignored. The demo's Chromium test fails
at sdui/server/tests/sdui_demo_e2e.rs line 305 on the sandbox listener
bind to 127.0.0.1. The Linux offline wrapper refuses Internet sockets
before use. The [stock server](oracle/failures/stock-exact-sdui-server.txt)
failed at the same location and gave the same totals. The earlier dependent rustdoc failure on exact_vector did
not recur. The clean run at 743931afe9 passed the comparison including
the supplemental authored_data control. Both Cargo commands exited
101. No row meets rung 3.

The final replay verifies the test and mutation harness against the
same production library. It checks the source, compiler, host, Rust version,
vectors and all three module IR hashes. It compares the static archive
with the installed copy
before running the bypass controls. Full integration counts remain in
evidence.json under their original commands.
