# Slice study

## Earlier checkpoints

[observed] The oracle recovers six calls from outcome.rs. Twenty seeded
calls add repeated and UTF-8 failures. The first comparison checks the
decision, so incorrect diagnostic text could survive. Snapshot 001 supplies
validation and byte comparison. No cross-file record signature is needed.

[inferred] Benchmark the accepted expected write failure for 100,000 calls
per sample. Alternate order for nine pairs, compare Rust then K nanoseconds
and record whole-process peak RSS separately with time -l. Prepack inputs.
This includes validation and FFI, excludes packing and cannot predict
engine throughput. K was slower in all nine initial pairs (bench.json).

[observed] The expanded pass compares each Outcome and its Report text
byte for byte. The field corpus round-trips Notes inputs through stock
toml and compares typed values with K token streams. K uses the current
base number port and snapshot 001 text. The adapter reads the real Notes
file including multiline strings. Unmodified engine-worker exercises
both direct and worker calls, automatic presentation and the full flag.
Rust still implements snapshot application, turn records, engine calls
and the remaining runner. The weak evidence is arbitrary TOML outside
the fixture dialect (quoted keys, dotted tables, Unicode escapes,
nondecimal numbers and exact serde error prose), nonprinting Unicode
in Rust Debug, and exceptional host traces outside the dependent suite.
The byte stream has a depth limit of 64. Native record imports do not
eliminate the join over a private mutable cursor and the vendor modules.

[observed] labels.lsrk owns the binding table and byte pool within
growable loans. A handle bank adapts opaque Engine capabilities. The
first rebinding mutation survived all 274 tests. It assigned zero to
the new ticket after removing the old association. Checking the first
name for the new ticket caught it on the next run. All 18 mutations
are now refused. All 271 generated answers also agree on the overlay.
The ABI still cannot own the associated Engine types or call a generic
Engine. Porting more of the driver requires a closed interface for each
observation and a lifetime contract for the snapshot and capabilities.

[observed] The observation pass moved sorted cancellation output, read
membership, ordered work, write and source comparisons, verdict equality,
width and source boundary checks into K. The full runner still builds
Rust observations. The private loan test checks capacity failure, retry,
two different comparison modes, and a split UTF-8 scalar. This is weaker
evidence than a complete independent trace of a failing Engine.

[observed] The final pass matched the same 271 Rust vectors, passed
four private tests on each build, and rejected 25 mutations. The five
unmodified outcome tests and 41 engine-worker tests passed with this
overlay. The only integrated coverage row is tests/outcome.rs. Input
declarations, the handle bank and the generic engine boundary remain
Rust. The copied engine API model includes verdict definitions,
but this driver compares verdict text from the engine. Only host uses
the model functions directly.

[observed] At the steering merge the actual joins had no duplicate
declarations, unbound calls, dynamic eq_at needles, signed 64-bit
slices, exported arenas or arithmetic with f32 literals. The largest
local in any replay was the painted 24 KiB buffer. The linker now
sets an explicit stack. A scan checks the production and test joins
before execution. The adjusted checkout paths passed native and Wasm
builds with the reference omitted. The base files matched snapshot 002
byte for byte and moved to that numbered directory.

[observed] The steering run matched 286 Rust vectors with five private
cases and 38 refused mutations. The first CRLF continuation vector
failed in all three arms. Rust keeps CRLF inside the multiline value
but trims the leading line break. The fixed parser agrees, including
quoted keys, escaped Unicode scalars, escaped newlines, integer radices
and separators. outcome.lsrk contains a frozen table of half-open
ranges for Rust string Debug, computed once from the pinned toolchain
by checking which scalar strings begin with a Unicode escape.

The post, drain, response and take decisions now run in K. Take uses
explicit requests for Engine revision, Snapshot apply and optional ack.
The adapter transports the returned revision and forwards the failing
completion. Both unmodified test packages passed. The table representation
does not cover all legal TOML inputs such as dotted keys or serde's error
text. The reader still constructs Step values and the Engine adapter
retains open associated capability payloads and the outer loop.

[observed] Compiler refresh to 378c10b8 with Rust 1.100.1. Both
targets built with the stricter name checks and the detached program
matched the source hash. The only arithmetic-literal candidate is a
vendored f64 operation. All 291 cases passed four ways. All 38 mutations
were refused, and the overlay matched all 286 answers and passed 5
slice and 41 worker tests. Updated the timing and peak RSS samples.

## Update 5

[observed] The earlier checkpoints describe the code at those pins.
The current join takes the published 007 files unchanged, drops their
sibling imports and lowers public record declarations for the single
compilation unit. The build compares all copies with the published
snapshot. Rust 1.100.1 changed the Debug escape intervals. The new oracle
regenerates them over every Unicode scalar before accepting a run.

[observed] The compact fixture scanner and its fixed 64-level stack
have been replaced by the 007 TOML reader. slice_document follows parent
and sibling links, handles the sorted table keys and emits step tags,
quoted text, integer digits and narrowed float bits. The generator varies
arrays, nested tables, malformed strings, invalid bytes, integer bounds,
quoted headers, multiline continuation and CRLF. For numeric results two
NaNs agree regardless of their payload. Every other float is compared by
bits, including the sign of zero.

[limit] The worker exercises delivered and presented schedules. Rust
still holds the arbitrary Engine and its associated capabilities, invokes
the engine, constructs the typed Slice and Step values, and runs parts of
the outer loop. The generated comparison checks syntax acceptance and the
decoded transport for the tested grammar. It does not verify all schema
errors. The public parse diagnostic still lacks Rust's source excerpt.

## Standalone audit

[observed] A clean git archive ran the driver on macOS arm64.
SHA-256 checks before and after found no changed file in the crate.
Only painted ran its generator on Linux x86-64. An additional check
instrumented the entry of each function in a disposable unoptimized
Wasm build with a fresh hit flag. The replay executed all 37
functions defined in the local implementation files. This establishes
entry coverage only. The ordinary replay used the uninstrumented build.

[observed] Exact-fit label storage, invalid UTF-8, duplicate observations,
TOML scratch exhaustion and simultaneous event failures distinguished
changes that the positive traces alone missed. Equal labels, a redundant
final read at EOF and the impossible zero-word TOML success are explained
in mutation-survivors.tsv.

## Third audit

[observed] The optional 64-bit probe used a string of 2^32 ASCII bytes,
then a four-byte scalar and a literal handle-shaped suffix. The output
matched the entire payload and its surrounding bytes. The run recorded
8,593,817,600 bytes of peak RSS in oracle/large.json.

The overlay uses field handles for Outcome names, expectations, failure
sites and explanations. Equal single sites share an identity after K
compares bounded byte windows. K selects the status, formats the report
and copies or quotes each piece via slice_part. The TOML input, typed
event graph, packed list of handles and report index still have u32
limits. The engine and typed conversion boundaries remain partial.

## Recorded measurements

[observed] Lean approved 962 sites on native64 with
680 residual and 962 on wasm32 with
680 residual. The generated comparisons in the README use
the same static library as the overlay. Baseline median paired time was
368,792 ns in Rust and 2,771,083 ns in K. The separate single-sided
processes peaked at 1,966,080 and 1,982,464 bytes of RSS
respectively. These microbenchmarks use prepacked inputs on a shared host.
