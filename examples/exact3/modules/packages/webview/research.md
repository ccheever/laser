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

## Optimized sample

On compiler 378c10b84, 100,000 four-decision batches took a median
27,657,795 ns in Rust and 180,292,545 ns in K (6.52 times as long).
Median peak process RSS was 2,359,296 and 2,342,912 bytes respectively.
See oracle/baseline.json for seven raw pairs. The earlier run used
dc92ac9bd. The shared host varied between runs. Each arm checks 200,000
admissions and 200,000 refusals, with UTF-8 validation and ABI crossing
on K and Rust error construction on Rust. RSS covers the whole process.
This workload says little about the cost of large live session images,
filesystem work or retained projections.

## Integration evidence

The final harness includes malformed caller state, committed URL
retention, refusal and retry, queue cancellation after a grant, release
on destruction, source probes and generated Swift, Kotlin and TypeScript
inputs. The reference catches Rust panics for invalid viewport caps and
scalar durable state on deletion. K returns a status before publication
and the compatibility adapter reproduces the panic. Missing partitions
on an object now inserts the null field in canonical key order.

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
