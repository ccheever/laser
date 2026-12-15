# Engine API study

## Ownership and local dependencies

[observed] The API declares receivers. The session, worker and core
engine implement them elsewhere. Keeping individual method numbers in
engine.lsrk made the defaults testable without a Rust engine. An untimed
replay issues an ordinary request, and a timed one returns a refusal
without invoking the receiver. The mapping probe counts clock callbacks.
The table in README records each receiver and the state it can change.

[observed] Local model.lsrk and types.lsrk encode the used exact-model
metadata, kinds and verdicts. scene.lsrk implements the exact-scene
observation helpers and capture policy. The session retains the byte
store and the actual scene revision. images.lsrk implements image batch
admission against six-word rows. Its second pass publishes only after
validation. The scope check makes one comparison for a whole batch.
The companion fixture uses one image per scope with up to two equal
reports. The trace asserts those bounds. Its shadow of prior dimensions
updates only after acceptance. The conflict and retry test checks an
additional private invariant. Full companion target resolution, layout
and presentation remain Rust.

[observed] collections.lsrk and types.lsrk include exact-collection-api
records, all store remedies, dynamic origin refusals and the oversized
batch formatter. dependencies.lsrk computes collection_id with two
big-endian length prefixes. The cases include a block-crossing name and
partitions whose unframed bytes coincide. The location adapter validates
UTF-8 and lends a word arena. Store mutations stay with the store.

[observed] The vendor directory records base snapshot 002 (text,
number and JSON), the collection remedies, location store and URL,
manifest string quoting and store/operation SHA-256. The joined build
normalizes indentation. wire.lsrk, codec.lsrk, drawing.lsrk and
images.lsrk specialize field lookup, duplicate detection and validation.
The arrival reader accepts reordered fields and ignores extra members.
The adapter forwards serde primitives, keys and enum choices to the
selected Rust format. Most lib.rs derives still require the caller's
generic Rust visitor. An arbitrary F or A on Turn can implement its own
serialization, default and equality outside this crate.

## Evidence and limits

[observed] The gate checked 58,759 inputs. The default harvest recorded
25,789 calls from 59 of 70 tests. The selected harvest recorded 32,202
from 96 of 108. Two ignored cases yielded another 98 calls. The stock
oracle supplies 602 supplementary cases. The separate matrix replay
consumes all 66 selected rows and both drawing selections from stock
test runs, covering the configuration test missed by runtime tracing.
Borrowing and inventory cases require the Rust compiler. Counts are
observations of this run and can change with thread scheduling.

[observed] Of the 58,089 logged calls, 12,474 are open receiver
requests. The harvest records argument Debug bytes at method boundaries
and raw clock bits. K selects the receiver and checks byte lifetime,
serial, result range and release. The trace contains the receiver's
verdict when applicable. That verdict is input to K. CoreEngine still
interprets the payload. The remaining calls exercise helper, authority
and scoped batch operations. Stock Rust answers boundary cases.
The harness checks unmodified test and receiver trees after restoring
the overlay. The dependent and API tests execute the native K library.

[observed] The issuer requests an exclusive lock, fresh entropy and
publication or release in order. K uses SipHash-1-3 for the std path,
with separate zero-key hash comparisons. The no_std path uses a salt and
serial. Generation checks compare range, reuse and freshness across
10,000 generations and two children. Random outputs cannot be compared
bit for bit across processes. This sample cannot prove global uniqueness.
The drawing serial has its own lock and explicit exhaustion refusal.

[observed] Native -O3, ASan/UBSan with forced checks, Pilot and Wasm
each passed 366 tests. There were 284 frame chunks, 14 K checks and 68
matrix cases. The standalone K build passed all 14 checks with RUST_TREE,
LANE_ROOT and KPORT unset. Lean approved 1,561 of 2,291 sites for each
API target, leaving 730 runtime checks. The replay Wasm build approved
2,036 of 2,959 and the separate matrix builds approved 148 of 178.
Native comparisons matched 10,009 readings, 3,072 verdict and access
count cases and 20,000 viewport cases. The sweep varies six identity
and authority faults, three classes, two doors, four outcomes and two
window sizes. All 66 API mutations and three matrix edits produced a
failing K test. The reduced mutation corpus keeps two requests per method,
six examples of frequent operations and six per issue class and ticket
equality combination, subject to availability.

[observed] The explicit ignored probes on stock Rust failed as follows.
The selected suite leaves them ignored. The separate comparison requires
the same failing test names and printed observations on each build.

~~~
native::a_refused_publication_cannot_issue_a_callback
[(true, false, Accepted, ["2"], 1), (true, true, Accepted, ["2"], 1)]
native::rebuilding_only_the_companion_discards_the_old_native_callback
[(false, Accepted), (true, Accepted)]
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 99 filtered out
~~~

## Authoring friction

[observed] Pin dc92ac9b accepts public records made of fixed-width
integers. Geometry uses floats. Authority uses private checked records.
Functions pass nested records. The update removed no joins or duplicate
declarations here. types.lsrk remains the single declaration site.
Fixed arrays of scalars led to four named rectangles and five named edge
sets. Assigning a nested record in full avoided an invalid assignment
target. Naming row counts before image loops allowed Lean to verify
bounds on both targets. Full reproducers are in the lane BLOCKERS.md.

[observed] The first offline build reported “can't checkout from
'https://github.com/expo/ibex3': you are in the offline mode”. One locked
Cargo fetch resolved it. The first native links produced E0514 and
“requires panic strategy abort”. Use the reference toolchain, the same
panic convention and Cargo unit output paths. Clang reported
“posix_spawn failed: No such file or directory” for wasm-ld-21 until
the scratch linker alias was installed. The test logger initially moved
a CapabilityInfo (E0382) and had a formatting argument count mismatch.
The final logger borrows the capability and writes one line per batch.

[observed] The first adapter expansion put a method's closing brace in
column one. The receiver inventory splits at a module-level closing
brace. It lost Engine::deliver and Engine::replay_delivery and reported

~~~
default: q-http: unresolved Rust protocol exact_engine_api::Engine::deliver; name a receiver enabled in this configuration
default: q-http: unresolved Rust protocol exact_engine_api::Engine::replay_delivery; name a receiver enabled in this configuration
test result: FAILED. 59 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
~~~

The source generator now restores the original closing indentation.
The inventory reader, receiver list and tests are unchanged.

[observed] The joined source audit checks duplicate and unresolved
names, view element types, byte comparisons, arithmetic with float
literals and array sizes. The local URL scratch is 768 words. The full
Wasm replay uses a 1 MiB link stack. The primitive regression exercises
nonzero reads, bit counts, conversions, copying and dynamic comparisons.
The first expanded Wasm run reported “wasm32 Lean certify gate failed
(2018/2957 sites Lean-certified)” at ea_draw_wire_vector. Moving the
list-offset loop into a helper with an explicit local count fixed it.
A hyphen in the temporary matrix mutant name produced the undeclared C
identifier matrix_BASE_CONTEXT. Using changed_matrix.lsrk produced actual
test failures on the mutations.

[observed] I ran the gate in stages after these corrections. All 70
default and 108 selected API tests passed. exact-engine-worker passed 41.
The adapter also matched 103 collection cases, 62 scoped batches and
28 image and drawing wire cases. The two ignored failures matched stock
and harvest. No timing run was repeated after the original baseline.

## One arrival_ingress baseline

[observed] I ran ./check.sh bench once on the shared Linux x86-64
host, using the same optimized artifacts as the native comparisons.
The workload returns complemented finite nonnegative ingress or zero.
All 4,096 readings from seed 0x7ec3 were checked before timing.
Each sample traversed that array 256 times. After warmup the first
implementation alternated. A second Rust traversal measured timing
variation. The K samples include the generated ABI. The live input
array occupies 32,768 bytes and the result accumulator 8 bytes.
Neither loop allocates heap storage by construction. These are storage
counts, with no measurement of process RSS or compiler stack spills.

~~~
arrival_ingress samples_ns elements=1048576 input_bytes=32768 result_bytes=8 heap_bytes_in_loop=0
pair=0 rust=3997865 k=3141145 rust_repeat=3795925 sum=2899414331082552320
pair=1 rust=4161933 k=3139151 rust_repeat=3705977 sum=2899414331082552320
pair=2 rust=3833667 k=3177172 rust_repeat=3662865 sum=2899414331082552320
~~~

The paired change in elapsed time, K relative to Rust, had median
−21.4% and range −24.6% to −17.1%. The second Rust run relative to
the first had median −5.1% and range −11.0% to −4.5%. This single
small workload with appreciable timing variation gives no estimate
of whole-engine performance.
