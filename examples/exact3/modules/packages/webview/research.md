# WebView port study

## Method

Keep shipping Rust. Use the same frame validation for the reference
vectors, three-arm tests and Wasm. Match unmodified tests separately
against a scratch overlay. Measure iOS resource admission in alternating
optimized processes, including refusal construction. RSS includes startup
and both arms linked into one binary. This baseline cannot decide adoption.

## Ownership and dependencies

The directory and layout graph examples illustrate checking before
publication and retaining live state until a release. Their native arenas
do not fit the portable target. No original examples changed.
Base snapshot 004 supplies UTF-8, byte comparison, whitespace and hex
digits. Schema supplies framing and Unicode debug escaping, doubles
supplies wire operations and door supplies the diagnostic projection.
The external driver uses the real door supplied by the caller. No local
Exact3 dependency implementation remains.

## iOS decisions

The first slice matched 102 comparisons on all three arms and Wasm,
including randomized ASCII case, termination and empty input. Five
mutations failed. Lean retained 49 of 120 sites. The first Wasm link
failed with "posix_spawn failed: No such file or directory". Clang
requests a versioned wasm-ld. A scratch symlink to rust-lld resolved it.

## Artifact controls

260 comparisons passed per arm and on Wasm. The first-occurrence CSP
mask, Unicode whitespace, bracket and port handling, crash paths,
unsafe Android settings and resize clock all have differential cases.
34 edits failed the oracle. The public controller still uses Rust
collections to project the caller's writable fields. A policy decision
is a K result, including the next event count and f32 height bits.

The initial 100,000 four-URL batches took a median 13,989,496 ns in
Rust and 63,123,124 ns in K. Process RSS medians were 2,367,488 and
2,342,912 bytes. K revalidates UTF-8 on each call and returns a code.
The Rust caller already has str and error values allocate. This small
sample is inconclusive for deployment and shows a regression in time.
See oracle/initial-baseline.json for those pairs.

## Store, reducer and views

At this checkpoint 363 reference comparisons and two private K tests
passed on all arms and Wasm. Short mount output does not publish a new
view. The next call retries with the original image. File-type errors
skip a list entry but stop a clear. 65 mutations failed. Three initial
mutations survived because their chosen individual cases did not reach
the changed branch (empty grants, first insertion and a list without a
matching item). The retained probes use attach-only, second insertion
and a list whose emission would be omitted. No oracle answers changed.

The session image is rebuilt on edit. This simplifies all-or-nothing
publication at the expense of copying unrelated messages. Numeric handles
are u64 but the packed image and count are bounded by u32. The Rust
adapter caches decoded projections to support borrowed return values.
The reducer scans compact JSON from typed values and preserves arbitrary
nested subtrees verbatim. It does not accept arbitrary JSON source text.

## Native integration

The scratch workspace replaces lib.rs, native.rs and artifact_jail.rs.
No original WebView body is linked. The binding presents the same Rust
types, executes OS and ModuleDoor requests and marshals borrowed values.
All twelve enabled tests passed. Registry passed 41 with 23 ignored.
Both suites ran without test filters. Repeating the oracle against the
adapter produced identical answers. The Swift and Kotlin source inspections
remain Rust tests. K also replays byte offsets on the files and seeded edits.
That is weaker evidence than compiling those adapters or running a device.

The integration merge brought base 004, doubles wire helpers and door
debug projection. Removed the unused native door row snapshot. The port
uses the actual caller-supplied ModuleDoor, never a stand-in admission
engine. Doubles framing, ASCII comparison and numeric port parsing now
come from the shared lane. Schema wire and debug helpers and base text
and codec are copied unchanged. WebView's own compact JSON scanner
keeps ranges for nested values. No independent JSON input parser is
needed at this typed ABI.

## Friction and misses

K can represent a compact byte image on all targets. A growable owner
with portable slice methods would avoid rebuilding it, and shared record
imports across targets would remove the fixed join order. An inline u64
shift by 8*i hit LSR0105. Giving the count its own u32 binding worked.
In a private test a duplicated name produced "duplicate Lean function
599". Giving the new test a distinct name resolved that error.

During mutation development the diagnostic "3-arm parity test
seed.lsrk: 3/57 passed" exposed the three weak store probes above. A
subsequent "AssertionError" for state[28] in wv_door caught a selector
matching two branches. The selector now includes the surrounding event.
Two later survivors out of 85 required the empty-authority case and a
successful completion to exercise their branches. The failure reporter
initially listed unaffected probes as well. The final gate uses the
machine-readable counts and requires every selected case to fail.

The larger survey runs one edit at a time per copy. A looping edit in
the initial text sweep needed its runner stopped. Replays now give the
executable eight seconds. A refusal here includes compilation failure,
trap or a nonzero exit, and is weaker evidence than a specific expected
mismatch. The survey prompted new checks for empty frames, truncated
records after a valid pair, output just short of a record header,
malformed UTF-8, CSS spaces, bracket suffixes and diagnostic buffers.

## Initial integrated sample

On compiler 378c10b84, 100,000 four-decision batches took a median
27,657,795 ns in Rust and 180,292,545 ns in K (6.52 times as long).
Median peak process RSS was 2,359,296 and 2,342,912 bytes respectively.
See oracle/pre-audit-baseline.json for those pairs. The earlier run used
dc92ac9bd. The shared host varied between runs. Each arm checks 200,000
admissions and 200,000 refusals, with UTF-8 validation and ABI crossing
on K and Rust error construction on Rust. RSS covers the whole process.
This workload says little about the cost of large live session images,
filesystem work or retained projections.

## Evidence before the audit rerun

The initial integrated harness included malformed caller state, committed URL
retention, refusal and retry, queue cancellation after a grant, release
on destruction, source probes and generated Swift, Kotlin and TypeScript
inputs. The reference catches Rust panics for invalid viewport caps and
scalar durable state on deletion. K returns a status before publication
and the compatibility adapter reproduces the panic. When the partitions key is absent, deletion inserts the null field
in canonical key order.

On Linux with rustc 1.100.1, 478 Rust answers matched and 11 private
tests passed on native O3, native sanitizer with forced checks, Pilot
and Wasm. The 88 targeted mutants failed. Lean approved 630 sites and
retained checks at 323 on each target. All 478 answers matched again
through the adapter. The Linux suites passed 12 WebView tests and
41 registry tests. Registry left 23 ignored. Two ignored macOS-only
Swift probes are compiled out here. Byte search on their inputs cannot
establish Swift compilation or the behavior of a platform index.
No hardware or browser execution is claimed. The Rust reference remains
the shipping implementation.

The default kmutate sample covered all ten local files. Nine had 40
seeded edits each and the record-only file had none. After rerunning
the files with new tests, 354 of 360 edits were refused and six had
equivalent outcomes. The four reducer misses in the penultimate run
involved a truncated key, missing closing brace, short output and
invalid UTF-8. All four now fail. See mutation-survivors.tsv for the
remaining comparisons and oracle/survey.json for per-file counts.
This sample uses a native development build, separate from the
88 targeted three-arm checks. The survey totals combine the per-file
runs, with reruns after fixes. They do not establish exhaustive coverage.

## Audit rerun

The first check after merging the coordinator and reading compiler
Update 2 had 489 tests per build. No WebView entry was present in
SILENT-FINDINGS. Arithmetic already used typed factors. The minimum
viewport, zero and minimum clamped height are now typed constants too.
The CLI returned "unknown subcommand `--version`". With the pinned
checkout the evidence now obtains the compiler revision from git
rev-parse at the actual executable and hashes the executable itself.

A git archive of 465094e47 ran the full check, K-only check with
RUST_TREE unset and benchmark under Linux x86-64. SHA-256 comparison
covered all 43 archived files in the crate. No file changed. The K
source hash and both proof and differential results matched between
the two checks. The tests used the same compiler and Rust toolchain as
the prior integrated sample. Apple Silicon was unavailable. The macOS
timer branch and upstream Swift probes remain untested on this host.

The Rust harness had never called set_zoom or delegate_permission.
It now exercises each permission, boundary zooms, stale handles and
an out-of-range view ID. Rust exposes the result but hides the fields.
Private K tests inspect the stored words. The first diagnostic probe
returned GrantDenied for webview.partition.attach at admission. Granting
the door both required capabilities and passing empty execution grants
let the same probe check the intended administration denial at runtime.
All 33 direct WebView bindings returned in the instrumented adapter run.
The additional CSS export runs internally from wv_style. Both Cargo
suites use the original generated bindings with tracing removed.

K checks the reserved framing sentinel before the adapter allocates
output storage. The signed Android result cannot carry an origin length
with the sign bit set. K refuses that case before packing. Checked
conversions replace narrowing in the harness and adapter. The new tests
cover exhausted view counts, exhausted ephemeral serials, invalid input
after destruction and competing errors for grants, identifiers, iframe
settings, event delivery and reducer state. One early private test failed
with "[LSR0010] mixing operator precedence classes requires explicit
parentheses". Comparing the packed value to its tag boundary fixed the
expression. The scalar length probes exercise limits without exhausting
memory. They give no evidence of successful multi-gigabyte allocations.

All 513 Rust answers matched on each build and through the adapter.
Together with 14 private tests that gives 527 passes per Laser build
and on Wasm. All 98 named mutations failed. Lean approved 632 sites and
retained 323 on each target. The Cargo results remained 12 and 41 passed,
with 23 ignored in registry. The two ignored Swift probes are still
excluded by the Linux target.

The first portable timing trial using wait4 inherited a 24,510,464-byte
launcher peak on both arms. That trial is excluded. Using the system
time executable from PATH, the seven pairs in oracle/baseline.json at 09abb8b79
gave a Rust median of 37,006,663 ns and K median of 120,455,856 ns
(3.25 times as long). Median peak process RSS was 2,330,624 bytes Rust
and 2,363,392 bytes K. The host was shared with other builds.

The independent pre-review survey command completed in one invocation
on the updated checkout. All ten local implementation files were
examined. The record file had zero choices. Of 360 edits, 354 failed
and six survived with zero kmutate timeouts. The output matched the
previous per-file counts and the exact six rows in mutation-survivors.tsv.
Those edits leave the return values and published state unchanged. This
is a default seed-1 sample. It does not rule out other missing cases.
The repository gate also passed offline, including 22 caps tests,
issue format and 1,429 references in 271 LLP documents.

## Response to the independent audit

The reviewer reported 4,252 matching native comparisons. The earlier
coverage notes did not identify which wire forms remained in Rust.
See AUDIT-RESPONSE.md and coverage.csv for the seven types and the
separate platform boundary. The adapter keeps all 1,361 lines, including
the public serde derives. It does not use those derives to implement
the session, policy, storage or queue decisions.

The original tests let an eight-byte write through with only seven
bytes remaining after a nonzero offset when the guard was mutated.
With test_wv_word_capacity, the original function passed in isolation
and the two altered bounds each gave "passed":0 and "failed":1 on
the three-arm test. The check now includes both seeds. A second
accepted comparison only rewrites a viewport of 100 with 100. Its
reason is recorded separately from the six equivalent survey edits.

To exercise the clamp the reviewer could not mutate by line number,
the harness now takes reference bits at and immediately adjacent to
the lower and upper limits. Distinct named cases select the matching
statement inside each function. Class comparison applies only to NaN
results. The nondestructive replay also regenerates the schema escape
ranges from Rust 1.100.1 using the schema lane's oracle/unicode.rs and
checks the committed K table. The existing base 004 snapshot supplies
byte and UTF-8 helpers. The WebView policies use ASCII folding, so
they do not depend on Unicode case conversion tables.

An initial scratch vector harvest reused the older 513-answer example
binary from a different workspace sharing the Cargo output directory.
Cleaning that package's scratch artifacts and rebuilding produced 530
answers. The archive check independently regenerated them and required
byte equality with the committed vectors. The first extraction of the
crate subtree from a nested working directory was empty and reported
"./check.sh: No such file or directory". Extracting the same subtree
from the repository root gave a clean copy.

After the compiler switched to Update 3 the test suite passed all 530
Rust cases and 15 private K tests on native O3, the sanitizer build,
Pilot and Wasm. The 103 named mutations were refused. The compatibility
replay called all 33 exported WebView bindings. The CSS helper is now
private. The runtime gate no longer omits a binding by name.

All 12 WebView tests and 41 registry tests passed. The registry left
23 tests ignored. The two ignored Swift probes were excluded on Linux.
The clean archive retained all 45 file checksums across the full run,
the K-only run with RUST_TREE unset and the benchmark. The K-only run
agreed on the source hash, both proof results, vector and private test
hashes, three-arm results and all 103 targeted mutations.

On the new compiler, the seven optimized pairs in oracle/baseline.json
gave a median of 20,531,302 ns in Rust and 99,172,907 ns in K. K took
4.83 times as long for 400,000 iOS decisions. Both median peak RSS
measurements were 2,355,200 bytes. The changing load on this shared
host precludes attributing any timing change to the compiler update.
