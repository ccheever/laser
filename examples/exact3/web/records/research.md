# Web records experiments

## Publication names

The first oracle covers the three nested and literal path cases in
provenance_tests.rs. It adds empty, Unicode, incomplete and malformed
names and 24 deterministic byte sequences. The adapter can pass an OS
path as bytes. K chooses the replacement character, consumes malformed
runs according to base_scalar from base 006, and maps separators only for
Windows. No pointer outlives the writer. On a short buffer the caller
discards all scratch bytes. The Windows flag has a K test only.

The [paired samples](bench.json) give median times of 18.5 ms in Rust
and 132.5 ms in K for 500,000 calls after one warmup, with median
process high-water marks of 2,280 KiB each from Linux VmHWM. The first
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
and splice), cli/op (version and exit code) and base 006 (UTF-8, numeric,
digest and JSON primitives). The scratch join selects reachable vendor
declarations before the frozen types and group functions. No Rust body
is needed for that build. The Rust adapter converts a completed diagnostic
to the exact-diag carrier and owns the OS read. The first provenance
integration filter passed 12 tests including ignored declarations.

## Provenance and receipts

The typed readers use base 006 pull events, storing offsets into the
original document in an arena discarded at return. UTF-8 keys compare
after unescaping. An ordinary query checks the entire element table
before answering, even if an earlier key matched. Private Rust harness
modules in scratch exercise the original bodies. File stamps and
canonical paths are normalized *after* reading the Rust answer. The
first receipt fixture used a symlinked path and got the correct
different-app refusal. The harness now canonicalizes the input.

K merges the sorted raw source and asset maps, converts invalid UTF-8
to a SHA-256 identity, computes a two-pass ordered diff and appends the
Wasm change last. Receipt output uses the exact step and option order.
The adapter still reads previously admitted values into Rust for the
next build and executes file operations. A byte writer owns no published
bytes after a refusal. Individual reader and serializer checks include
empty, maximum and signed stamp fields and reordered old and new names.

The codec evidence does not establish all serde visitor behavior. A
typed mismatch in a range can yield -3, and positional struct notation,
unknown-field skipping at arbitrary depth and full optional desktop
publication fields need separate tests. No parity claim for these cases.

## Site projection and boundaries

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

## Differential evidence

The Rust oracle produced 192 vector groups. The build fixture includes
a missing range that becomes an explicit JSON null in the Rust result.
The initial raw object copy omitted the field. The reader now reinserts
it before returning the selected object. Additional cases check signed
stamps, changed inputs, malformed escapes, control characters, surrogate
pairs, missing line and column fields, a trailing comma, empty records,
invalid UTF-8, unavailable buffers and all four directory words.

Native generated inputs use seed 0x5eed. The independent example borrows
the pinned Rust declarations and post-read code in scratch. One million
lossy keys, one million provenance queries and one million receipt queries
matched, including refusals. The generator varies raw bytes, lengths,
nested objects, key names, controls, Unicode, escaped characters, versions,
numeric values, truncation, binary versus text tags and single-byte
corruptions. A trial erroneously passed Some(app) to K and None to Rust,
first differing on input 393. Both sides now skip this optional check
in the generator. Fixed cases exercise the canonical app comparison.
These distributions do not exhaust serde's grammar. Counts are by
generated case and include repeated malformed prefixes.

Nine unmodified provenance cases passed including the hourly example.
The generated test binding logged 10,596 completed calls under their
test thread names. The log checks that every case reached K. Separate
native negative controls replace one generated entry at a time with an
immediate default result. Each of the 26 controls is required to fail its
own output assertion. The bindings in the linked suite never include the
early-return switch. These checks cover the ABI. They cannot establish
that every caller in a partially ported source file bypassed Rust.

## Joining and compiler friction

The private dependency selection removes unreachable declarations and
uses a single indentation style. The lead import check passes for the
group and for embed, facts and records together. The ten-group assembly
and the nine-group control without records both failed with
`ValueError: sanitize/vendor/contract/url.lsrk: missing CtUrlRefusal from shared.lsrk`.
Without sanitize the file with edits reaches mixed indentation at
WebEditsShift. See [the note for the lead](NOTES.md).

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

The grouped per-file [kmutate reports](mutations.json) use a fresh copy
for each change. The latest run of each of the 12 implementation files
accounts for 432 seeds. The runner refused 424. Eight survive with the
same result on the checked domain, explained in the
[survivor ledger](mutation-survivors.tsv). These include the duplicate
sticky failure check and comparisons that differ only for an impossible
empty successful result. The writer bridge itself offered zero sites.

Counts use kmutate's classification. A runner timeout on a nonterminating
mutant is a nonzero command exit, counted as refused by kmutate, even
when the outer tool reports zero timeouts. Some path and reader loop
changes were stopped by the inner Node time limit. Do not interpret every
refusal as an observed differing byte. Initial survivors led to tests
for truncated frames, pool exhaustion, exact-fit buffers, invalid text,
clock fields, URL lists, absent ranges, surrogate escapes, directory
limits and sticky status on short returns. The script rechecks the
unmodified Wasm replay before each sweep. The [23 selected faults](seeds.json)
also failed individually at the named Wasm assertions. The combined
mutation replay checks the three Laser arms.

## Whole-package comparison

The [web log](oracle/failures/exact-static-web.txt) has 1,033 passed,
50 failed and 250 ignored before the separate documentation retry.
These counts take the last summary per Cargo target. A nested browser
test launches another copy of std_site. Its failure is part of the
enclosing test. The 50 top-level failures all occur in the lead's
[unmodified control](../oracle/failures/stock-exact-static-web.txt)
at the same panic locations. The final run has one fewer nested std_site
panic than the control. This comparison checks the fault location and
test name, without claiming equivalent timings or output on all inputs.

The failures include unavailable esbuild, unavailable loopback servers,
Git input inventory in an archive without an index, old Contract boolean
syntax, changed fixture expectations, publication hashes and byte ceilings.
The source pin and expected outputs remain unchanged. The initial rustdoc
invocation gave E0463 for contract, contract_lower, exact_core_engine
and exact_plan_kernel_helpers. One earlier full trial passed the
documentation test directly (1,034 total passes).

The separate web documentation retry passed its single test. The
[dependent log](oracle/failures/exact-sdui-server.txt) shows the only
failing target in the final exact-sdui-server run. Thirty-nine tests
passed, one failed and none were ignored. The demo's Chromium test fails
at sdui/server/tests/sdui_demo_e2e.rs line 305 on the sandbox listener
bind to 127.0.0.1. The Linux offline wrapper refuses Internet sockets
before use. The earlier dependent rustdoc failure on exact_vector did
not recur. The full command exits nonzero. No row meets rung 3.

The final replay adds test-only boundary cases to the same production
library. It checks the source, compiler, host, Rust version, vectors and
native IR hash and compares the static archive with the installed copy
before running the bypass controls. Full integration counts remain in
evidence.json under their original commands.
