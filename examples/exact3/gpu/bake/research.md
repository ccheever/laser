# GPU bake experiment

## SPIR-V coordinate repair

[observed] The K function uses two temporary arenas for the unsigned vector
and signed-one IDs. It records the first insert position, rewrites every
matching composite in the original word space, then opens one four-word
gap backwards. Arena storage drops on return. The caller lends four spare
words and publishes only the returned count. Zero discards private work.
The input contract is writer output with valid nonzero IDs. This does
not validate arbitrary SPIR-V. Linear ID lookup can cost more than Rust's
ordered sets on large modules.

[observed] The Rust harness includes the original private module and the
fixture builders verbatim, and links the pinned crate. The first two
vectors carry the complete inputs of coordinate_one_tests.rs. The replay
checks full words including instruction order. In addition to three-arm
and Wasm checks, the optimized comparison generates a million streams
from a fixed seed. See evidence.json. Three survivors in the first sweep
prompted controls for a different constant type and insufficient space.

[observed] Workload coordinate cycles the same 35 inputs, including the
two original cases, 100,000 times per arm with a cloned Vec and a black
box over the result. Compare paired elapsed ns in alternating order.
Process high-water RSS is measured in separate one-arm runs. These small
fixtures do not settle performance of a shader bake. Raw macOS arm64
measurements from ./check.sh bench follow.

~~~
coordinate 100000 Rust_ns=21639833 K_ns=12651000 words=4457097
coordinate 100000 Rust_ns=9056792 K_ns=8243042 words=4457097
coordinate 100000 Rust_ns=9035750 K_ns=8068917 words=4457097
coordinate 100000 Rust_ns=8960041 K_ns=8005250 words=4457097
coordinate 100000 Rust_ns=8984167 K_ns=8124791 words=4457097
coordinate 100000 Rust_ns=8857417 K_ns=8101750 words=4457097
coordinate 100000 Rust_ns=8867625 K_ns=7977500 words=4457097
coordinate 100000 Rust_ns=8794083 K_ns=7951541 words=4457097
coordinate 100000 Rust_ns=8860166 K_ns=7910625 words=4457097
coordinate 100000 Rust_ns=8851167 K_ns=7790875 words=4457097
rust ru_maxrss 2359296
k ru_maxrss 2408448
~~~

## Recording

[observed] K sorts command range indices, copies only live bytes and
rewrites offsets in the original order. The failed-prefix test passes
through the K writer. A three-word job retains the outstanding operation,
suffix and first failed write or sync across close and cleanup. Host code
retains the OS error object. The Rust overlay still traverses Frame values
and selects ranges. Source reflection and variant planning remain separate.
The insertion sort is quadratic on reverse ordered ranges. The oracle
covers the aliased shader input in tests/bake.rs, empty and invalid ranges.

[observed] The last coordinate sweep refused 40/40 after adding invalid
bound checks. See oracle/coordinate.tsv. The mixed overlay passed all
enabled bake and painter tests on macOS. The painter suite does not
exercise the optional SPIR-V path. The coordinate unit tests execute
the replacement directly.

## Compiler

[observed] A recording tool at the simulator toolchain boundary collected
the argv and SDK selected by unmodified compile_in for two entries under
each of the 14 target/mode pairs. The K state machine requests a unique
directory, compiler version, each source write, one batch compilation,
each link immediately followed by its read, then directory release.
A progress test first reported test_compile_progress false on all arms.
The second read had no preceding link. The transition now returns to link
until every library has been read. Both the synthetic failure traces and
the original four macOS compiler tests run. The remaining xcrun route,
error formatting, ABI carrier and storage of library bytes are Rust.
Base text snapshot 006, the device shader records and manifest byte,
reader, type, record, device and hashing functions are unchanged vendor
copies. The build checks those files against their providers.

## Ledger and resource projection

[observed] gb_select owns hashing each new source, conflicting and stale
digest refusal, layout hashing, lexicographic insertion, de-duplication
and Vulkan module boundaries. Rust projects the selected ledger entry to
a byte loan. K stores offsets and indices instead of Rust references.
The selection vectors come from the private Rust plan with an observer
appended to a copy. They check the complete ordered list, including which
input supplied each pair. The adapter returns the jobs to the Rust
platform loop. The insertion sort and copied request bytes have not
been benchmarked on a whole game.

[observed] gb_key hashes validated UTF-8 through the manifest port.
gb_binding projects the 31.0.1 resource fields to device tags and
minimum sizes. The adapter supplies Naga types, usage and sampling
analysis. gb_vertex_kind decides numeric agreement and gb_effect writes
the signature probe. Naga remains responsible for parsing both modules
and probes, checking semantics, diagnostics and source translation.
A K Naga port is absent. No calls into Naga count as K coverage.
The four rustc module imports include unmodified private Rust bodies
for comparison. The ledger observer is test-only.

## Metal, Windows and Vulkan

[observed] gb_slots allocates three independent slot namespaces. Layouts
occupy descending vertex buffer IDs and the sizes slot reserves ID 30.
K projects live runtime bindings back into global declaration order,
including unused fields, with no vertex fields for compute. Input triples
come from the still-live Naga representation. The vectors take the size
order, resources and compute WGSL strings from the original tests and
compare every slot, field and maximum with translate_metal. The mixed
suite also compiles and renders through this path on macOS.

[observed] For Windows the portable sampler pass runs independently.
The oracle extracts the unchanged function and register-space constant
from the Windows-only module. The differential compares successful UTF-8
and refusal text byte for byte, including CRLF, missing groups, comparison
samplers, plus signs and u32 overflow. A million generated inputs compare
the optimized code. No HLSL writer, Windows compiler or signed container
was tested. The Windows adapter splice is unbuilt.

[observed] A subprocess double observes the arguments and stdin of the
original validator, returns chosen versions and accepts or rejects a
word vector. K controls admission, byte order, send/wait ordering and
error precedence. These are protocol tests, with no SPIR-V validation
claim. The optional real validator tests remain ignored. A caller must
discard unpublished work on trap. The largest ABI loans remain u32
bounded, including the flattened ledger and HLSL result.

## Tool routing and sampled texture propagation

[observed] The SDK lookup, missing-root message, xcrun prefix and
platform-independent ABI fields moved to route.lsrk. The request passes
an environment key and gets a presence bit while the driver retains the
opaque OS value. Only the seven lowercase deployment SDK names are
admitted by the compiler. Rust still projects process status, stderr
and path errors to messages and stores the byte results.

[observed] In sampling.lsrk the input is a flattened, validated Naga
graph. A reverse walk marks reachable callees. The forward walk marks
sampled formals and traces them through loads and actual arguments. This
uses one temporary u32 per graph word. The adapter still flattens nested
blocks. The original Rust compares handles using a set per call context.
The replay compares the resulting per-global bits, including multiple
calls to the same helper with different textures. This relies on Naga
ordering callees before callers and references before loads. The first
sweep exposed an unbounded load walk after a guard mutation. I stopped
that child process, added a forward-reference case and bounded native
mutation runs. Scratch-budget and missing-argument controls also exercise
private state. The production ABI accepts only validated graphs.

## Cross-frame variants and process results

[observed] gb_handles scans back to the latest creation or destruction of
the same index and generation. A missing handle publishes the offending
event index, so the driver can report an earlier invalid name range first.
gb_variants groups by the ordered source keys, replaces repeated layouts
with their last request and emits an empty-layout fallback where needed.
It reports external references separately so a bake failure takes priority.
The worst case is quadratic in events. The adapter still projects commands
and looks up the final named stage on baked Rust variants. The reference
observer extracts the original planning loop, replacing its bake call with
a capture of the key and layout digest. Missing-handle results also run
through the public Rust function. The mixed macOS tests exercise the actual
bakes across frames. The directed duplicate-source test is for misuse of
the private protocol, since the Rust source map is unique.

[observed] gb_output now renders Metal spawn and subprocess failures
from the host status string, K-generated arguments and raw stderr. K
replaces malformed UTF-8 using snapshot 006 scalar error lengths. Two
actual failure paths run through the original compiler driver with a
missing tool or a rejecting process. Other malformed byte strings use
Rust's standard conversion directly. The host retains the process results,
library storage and ABI carrier. An abort during an outstanding effect
cannot roll it back.

## Initial entry selection and proof checks

[observed] gb_hold consumes the original entry order, stages and locations
and calls the unchanged gm_serves over a layout loan. The Rust ENTRIES
fixture yields one, three or four stages with the three recorded layouts.
gb_override returns the original radius error before validation. K admits
at most 30 vertex layouts and rejects mismatched or empty entry tables.
The host still assembles declarations from the Naga module.

[observed] The integrated build uses one joined K program in order. K
imports no Rust data at build time. The local helpers gb_lossy, gb_temp,
gb_file and gb_sdk_key implement malformed UTF-8 recovery, temporary and
entry filenames and environment-key formatting. The two maps in the
ledger and variant planner use local ordered insertion and indices.
There is no substituted Exact3 types file. Manifest layout hashes and
entry selection use unchanged vendor code. No K implementation of Naga
was present at the last local merge. K performs the integer operations
on SPIR-V instruction fields directly.

[observed] The first joined Wasm suite with variant comparisons stopped
at the Lean gate with the following diagnostic.

~~~
error: wasm32 Lean certify gate failed (1142/1887 sites Lean-certified)
suite.gb_variant_test (function 142), declared on K line 2084: Lean cutpoint check failed. Function not proved. See loops on K lines 2094, 2106.
~~~

Splitting the two loops into gb_requests and gb_planned preserved the
assertions. The rebuilt suite approved 1,490 of 1,893 sites and executed
all 313 tests. The implementation build approved 589 of 904 sites,
leaving 315 residual. These are portable claims and emitted checks.
They do not establish shader semantics or host behavior.

[observed] Each saved kmutate report contains 40 sampled mutations.
Across 13 implementation files 511 of 520 were refused. The nine survivors
are listed in mutation-survivors.tsv. The default check compares the saved
source lines and reasons and separately reruns directed mutations. The
longer sweeps can be repeated with bash oracle/sweeps.sh. The sampling
and process output drivers isolate the relevant functions and vectors to
reduce compile cost. The old variants sweep exposed a missing duplicate
source-table check. The new check traps or refuses this malformed table.
It also runs as a directed seed. No sweep establishes exhaustive coverage.

[observed] During development the oracle link initially failed with
`error[E0463]: can't find crate for exact_gpu_bake`. Discovering shared
proc-macro dependencies from the Cargo artifacts resolved it. A check
also halted at `assert source.count(old)==1` with `AssertionError` after
a test literal repeated implementation text. The seed driver now requires
one match in the implementation and mutates that occurrence in the joined
program. A guard against incomplete test entries checks the JSON status.

## Initial integrated results before Update 7

[observed] The stock and scratch workspaces agree on the names and
statuses of all 35 bake and 67 painter tests on the macOS host. The
platform rerun includes the four compiler tests and all seven hourly
painter sweeps. Three bake tests still require the external validator.
The overlay bypasses the private coordinate body completely. Replacing
that adapter with a no-op in scratch gives `test result: FAILED. 0 passed;
2 failed` and restoring it makes both cases pass. The painter tests do
not exercise the optional SPIR-V coordinate pass. The mixed path still
uses Rust for substantial shader and artifact work, so there is no
rung 3 claim.

[observed] The first comparison of test names stopped at
`assert passed > 0 and passed + ignored == len(observed)` with an
`AssertionError`. Three painter cases have a Rust harness suffix
` - should panic`. The collector now includes that suffix in the case
identity and checks every outcome as well as the totals.

[observed] Of 16 files at the pin, two receive no credit, five reach
rung 1 and nine reach rung 2. Only coordinate_one.rs is complete. There
are seven partial implementation files and six replayed Rust test files.
The projection and reexports in lib.rs receive no credit for the K paths
called below them. The Vulkan reading example remains unchanged. The
entire application still needs a WGSL implementation and native writers,
the typed artifact assembly and a verification host for each platform.

## Update 7 reflection

The unchanged baseline check reproduced the previous 313 tests and 286
vectors on compiler 3214567e49a7. The reflection pass imports one public
GBRow definition. Its K arenas now replace binding sorting, input and
interface ordering, and the per-entry vertex type map. The host still
walks Naga, formats some errors and constructs typed results. The private
K arena borrow needs an explicit index precondition. Converting an arena
of records to a slice triggered LSR0107. Keeping the helper local with
a borrowed arena and importing its element type works on both targets.

The oracle keeps the original private Rust operations and extracts the
ordering statements from the pinned source. It also compares projections
of the stage block, with skip and error branches projected to tags. Sixty
extra vectors and two misuse tests passed across all arms. Each of the
five generated comparisons ran a million times. Lean approved 631 of 976
production sites. All 40 mutations of the new table were refused.
Unedited implementations retain their original TSVs. Each recorded
digest includes the compiler pin, implementation, test and vector bytes
and every vendor file. The default check compares against the latest
published base snapshot by content. The 006 copy equals 007.

The substitution gate compiles each original Rust replacement separately
and checks which calls disappeared from rustc MIR. A reviewed function
inventory with source digests catches a leftover call followed by a Rust
answer. This is a structural control. The independent runtime control
still disables coordinate repair and observes both original test failures.
The directed faults run in disjoint copies of affected functions and all
their callers. A failing test is required separately for each fault.

## Portable HLSL run

The pinned Naga feature hlsl-out builds on macOS. The previous Windows
splice limitation can be narrowed. In scratch, the check enables the
dxil module in a copy of each lib.rs and links the same pinned Naga.
All five ordinary DXIL tests ran in each copy. The two Windows SDK
signing tests remain ignored. No OS target is impersonated. The ordinary
Cargo integration still uses the target's own feature selection.

The first generated short DXC response trapped at eq_at. An explicit
34-byte minimum before comparing the pinned prefix fixed the trap.
The oracle extracts the original SDK and group predicates and stage
branches. It compares stable digest order and first-occurrence handling
with Rust sorting and BTreeSet. There are 72 more vectors, one private
test, 448 total tests across four execution modes and 640 of 1,001
production sites approved. All 40 new mutations were refused.

## Vulkan transport

The K stage gate now controls compute-only handling and the layout check.
K orders and deduplicates vertex digests for publication. K formats the
validator errors, including malformed UTF-8. The first validator write
previously built one buffer of four times the number of words. The host
now lends at most 16,384 words per conversion, closes stdin on the first
write failure and still waits for the child. All 36 possible mutations of
the diagnostic file were refused. The 491 tests include 42 additional
Rust-generated vectors and one private misuse test. Lean approved 651 of
1,012 production sites.

A separate transport observer runs both versions with the same process
double. It checks bytes from 40,000 words, captures an unsuccessful
child, bakes vertex and compute modules with duplicate layouts and
compares both encoded manifests and the empty-module error. This does
not establish acceptance by the pinned validator. The ordinary ignored
tests still require SPIRV-Tools 2025.1.

## Metal translation

The pipeline stage, pulling flag and mapping inclusion come from K for
each entry. K also formats the admission, mapping and slot errors. Rust
still converts device formats and builds the Naga options and typed slot
structures. The host Metal compiler tests ran against the overlay. For
the generated comparisons the oracle runs the original Rust stage and
pipeline statements, take_slot, serves and vertex_layouts_digest. Each
ran on a million inputs. The 592 K tests include 100 additional vectors
and one private test. All 40 mutations of the new file were refused.
Lean approved 668 of 1,029 production sites.

## Recorded stages

The recording adapter drops its Rust source BTreeMap. K sorts source
keys, keeps the first matching source and checks each requested name
against both the compiled slots and reflection for that variant. Rust
continues to traverse typed frame commands and assemble requests.
The observer compares BakedMetalVariant::stage on a real translation and
varies its two name tables independently. It compares invalid UTF-8
diagnostics using the original formatting expression. The 629 cases
include 36 additional vectors and one misuse test. Lean approved 686
of 1,057 production sites. One of the forty mutations exchanged the two
private flags whose conjunction is the sole result. The other 39 failed.

## Library storage

The host builds a native Library owner and creates a session per compile.
Each file read supplies 1 MiB blocks. All owners in that session share
the completion cursor. The host cannot retrieve a library until all the
expected slots complete. It projects the result into the public Rust
vectors and releases each owner. Session teardown frees the remaining
payloads on failure. A separate owner test exercises early reads, empty
results, wrong indices and capacity refusal.

The first byte arena left a real allocation-refusal mutation untested.
Inspection of the generated storage code also showed an INT32_MAX
element bound. The current arena packs four bytes per u32, and has an
injectable word limit for the refusal test. All 40 mutations of the
revised implementation failed. Native owner methods limit individual
loans to INT32_MAX. A library exceeding u32::MAX bytes still cannot
be represented. None of the boundary tests allocates a 4 GiB payload.
The generated checks compare arbitrary bytes across publication with
Rust's input bytes, lossy compiler output and first-line boundaries.
The recording tool supplies the library vector through compile_in. The
631 tests passed on all arms. Lean approved 695 of 1,074 production sites.

## Game selection and manifest dependency

The Cargo overlay now builds the complete sibling manifest K library
and applies its unchanged typed adapter in scratch. Native bake keeps
the vendor helpers private in its generated module to avoid duplicate
symbols. All source copies are compared before building. Older sweeps
retain their original vendor input lists. The new fingerprint includes
the added backend and adapter. The independent Rust differential and
the isolated HLSL and transport probes still link stock manifest.
The separate manifest build approved 833 of 1,374 sites. A disabled
encoding call made the empty-game test fail with OverflowTrap.

K searches the ordered game names before the host visits payloads.
It checks digests, sets group lengths and emits original request
indices. The adapter has one borrowed request slice and the index
loan. It calls the platform for each job and projects the resulting
typed fields. K sorts final keys, the manifest library encodes them.
The host still selects the platform arm. The selected row packet
must fit one loan. The generated comparison uses the original select,
including its errors and the empty-game distinction. The new tests
also cover a million recording range plans, effect probes, override
names and shader keys apiece. The sweep refused 38 mutations and the
two equivalent changes are in mutation-survivors.tsv.

## Vulkan reading example

The example was previously untouched. The K program now determines the
nonce sequence including u64 wraparound, filenames, handle resolution,
source matching, bake order and the final artifact per key. The example
adapter requests the actual frames, projects events and performs host
I/O. It still relies on the mixed translation and the Rust device frame
encoder. A separate Cargo probe builds the original example, an original
main over the overlay, and the mixed main. It checks the actual MIR
edges. Both runs use the same clock sample near u64::MAX and a recording
process as the validator. All 13 files were byte-identical. The separate
generated planner comparison uses Rust maps and generated typed events.
It does not execute a million file-system writes or validator processes.

Two mutations of invalid input lengths survived the first pass. Cases
with a partial final event, a complete short key table and a partial
final key now refuse them. The retained sweep rejected 40 of 40 changes.
The suite reached 685 cases. Lean approved 740 of 1,164 production sites.

## Public library result

The public shim now calls the same compiler driver without requesting
metadata. gb_project walks the completed payloads once, requests a
MetalAbi only for the internal call, and permits publication after the
last copy. The Rust projection expression from lib.rs supplies a check
on which values escape. Its generated comparisons vary the number of
libraries. They do not launch a million real compilers. The eight vectors
come from the original compile_in with recorded host tools. The live
macOS run also exercises both original exact-gpu-metal hostile tests.
The unchanged export declarations remain Rust. The row is an adapter.
All 40 mutations of the publication code were rejected. The run passed
694 cases on four execution modes with 752 of 1,177 sites approved.

## Segmented writer output

The original adapter resized a Vec by four and lent its entire new
length to a binding with a u32 limit. Large streams now enter a second
K owner for the ID sets and instruction cursor. Its largest instruction
loan is 65,535 words. On insertion the host lends windows in descending
order with four spare words. K moves the words and constructs the new
constant. Generated direct comparisons exercise one million streams with
move windows of one through 63 words. A separate 1,048,585-word module
exercises automatic routing. These checks use modest allocations. The
largest address was not physically allocated. The contract remains
immediate writer output with valid nonzero IDs.

The first sweep exposed missing checks for an empty relocation and its
overlap. A four-word spare region must remain untouched on an intermediate
move. The retained sweep refused all 40 mutations. The first full check
then stopped at `AssertionError: one=fresh` because both repairs use that
assignment. Adding the following lines to the two affected patterns
restored one unique source match for each of the 39 directed faults.

## Reading the final results

The first sections record the initial runs. The Update 7 sections
supersede their ownership and test counts. See evidence.json for the
inventory from the latest successful invocation. The implementation has
no floating-point parameters. There are no min or max ties to retest.
Fixture nonces wrap explicitly as in Rust. Platform tool calls and
shader translation have real costs beyond the coordinate benchmark.

The counts for generated inputs are per named comparison. Several
comparisons consume different projections of the same generated input.
They cover Rust private blocks, typed standard-library operations,
original crate functions and transport round trips. They are not all
independent end-to-end shader compilations. MIR checks cover the
reviewed adapter entries. Only the coordinate and manifest bypasses
also force failures in the original Cargo tests. The standalone example
uses a controlled clock and an instrumented validator. Neither those
controls nor a passing dependent establish full replacement of Naga,
the platform drivers or unbounded serialization.

The last full check passed 729 cases on all four execution modes,
including 691 vectors and 38 private tests. Lean approved 770 of 1,202
production sites and 2,761 of 3,328 Wasm suite sites. All 33 named
generated comparisons ran one million iterations each. All 39 directed
faults and 34 adapter substitutions were refused. The 23 pinned sweeps
refused 904 of 916 mutations. The other 12 are documented identities
or equivalents. The isolated build passed with RUST_TREE unset.

The final coordinate benchmark again alternated the order of the arms.
Median times were 8.763 ms Rust and 7.773 ms K. The separate macOS
high-water readings are bytes. These small inputs use the ordinary
repair path. Memory differences varied in sign between runs.

```text
coordinate 100000 Rust_ns=13341041 K_ns=8569708 words=4457097
coordinate 100000 Rust_ns=8801625 K_ns=7972541 words=4457097
coordinate 100000 Rust_ns=8836166 K_ns=7977125 words=4457097
coordinate 100000 Rust_ns=8761375 K_ns=7832042 words=4457097
coordinate 100000 Rust_ns=8799292 K_ns=7692083 words=4457097
coordinate 100000 Rust_ns=8765333 K_ns=7617709 words=4457097
coordinate 100000 Rust_ns=8746583 K_ns=7747792 words=4457097
coordinate 100000 Rust_ns=8712250 K_ns=7738917 words=4457097
coordinate 100000 Rust_ns=8709000 K_ns=7775333 words=4457097
coordinate 100000 Rust_ns=8719042 K_ns=7770541 words=4457097
rust ru_maxrss 2818048
k ru_maxrss 2654208
```

## Independent audit follow-up

[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) records the six failing inputs,
the single scanner now used by both paths, the widened grammar and the
large-tree timings. These observations supersede the earlier nonzero-ID
restriction. The joined library now contains one scanner. Lean approved
755/1,183 sites with 428 residual after the change, down from 770/1,202
with 432 residual. The Wasm suite approved 2,822/3,385. All 756 cases
passed including 716 vectors. The two changed files rejected 75 of 80
sampled faults. The whole archive has 899 refusals and 17 equivalences.
All 42 directed faults failed on behavior.

The initial short-loan test reused the components of a failed insertion
and failed test_coordinate_no_space. The new test restores its input
before checking a wrapping bound. The first search-path test used
1024 as an absent key after inserting all powers of two. Its misses
now start at 3000. A malformed size guard mutation and inverted child
test also stalled a trial. The two loops now have budgets derived from
the input length and the 32 bits of an id. All final trials finished.
The profile harness initially reported E0463 for spirv and E0432 for
match_coordinate_type. It now uses the artifact dependency directories
and imports the original repair explicitly.

The small workload changed to include the new boundaries. Medians were
12.921 ms Rust and 17.240 ms K for 100,000 repairs. The K median is slower
in this run. The separate maximum RSS readings were 2,949,120 bytes
and 2,752,512 bytes. The timings were noisy under shared load.

```text
coordinate 100000 Rust_ns=10034292 K_ns=14857250 words=4012796
coordinate 100000 Rust_ns=16980916 K_ns=7949709 words=4012796
coordinate 100000 Rust_ns=8523542 K_ns=18606125 words=4012796
coordinate 100000 Rust_ns=13616875 K_ns=17143416 words=4012796
coordinate 100000 Rust_ns=11525250 K_ns=19213333 words=4012796
coordinate 100000 Rust_ns=12225459 K_ns=13348834 words=4012796
coordinate 100000 Rust_ns=15252083 K_ns=18381583 words=4012796
coordinate 100000 Rust_ns=13644083 K_ns=9232500 words=4012796
coordinate 100000 Rust_ns=11714042 K_ns=17660291 words=4012796
coordinate 100000 Rust_ns=13893750 K_ns=17336542 words=4012796
```

## Reflection diagnostics after the audit

The previous overlay let Rust wrap errors from Naga. gb_message now
requests a name followed by the diagnostic, or emits a location or
workgroup failure. The host copies completed output windows and converts
the completed bytes to String. It provides the Naga Display output and
the formatted WGSL parser diagnostic. The bounded transport can split
a UTF-8 code point because no individual loan is decoded. A full message
can be longer than one loan. The independent Rust oracle extracts the
seven format strings from the pinned source. Both original reflection
tests passed in the overlay. All eight reflection entry substitutions
were detected in a focused MIR run.

The prior 23 sweep logs were retained when adding the new message case
to the vector dispatcher. The new sweep used the isolated fixed-vector
stage first and the complete replay for survivors. One equivalent mutant
changed a comparison on the path after code 4 had already returned.
See mutation-survivors.tsv. There is no claim that a differential on
message construction replaces Naga parsing or validates a million shaders.

A check from an export of the index, using empty compiler and Cargo
caches, passed 792 K cases. The 751 recorded vectors and 41 private
cases ran on native O3, ASan/UBSan, Pilot and Wasm. Lean approved
774/1,207 production sites and 2,932/3,517 Wasm suite sites.
All 43 directed mutations failed. The 24 file reports now account
for 938 rejected faults and 18 explained equivalents out of 956.
The 37 generated families include the earlier input projections and
the new message comparison, each at one million iterations.
