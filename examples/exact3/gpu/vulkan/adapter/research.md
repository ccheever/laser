# Adapter evidence limits

K owns native result handling, provider negotiation, retained-instance
recovery, submission and completion, and the test driver model. The
probe and context paths still need the live instance and device opening
code, native registration and the integrated queue. Use
[coverage.csv](coverage.csv) for the exact boundary.

Run `./check.sh` from this directory with the port environment sourced
and RUST_TREE set to the pinned checkout. [evidence.json](evidence.json)
covers the original scalar comparisons. The additional reports here
are named after their K unit, with `native` for the result renderer.

The pinned provider needs a live loader to open the required instance, enumerate its physical devices and recover a session. The Rust library excludes this host. Layer and confinement tests cover native calls and the shape of the original Rust sources, which a scalar decision replay cannot replace.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

The comparison distinguishes a TIMEOUT classified as lost from an observed
ERROR_DEVICE_LOST, the only event that increments the native loss count.
Candidate traces include every pair of device classes with successes and
refusals in both positions. The selected ordinal is checked after each
step. A no-winner result does not claim the concatenated diagnostics.

## Provider and recovery on Update 7

K borrows the shared provider row and uses its version and membership
operations. The physical-device list comes directly from the enumeration
completion. A handle with the same low word as the chosen adapter must
fail. A single host reply carries an external error including embedded
NUL and Unicode. Injected success as a failure code is distinct from the
absence of an injection. The explicit injected notification precedes the
optional boundary callback. These were observable in the staged Rust
methods without invoking a driver.

The 272 cases comprise 144 opens, 56 version negotiations and 72
reopens. Their 1,224 expected requests and answers come from the original
Rust calls. Separate skipped and replaced controls target membership,
version and reopening. The reference counts also show that a retained
instance survives the original context. The physical instance and device
creation calls are scripted. No ignored driver case gets replay credit.

The first idle call can time out after the worker has returned from its
native call. The Rust test holds its sender behind a gate, checks the
live receiver and releases it only for the later finish call. Losing a
device while finishing a pending call is observable and returns false.
A disconnected or late receiver stays retained. The native result
tests distinguish these states. Saturating subtraction and thread
allocation failure have separate K tests. No operating-system resource
exhaustion was forced. Clock inputs in the scripted requests are fixed,
so the check does not report actual scheduler latency.

The first evidence writer expected native CheckIr wording in the Wasm
build line. The build succeeded and the parser raised AttributeError.
It now reads the LEAN pair from the Wasm line. The rerun passed all 30
tests on each build and all ten negative controls. Each of the 40
seeded changes was refused.

The original Context::prepare and Drop methods ran against a recording
driver. Failed saved bytes are retried once with an empty cache. A
failure halfway through the fence array leaves the preceding handles
installed for destruction. An outstanding receiver retains the instance
and memory without destroying the device. The reference's retained
strong count and the exact destructor calls are observed separately.

The initial rules replay padded each test row to 64 words. Six mutations
escaped because that hid the minimum lengths. The exact and short tests
now exercise each operation's bounds. Two equivalent changes are listed
in mutation-survivors.tsv. The other 38 changes were refused. The first
Rust staging attempt included a dangling doc comment from the next
function and rustc reported that the doc comment did not document
anything. The staging range now ends at the complete function.

## Probes and model checks on Update 7

The queue selection and query expressions are slices of the pinned
Adapter::probe. A test walks p_next while the linked ash structures are
still live. The 733 cases include ties, two rejected devices, a queue with
zero capacity, promotion to core without an extension and a buffer limit
above 32 bits. The first mutation sweep missed a zero-length row. Testing
the actual empty loan caught that mutation. Assigning the same API version
when the two ceilings match is equivalent.

The model checks use the original ffi/model.rs as a Rust module. The
test-only profile callback counts reads. With no sampled image it is
never called. Explicit selection bypasses it too. The model receives
already converted native formats, as returned by core's conversion
operations. The Rust fixture reduces each group to the linear sampler
flag and images used by that method. It supplies the flags and raw
formats without interpreting the model. Compare injections, cold and
truncation flags, matched feature switches, first-constructor counts,
profile lookups and the two captured stderr lines independently.

The six native driver checks drain Rust's violation list after each
call. A catalog associates its strings with the source indices, without
choosing which violations occur. The K renderer is then compared against
each distinct original input and message. It emits the complete byte
length, padding and text. The initial extra format test used an incorrect
feature literal and failed its label lookup on R8_UNORM. Using the
individual ash flags corrected the oracle. Three first-pass boundary
mutations and six formatting mutations exposed gaps around array counts,
incomplete attributes and invalid formats. Short, mismatched and exact
loans now detect all 80. The log retry test also preserves an earlier
entry until take_violations transfers its prefix.

## Native device plan

The creation oracle retains the production feature and extension
expressions from Adapter::create, reports the chain through its actual
native structures, and reads each loader predicate from Extensions::load.
It uses an empty extension prefix because the core replay separately compares
Profile::extensions. The reporting shim covers the additional suffix.
The original line wrap before .maintenance5 initially left a Profile
where Rust expected a boolean (E0308). The fixture now joins that wrapped
field before selecting the expressions. There are 384 seeded plans,
144 headless and other platform scenarios, and 81 exact refusal lists.
The headless driver calls are recorded operations. The compatibility result
and destruction order remain observable even on a failed query. The initial
mutation sweep missed a short input header. The final check lends every
short prefix of the two-reason input.

Two live host paths remain partial. The instance path needs the instance
loader, native dispatch, actual selected-device allocator,
shader registry and manifest. The adapter path needs physical-device
enumeration and profile admission wired through to native or provider
creation and its callback lifetime. Separate plan comparisons leave those
integrations unqualified. The remaining five rows are native fixtures or
Rust audits with no full replay on this host.

## Instance planning and partial context cleanup

The harness lifts the loader ceiling check and the block that constructs
InstanceCreateInfo from the pinned ffi.rs. The runtime-creation feature
is enabled. A recording entry supplies the loader version, extension
properties and query failures. A provider supplies borrowed C strings.
The production SurfacePlatform methods decide which extensions are
required. The fixture examines the original ash pointers while their
storage is live. It checks names, ordered layers, settings and callback
flags, including the matched engine selection. The scalar handle for an
unknown extension can exceed 32 bits. These tests cover the construction
plan before native creation. A provider's version constraint remains
covered independently by the runtime comparison.

The other harness executes the original on_adapter body from the
platform lookup through return. The scripted compiler, prepare, allocator
and destructor record arguments and ordering. A failed second allocation
drops the temporary first allocation before the device. K publishes the
two handles only after both requests succeed. The trace records host
destruction on failure. The existing lifetime test checks the inner
teardown. Neither fixture loads ash dispatch tables or allocates real GPU
memory. The two tests exercise 472 instance decisions and 558 setup
steps across 75 context scenarios. Six instance and 22 context bypass
or substituted answers failed their Rust comparisons.

Two initial context mutations survived because the short row started
with an unknown operation, and the unknown-operation row had an empty
failure code. Use an actual start and a populated cleanup row for the
respective tests. The rerun rejected all 40. The two equal-ceiling
assignments in instance.lsrk have the same result at the boundary.
Both cases run in the vectors. The [survivor ledger](mutation-survivors.tsv)
records each equality separately.

## Instance creation and release

The [dispatch comparison](oracle/dispatch.rs) includes the creation part
of the original Instance::open and the complete Drop implementation.
A scripted entry, provider and debug extension record the requests.
The callback log is an actual mutex and passes through the original
retain predicate. The operation that supplies each log line is separate
from the lifecycle loan. The harness checks provider and native failure,
null transfer, messenger setup failure, the order of destruction and
the final callback reference count. The 84 traces give 117 steps.
A skipped or replaced answer failed at all ten entry states. This is
a dispatch simulation. Physical dispatch tables and native callback
lifetimes still need qualification.

The initial fast comparison rejected 39 of 40 changes. The full replay
also accepted one stricter length guard. A message with exactly
4,294,967,295 bytes is valid when the caller supplies enough words.
Testing the capacity predicate directly covers equality and adjacent
limits without allocating a huge message. The edited file then rejected
[40 of 40 faults](dispatch-sweep.json) in the fast stage with no timeout.
