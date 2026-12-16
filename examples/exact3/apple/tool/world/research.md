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

The six base files under vendor/base/006 match snapshot 006 byte for byte.
The group uses the base lane's four TOML files unchanged from base/toml.
The snapshot's older 13-word event rows cannot be combined with the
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

The generated native probe compares eight results for each of one million
iterations at seed 0x5e1ec7. The inputs include duplicates, escapes, malformed
JSON, comment boundaries, symbol-like byte sequences, excluded ranges and
mixed whitespace. The iterations share a generator and are not independent
samples of every API. The Wasm and three-arm replay uses the finite corpus
and private state tests. The host builds themselves require Apple tooling.

The first Wasm test exceeded the default stack on the Plant Life manifest.
A 2 MiB stack covers the fixed test-local event arrays. The ABI uses loans.
A second failure came from a stale JavaScript memory view after growth.
The runner now reacquires the view on every return. The original reference
test link also needed an unwind profile. The integration environment removes
those profile overrides before building the actual workspace.

## Faults and missed cases

The deterministic sweep samples up to four mutations per implementation
file. It does not exhaust the possible edits. Header and Unicode data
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

## Integration failures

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

## Measurements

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

The second and final overlays shared a Cargo target with the stock controls.
The carrier uses the build-time CARGO_MANIFEST_DIR to locate the tree.
Reusing it from another checkout produced a duplicate exact-canvas path
in one resident test. The original full-suite failure stays visible.
A repeat of the entire library with a fresh Cargo target passed that test
and all other library tests except the pre-existing Swift ceiling.
The [isolated library result](oracle/controls/isolated.json) records 424
passes, one failure and 43 ignored tests with the same K library. The
default runner and stock controls now use separate target directories.
No assertion was skipped and no source from the reference was changed.

The final full run had 644 passes, eight failures and 333 ignored tests
in 69 outer suites. The eight include the cache collision described above.
The clean library repeat is separate from that count. The 16 world and
seven audit cases all passed, as did both nested mount programs. The
dependent exact-macos passed 128 tests and ignored 77 in 14 suites.

The final differential checked 363 recorded vectors and 11 state cases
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
