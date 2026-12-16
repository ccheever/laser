# What the Apple world port established

## Scope and ownership

The work covers three production files and three test files at the
Exact3 pin. The K archive has no Rust callbacks. At the Rust boundary
the driver lends initialized byte and event buffers, executes requested
filesystem and process operations, and translates the original types.
The source walk, renderer resolution, lock selection, workspace search,
bake order, SDK fallback and export checks use separate continuations.
K validates request identities and stages output before publication.

The first adapter kept two maps of shader names. A per-row K verification
byte replaced both maps. It is written only after successful verification.
The immutable ordered world keys supply the index for the directory store.
A later change removed the adapter's directory map, intermediate dependency
vectors and list of verified blobs. K owns frame allocation, writes and
commits on growable host loans. Rust reconstitutes the map only for a
test expecting a BTreeMap. The host still owns live OS paths, process
handles and physical backing capacity. There is no persistent K pointer
into a returned ABI borrow.

The private set rows and TOML helpers require the fixed join order.
No shared type was forked. The frozen job, request and completion layouts
use 17 and eight u64 cells at the ABI. The public renderer enum crosses
as a zero-based tag. The current compiler supports shared numeric records,
but it does not make private vendor functions public or permit retaining
a slice after the invocation. No additional owner-module shim was needed.

## Dependencies

The six base files under vendor/base/007 match snapshot 007 byte for byte.
They have the same bytes as snapshot 006.
The group uses the base lane's four TOML files unchanged from base/toml.
Snapshot 006's older 13-word event rows cannot be combined with the
16-word reader, diagnostic and inline rendering operations used here.
No other Exact3 crate body was copied. World headers and hook templates
are committed K data. The path and flag writers, binary framing, ordered
name sets, release guard matching and renderer projections are local K.
The non-ASCII Debug escape table is a set of transition points computed
with pinned rustc. A fresh harvest verifies it. K can build with the
Rust source absent.

## Evidence and limits

The observation harness compiles the original world modules in a small
test crate. It records raw bytes, order and errors. Its audit observer
runs the seven original audit tests. The other observations include
target selection, manifest and table cases, and a process fixture that
records Cargo, nm, SDK and linker arguments. Only that fixture uses
recording programs. The real Cargo overlay replaces the three modules
and links generated bindings, checks the three test files byte for byte,
then runs unmodified assertions with the actual tools.

The generated native probe compares eleven results for each of one million
iterations at seed 0x5e1ec7. The inputs include duplicates, escapes, malformed
JSON, comment boundaries, symbol-like byte sequences, excluded ranges and
mixed whitespace, Cargo artifacts, TOML assets and renderer policy. The iterations share a generator and are not independent
samples of every API. The Wasm and three-arm replay uses the finite corpus
and private state tests. The host builds themselves require Apple tooling.

The first Wasm test exceeded the default stack on the Plant Life manifest.
A 2 MiB stack covers the fixed test-local event arrays. The ABI uses loans.
A second failure came from a stale JavaScript memory view after growth.
The runner now reacquires the view on every return. The original reference
test link also needed an unwind profile. The integration environment removes
those profile overrides before building the actual workspace.

## Faults and missed cases

The original deterministic sweep sampled up to four mutations per
implementation file. The audit refresh samples 40 for each changed corpus. It does not exhaust the possible edits. Header and Unicode data
contain no eligible expressions. Two early set mutations stopped making
progress and were terminated by PID. These are process failures, not
mismatched answers. Subsequent sweeps cap CPU time. The per-file reports
record what kmutate labelled refused, including build failures. The
separate seeded substitutions require failed tests.

Survivors exposed missing checks for a read failure, space exactly equal
to a parser prefix, inline example tables, white-space-only diagnostics,
stale completions, short path buffers, table quoting, command variants,
Cargo output selection and the operation code requested by a stage.
New fixture and private cases rejected those changes on replay. The
remaining equivalent offset guard is explained in mutation-survivors.tsv.
The small trial budget is a limit on evidence for unexercised failure
paths, unusual filesystem encodings and manifests outside the corpus.

## Earlier integration runs

The first full overlay recorded 645 passes, seven failures and 333 ignored
tests over 69 outer suites. Nested Cargo reports are counted separately.
All seven failing test names also failed in the disposable unmodified
checkout. See [the control output](oracle/controls/results.json). They
cover the Swift source ceiling, a Caltrain error-text mismatch, missing
row-recycle and origin anchors, two missing bindLinkMenu compilations,
and a missing SVG fixture anchor. None of the tests or limits was edited.

The separate ignored simulator test reached asset baking. The game's own
version check rejected the installed Bun 1.4.2 because the pin is 1.4.5.
It stopped before binary and framework assertions, including the Hello
control. No successful simulator build or rung 3 is claimed.

## Initial measurements

Nine alternating release pairs each ran 100,000 asset admissions on the
same four frames. Median elapsed time was 3.811 ms for Rust and 0.795 ms
for K. Separate processes reached peak RSS of 2,998,272 bytes for Rust
and 2,834,432 bytes for K, including the test runner in each. See
[bench.json](bench.json) for every pair. The initial measurement mistakenly
included compiler children. The final measurement launches an isolated
child per arm and samples its maximum resident set alone.

Both paths count error bytes. The Rust path constructs its original
error and converts the error to a String. K writes to a reused 128-byte
destination. That boundary and the shared machine limit what the timing
can establish. It gives no estimate of full build performance. No
build-time or memory threshold was relaxed.

The native linked driver reproduced all 193 observations from four
world builder fixtures. The separate join with controls, diagnostics,
symbols, selection and seeds built 222 source files, with 8,986 approved
and 5,267 residual sites. The group alone built with 2,256 approvals and
1,336 residuals. Residual checks still execute at run time.

## Cargo cache isolation

Two early overlays shared a Cargo target with the stock controls.
The carrier uses the build-time CARGO_MANIFEST_DIR to locate the tree.
Reusing it from another checkout produced a duplicate exact-canvas path
in one resident test. The original full-suite failure stays visible.
A repeat of the entire library with a fresh Cargo target passed that test
and all other library tests except the pre-existing Swift ceiling.
The [isolated library result](oracle/controls/isolated.json) records 424
passes, one failure and 43 ignored tests with the same K library. The
default runner and stock controls now use separate target directories.
No assertion was skipped and no source from the reference was changed.

That full run had 644 passes, eight failures and 333 ignored tests
in 69 outer suites. The eight include the cache collision described above.
The clean library repeat is separate from that count. The 16 world and
seven audit cases all passed, as did both nested mount programs. The
dependent exact-macos passed 128 tests and ignored 77 in 14 suites.

The Update 6 differential checked 363 recorded vectors and 11 state cases
on each of optimized native, sanitized native, Pilot and Wasm. All 35
explicit substitutions failed a test. The fresh 17-file sweep at the
compiler pin recorded 59 refusals and the one equivalent guard out of
60 trials. The Wasm replay build recorded 3,170 approved and 1,347
residual sites. The checker records both successful runs and unmodified
failures in evidence.json. Rung 3 remains blocked.

## Update 6 simulator retry

The old PATH failed the Bun gate again. An existing Bun 1.4.5 package
cache supplied the requested executable without installation. The
unmodified simulator test passed on both the stock and linked trees.
Both builds wrote the same table, lockfile, shaders, assets, metadata,
haptics and bridge sources. The manifest comparison substitutes only
the workspace prefix. All 27 isolated exports and the ordered library
lists agreed. The Plant Life executable and internal symbol listing
differed. See oracle/controls/simulator.json for the boundaries.
The case stays in Rust and now exercises the K build through both
applications. The row moves from partial at rung 1 to replayed at rung 2.

## Update 7 and adapter checks

The Rust adapter used to collect a second list of borrowed map entries
in each of the staging and archive loops. It now lends the original
ordered strings to at_world_capture and uses at_world_borrow for the
indexed fields K requests. Both initial and final source generation use
at_world_assembled. The target job builds the Rust return map only after
the archive succeeds. The production export path lends K's frame bytes
straight to verification. A Rust set survives only where the original
tests request one. Header comparisons borrow the returned string and
retain no cache. The existing K operations covered these changes.
None of the 17 implementation sources or their K replay cases changed.

The real host still provides std::fs, Cargo, xcrun, environment access
and the backing memory. A Rust caller that already has a serde_json Value
lends its serialized bytes as an argument. K parses the bytes and selects,
validates and orders the surfaces. The live app.json job reads raw bytes
directly. No functional parameter of these world interfaces is a float.

A fifth fixture compares the isolated target child with the original
Rust selector. The recording driver produced 207 identical observations.
The checker now withholds one generated binding call at a time in a
scratch-only copy and requires the omission to be reached and detected.
All 40 omissions were rejected, including the target entry. The production
Cargo overlay uses the original generated bindings without these hooks.
The 35 explicit K faults are a separate replay. The 60 sampled trials
retain their 335a4d45 pin and per-file hashes in oracle/sweeps/provenance.json.

Update 7 raised the native approved count by one to 2,257 of 3,592 and
the Wasm replay count to 3,171 of 4,517. The runner passes one complete
test file to each laser test call. It checks the process exit and exact
passed count. A mutant must give a failing test report.

The fresh release benchmark paired 100,000 admissions nine times on a
loaded host. Median elapsed time was 4.728 ms for K and 9.675 ms for Rust.
Peak RSS was 2,850,816 bytes for K and 2,998,272 for Rust. These are
whole-process measurements for that workload alone.

The full pre-edit run on 335a4d45 passed 645 Apple cases, failed the same
seven as stock, and ignored 333. The linked Cargo cache isolation worked.
One dependent test could not create a Unix socket in the long temporary
path. The same test binary passed with a short path. An intermediate
repeat then hit a separate Swift resting-offset precondition. The
pre-edit records are in oracle/controls/update6.json. The launcher now
uses the lane's scratch root for the Rust tests' temporary files.

## Pre-audit linked checks on 3214567e

The unmodified world filters passed all 23 tests and both nested mounts.
The simulator test passed again. Its stock comparison has the same
matched outputs on both pins. The fresh Apple suite passed 645, failed
seven and ignored 333 across 69 suites. All seven failures match the
stock set. The pre-audit checker exited nonzero on that set.

The first full macOS run and its repeat each passed 127 cases, failed
one and ignored 77. The AppKit probe after a 0.2-second wait also
failed on stock with “only the resting offset is due”. A final linked
run passed 128, failed zero and ignored 77. No test changed. The
additional exact-session-ios suite passed 71, failed two and ignored
86. Stock reproduced both failures, the missing captured design error
context and the absent action save fixture anchor. The separate results
are in [dependents.json](oracle/controls/dependents.json).

The root join at e8e8008207 still applies an obsolete rename after the
catalogue_inputs vendor changed to the same TOML reader as world.
Without catalogue_inputs the normal join built 338 sources. A scratch
experiment bypassed the rename after asserting byte equality and built
all 353. This is not a passing full root check. See
[join.json](oracle/controls/join.json) and the request in NOTES.md.

## Independent audit follow-up

See [the response](AUDIT-RESPONSE.md) for each reproduction and the
guard tests. The Rust-only parser oracle in scratch extracts both world
metadata functions and the Cargo filename selection from the pinned
source. Only the file read and process output are supplied in memory.
The fixed observations still call the original functions through a
filesystem fixture. The generated grammar includes missing and wrong
types, inline and array-of-table examples, either rendering dependency,
invalid syntax, duplicate keys, Unicode escapes and raw CR. The
archive probes vary reason, target, extension and final line ending.

On the new adapter, a sparse 268,435,454-byte input needs a 4,096-word
initial event loan. The text loan still has the input length. Dense
inputs may require several passes. This trades repeat parsing on growth
for smaller loans and a representable ABI length. The 100,000-admission
benchmark rerun measured 1.054 ms median for K and 5.938 ms for Rust
over nine pairs, with process peak RSS of 2,899,968 and 3,014,656 bytes
respectively. The timing concerns asset admission alone.

The native group build also passed with RUST_TREE, EXACT3_BASE and
LANE_ROOT unset. The no-lane replay passed 412 cases per native arm.
This machine ran macOS arm64. Linux execution remains unverified.
The earlier TOML join issue is resolved. The current [shared build
probe](oracle/controls/join-current.json) found a separate duplicate
numeric implementation in canvas and the engine vendor. The same
graph with only canvas omitted built 408 sources including world.

The post-audit comparison exited 0. The linked world filter passed 23
tests and two nested mounts. The macOS dependent passed 128 tests and
ignored 77. The Apple suite passed 645, ignored 333 and reproduced the
same seven failures as unmodified Rust. The earlier Bun 1.4.5 package
is now a dangling cache link. The separate simulator rerun hit the same
Bun 1.4.2 asset bake refusal as stock, before the binary assertions.
[The audit response](AUDIT-RESPONSE.md) distinguishes the rerun from
the earlier complete simulator comparison.
