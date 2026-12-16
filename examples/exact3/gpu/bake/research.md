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
