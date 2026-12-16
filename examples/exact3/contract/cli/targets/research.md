# Admission experiments

The first comparison calls the unmodified contract library with three
paths extracted from the two assigned test files, four boundary cases
and 32 seeded byte vectors. K reserves the complete path before any
write. The Rust input can be an OS string that cannot be represented
as UTF-8. Comparing bytes caught a one-byte suffix mutation on all 39
cases. The reference links using all Cargo artifact directories because
the same library name can occur in two build contexts. Selecting just
the last artifact produced rustc E0460 for exact_num. The release
reference and K builds now use both instances where required.

The named baseline is repeated construction of admission paths over
that corpus. Measure alternating optimized Rust and K batches, include
output allocation and destruction on each side, compare every result
before timing and report raw wall times and output capacities. This
does not measure manifest loading or prove a performance result for
the CLI.

## Package requirements

The transport reuses the Exact3 module schema frame reader, slug
validator and debug printer and the Contract syntax spelling step. These
are vendored unchanged. Base 007 supplies text, decimal and hex support.
The join expands tabs in scratch because the spelling port uses spaces
and the schema uses tabs. A mixed join was rejected at line 430. The
first implementation file imports the shared records directly.

The two Rust test modules produced 504 observed calls. The capture inserts
probes in a disposable copy around the original bodies and compares
ordered results including repeated findings. Independent stock tests use
an uninstrumented copy. The extra Rust driver varies missing properties,
duplicate names, nested settings, aliases, scoped grants, unicode blanks,
unavailable targets and active slices. A short buffer is retried in K
tests for nonempty results. Nonzero package counts with zero output also
matter. The checking adapter makes a second copy of strings for Rust
and can be expensive. Timing this pass is still open.

For paths, [raw pairs](oracle/bench.txt) show that the K call used 1,132
bytes of output capacity summed over 39 calls versus Rust's 1,271.
The K harness allocated exactly enough zeroed bytes and Rust grew the
path on append. Counts exclude process and allocator overhead. The
Rust repeat moved substantially on this shared machine. These samples
include foreign-call costs and cannot establish integrated parity.

## Selection and reachability

A two-call target check walks the immutable plan twice. The first call
emits distinct (package, digest) requests in reached-slice order, so
the same package and digest can recur for a different slice. The
second consumes exactly one response per request, checks declaration
identity, prefers package refusals, and publishes shared diagnostic
rows. Diagnostic spans initially name the use by module index. Location
lookup and the lazy map still live in the Rust caller. The K graph walk
keeps one queue, marks on enqueue and reads the ordered component table
to publish roots and the transitive closure. The adapter exposes all
use edges, even in unreachable components. Its cost and a linear
backwards name lookup can dominate large inputs.

With the plan and graph phases instrumented the 22 cases made 665
calls. Five supplemental Rust cases include a plan with duplicate
requests and empty slices. The first 249 K tests passed on native,
forced checks, Pilot and wasm32. The earlier smaller adapter had the
same 116 failed test names as stock. A first mutation sweep missed
overflow, invalid tags, refusal prefixes and three propagation paths
on short output. Direct helper inputs, private-state tests and more
Rust examples now exercise those paths.
## Original differential corpus

The two assigned modules supplied 1,500 observations across 16 call
sites. They include 143 provider turns, 127 source operation collections,
125 package checks and 54 plan checks. Deduplication preserves a complete
input and output pair. Two calls with the same input but different
answers would both have to pass. The original cases and supplemental
Rust tests produce 570 pairs. The separate public path oracle supplies
39, for 609 comparisons. Five K tests cover private state, malformed
loans, interrupted publication and short storage. The optimized native,
sanitizer, Pilot and wasm32 builds agreed on all 614.

The joined library had 1,785 approved Lean sites and 758 residual
sites. The wasm32 replay build had 2,483 approved and 809 residual.
Totals include the imported modules. The single replay file has no
test selection or tier filter. Direct record imports kept the lead's
`CliModuleRequirements`, `CliPackageUse`, `CliPreflightDiagnostic`
and `CliCompileError` declarations in one place. Helpers with shared
arena state stay in the join.

## Ownership and limitations

The implementation borrows the decoded package rows in authored order.
Map entries preserve Rust iteration order. K traverses those frames
without building a second value tree, except for sorted key and reach
tables. The interface pass uses absent versus explicit null to decide
inheritance. A malformed wildcard command or an explicit empty grant
does not fall back to the interface. For operations with undeclared
slices, K serializes the offending values with base 007 quoting, integer
and JSON float formatting. It uses an explicit stack for nested values.
The comparison covers arrays, strings with control characters, objects,
null, signed and unsigned numbers, a fraction and both booleans.

The web provider call consumes the recorded answers to earlier requests.
A second direct provider ends the search immediately. Membership must
precede reading a named installation. The installed declaration's
eligibility is another K call. The trace substitutes `<package.json>`
for the temporary manifest path in both input and Rust's expected
error. The adapter passes the real path. Replaying a history on every
turn can cost quadratic time in the number of dependencies. No timing
claim is made for this algorithm. The handwritten numeric range reader
checks component overflow and supports alternatives, partial and
wildcard components, comparisons, tilde, caret and hyphen bounds.
Unsupported syntax and parse errors return 2 for Rust handling. The
parser is incomplete.

For diagnostic ordering the adapter lends path components instead of a
lossy display string. A kind digit and hexadecimal bytes preserve their
order on the Linux reference host. K sorts by code, path, pointer,
remedy and optional name, keeping one representative per equal row.
The comparison uses equivalent path spellings. Equal rows with different
spellings are a residual risk because Rust uses an unstable sort.
Locations in a target error still require the caller's map.

The adapter converts a Rust component tree to use edges and projects
call and component maps separately. This isolates reachability and
package operation selection. It leaves the tree walk, load order and
scope creation in Rust. Replaying these inputs cannot establish parity
for unopened files, restored sidecars, recovery after cancellation or
an independent compiler session. [BLOCKERS.md](BLOCKERS.md) lists the
remaining owners.

## Faults and harness corrections

An early audit let a missing-file guard survive a change from disjunction
to conjunction. Another accepted both conjunction substitutions in the
module operation shape guard. The new private tests supply a null file
or a null declared operation while keeping adjacent fields valid. The
same mutations now fail. The wasm32 mutation runner recompiles the
joined program in isolation and executes the committed vectors. Sampled
faults may also be refused by build checks. The targeted fault runner
requires a failed test assertion, including separate omitted diagnostic
appends and changed IDs for each shared diagnostic producer.

The first version of the Cargo summary read only the dependent's
zero-test library section. The revised parser totals every dependent
suite. A stale variable in the first revision caused a Python NameError
after Cargo completed. Reprocessing the saved logs recovered the
previous comparison. The first ordering probe tried to clone a
diagnostic without Clone and got E0599. The corrected probe sorts
references and compares original indices. No change was made to the
Rust test files or their expected results.

## Reproduction cost

The final sweep sampled four changes in each of 20 implementation files.
All 80 were refused. All 36 targeted changes reached a runtime assertion
on the Rust comparisons. The small per-file sample leaves other possible
faults untested. The sweep used two jobs, with one K build and a Node
comparison per change. It never invoked Cargo on the faulted copies.

The recorded mutation inputs include the pins, the generated K cases
and the individual sources, tests, vectors, comparison programs, shared
records and vendor files. The scratch copies for both sweeps matched the
joined program and replay before recording the results. A fresh check
verifies the hashes. Every fault is compiled with the entire group, so
a changed input invalidates the whole group sweep.

Case attribution first used Rust thread names. The CLI subprocesses
used the name main, leaving 1,062 calls unattributed. The assertion
that each case had a trace failed. Now the harness records each exact
test's append interval, including subprocesses, and rejects an empty
interval before comparing the corpus.

## Integrated reruns

The initial expanded comparison had one additional failure and the
serial comparison had two. The failed watcher creation reproduced
independently, then all 77 preflight tests passed together. In the
action test, the child deadline expired for both binaries on different
runs. A separate CLI measurement for the first two arguments used
the same checkout root and captured the JSON output for each binary.
Both produced the same bytes, with elapsed times between 59 and 104 ms.
This timing measurement is separate from the test, which retained its
five-second child deadline. The paired test used the stock test executable
and exchanged only the command at its Cargo binary path in scratch,
then restored that path. The adapted command passed. The stock command
timed out. The cause of the timing variation remains unresolved.

## Update 7 follow-up

The pre-edit run on 3214567e compared stock and adapted Cargo by name.
Both passed 2,275 Contract cases, failed 116, ignored four and passed
the 19 dependent cases. The 22 assigned traces and 11 supplemental
cases passed. The old 614 tests passed in all four executions, and the
hash check confirmed 80 sampled and 36 targeted refusals.

The admission generator links the unmodified Contract library for
plan_digest and the public path builder. It takes the private Rust
methods directly from the pinned sources. Its Sources stand-in lends
only the four fields read by encode_admission. A real exact_plan Plan
provides a schema call, an event and a local view. The generator compares
the complete JSON, including SHA-256, escaped controls, optional fields,
step defaults and ordered map keys. The entry and app variants alternate.
Other comparisons exercise scoped names, portable roots, Unix component
ordering, call and event declarations, stable numeric version ranges
and pointer escaping. Opaque OS paths include invalid UTF-8. There is
no scalar float parameter. Hold and budget are unsigned integers.
Floating JSON numbers test rejection as integers.

An initial 12-fault pass found an unused root classification and an
uncovered malformed event-list tag. Root and leading dot cannot appear
in the suffix after a nonempty common prefix. The writer now inspects
only parents in that suffix and validates the entry tuple before
traversal. The next 12 faults exposed an uncovered outer-list test.
The fixed cases now include the two outer lists and all four entry
slots with changed tags. These are K transport checks, separate from
the generated Rust comparisons.

A negative adapter build installs the original function at each
forwarding site. A second version calls the corresponding K symbol
before executing the same Rust body. Both must fail at the compiler
wrapper's source admission step. The reviewed overlay hashes cover
all four files and the binding module. They detect changes to the
forwarding code, including post-call substitutions. This structural
check alone cannot establish semantic correctness. The reference
bodies, native calls, replay and Cargo tests exercise behavior.

## Local view checks

The private loader oracle takes its two methods verbatim from
sources/preflight.rs. The surrounding fixture supplies view packages,
scope names, tagged spans and legacy names. Ordered error triples include
the original span position. The live overlay receives spans from
contract_lower::module_tags and gives selected spans to Sources::resolve.
K evaluates missing bindings, generated names and conflicts. The check
tests duplicate diagnostics and the no-local-view path.

The production transport enumerates import maps in their native order.
The replay probe alone sorts map entries to make calls.tsv stable.
The package projection publishes lease numbers into an immutable
string list. Equal spellings may share a lease. An old vector with a
nonempty result also runs through this indexed projection. Path
component bytes are hex encoded in K for the existing order comparison.

## Requirement projection

The Rust oracle decodes the original module and interface types and
projects the resulting values independently of the adapter. K builds
CliModuleRequirements and an arena of CliModuleOperation rows. Local
stream, published value and view operations follow ordinary operations
in that order. The same grant decoder handles capability, URL origin
and path prefix grants in both operation and target rows. K validates\nprovider config and then discards its projected keys. The adapter
materializes Rust return objects for unported callers. It borrows
arbitrary required JSON by the exact platform and setting keys.

Generated comparisons also cover package membership, target host
selection, declaration issues, manifest refusal, JSON diagnostic fields
and CompileError projection. The oracle compiles the original Rust methods
from the pinned tree. The private roster helper takes a Manifest fixture with
the one JSON field that it reads.

The first sample exposed an untested branch in optional missing text.
The revised generator covers absent, null, present and invalid fields.
Adding the provider case exposed a surviving frame-validation mutation.
The fixed set now includes five malformed frames across all three entry
points. A zero-length projection hands invalid or unsupported raw shapes back
to the Rust type decoder. This tests the routing of refusals without
claiming K owns serde's diagnostic text. There are no float parameters.
