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

[observed] collections.lsrk and types.lsrk include the used parts of
exact-collection-api, the store remedy table, seven fixed origin reasons
and the oversized batch formatter. Dynamic origin reasons with fields
and full store row ownership are missing. dependencies.lsrk computes
collection_id with two big-endian length prefixes. Tests include a
block-crossing name and a pair of partitions whose unframed bytes
coincide. The location adapter validates UTF-8 and lends a word arena.

[observed] The checkout provided no numbered snapshot for these helpers.
Unchanged copies and source commits are in vendor/base (number and text),
vendor/location (store and URL) and vendor/operation (SHA-256 from
store/operation). The build normalizes leading indentation on the joined
stream. codec.lsrk writes and reads the compact Arrival forms, including
negative zero, and images.lsrk writes compact ImageSize JSON. These
specialized operations leave generic serde, arbitrary field ordering,
alternate formats and the other derive surfaces unimplemented in K.

## Evidence and limits

[observed] The differential run produced 46,115 vectors. They include
45,615 calls logged from the pinned tests and 500 additional examples
and seeded cases. Both enabled suites have 100 percent of their test
names accounted for in evidence.json. The default harvest captured 21,904
calls from 59 of 70 tests. The selected harvest captured 23,685 from 96
of 108. The other cases exercise the Rust compiler, source inventory
or configuration. Two separately executed ignored cases added 26 calls.
A name with a positive count establishes that calls from that case ran
in K. It cannot show that every engine input did. Coverage therefore
retains partial status for the integration scenarios.

[observed] Unmodified Rust libraries answer independent vectors. The
harvest takes original construction, issue, check and admission answers
from the instrumented bodies and scoped batch results from the fixture.
The replay compares captured arguments, answers and observed ticket reads.
Generation freshness checks use the Rust range and equality relation.
A process-random generation is not a stable bitwise oracle. The K no_std
mixer takes a per-process salt and an exclusive serial. The Rust shim
supplies serialization and entropy, including a separate mutex for the
drawing counter. A native probe checks 10,000 generations and two child
processes. This sample cannot prove global uniqueness. Unlike the Rust
Arc, a drawing stamp is a non-recycled serial with explicit exhaustion.

[observed] All 219 replay chunks, six hand checks and three vendored
checks passed on Native -O3, forced-check ASan/UBSan, Pilot and Wasm.
Lean approved 993 of 1,383 sites for both API targets. The 390 residual
checks stay in the program. The Wasm module with replay included had
1,346 of 1,869 approved. Native comparisons passed 10,009 readings,
3,072 verdict and access count cases and 20,000 viewport cases with
all diagnostic classes represented. The native admission sweep varies
six identity and authority faults, three classes, two doors, four
outcomes and two window sizes. It is separate from the three-arm tests.
Mutations use the same hand checks and a smaller replay retaining six
examples of each high-volume operation. A compiler rejection alone
does not count as detecting a mutation.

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

[observed] After correcting the generator, I repeated the adapter,
ignored comparison and evidence stages. All 70 default and 108 selected
tests passed with the checked Rust test tree. The two ignored failures
matched stock and harvest. The dependent exact-engine-worker passed 41
tests. The mutation run detected 45 of 45 edits. The complete driver
was exercised in stages after the failed inventory run.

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
