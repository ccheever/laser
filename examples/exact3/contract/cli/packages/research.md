# Package declaration study

## Type predicates

[observed] The two loops in declaration/json.rs disagree on trimming.
An option whose payload begins with a space is trimmed again by
json_holds. is_json strips wrappers without another trim and tolerates
a missing closing bracket on an option. A held enum accepts an empty
member even though declaration.rs rejects one in a top-level enum.
The input table includes all strings from both inline tests, extra
boundary inputs, non-string Values and Unicode whitespace. The Rust
harness obtains both answers from the original private functions.

[inferred] Keep two cursors into one validated loan to avoid a call
stack per nested option. The lead's vendor/base text supplies Unicode
scalar boundaries and the whitespace table. The Rust adapter lends
an empty slice for a non-string value. K produces the same answer for
the empty slice. The vector comparison and the mutation sample are
separate because a build certificate alone cannot distinguish the two
grammars. See LLP 0037, Results and decisions.

The baseline runs the committed inputs 10,000 times per arm. Each
process calls both predicates per input and returns a checksum.
The harness and the private Rust reference use rustc -O. K uses a
release library through generated bindings. Five pairs alternate
order. Record elapsed nanoseconds inside the loop and the child
process peak RSS from getrusage. RSS includes process startup and
input storage. It cannot isolate allocations by a predicate.

[observed] All five optimized pairs in baseline.json agreed on checksum
640000. Median elapsed time was 33.2 ms in Rust and 97.4 ms in K.
Median child ru_maxrss was 10752 KiB for both. Startup and shared load
make these numbers unsuitable for a performance decision. Rust already
has a str, while the K byte boundary validates each input. Neither
predicate needs heap allocation.

## Permissions

[observed] The reader borrows the modules group's store, JSON parse and
decoded-key sort in the build join. A sorted map of targets deduplicates
target names. Two reusable lists hold the path and next outgoing edge.
The diagnostic builder prints the suffix starting at the first matching
permission. A self-edge is skipped, including in an otherwise cyclic
graph. Repeated names use the first declaration. The adapter now lends raw tags and scalar payloads
from the already decoded Value slice. K constructs the nodes and
performs the traversal. The standalone JSON entry still exercises
the parse against raw transport cases.

[observed] A mutation accepting every node tag survived on malformed
names without a reachable cycle. The additional false-name input points
to a permission granting the empty string. This distinguishes a false
name from the valid empty string. No independent review was run.

## Declaration files

[observed] The capture store uses the path group's cli_under on canonical
paths. Six header words hold occupancy, byte high water, both halves
of the attempt count, pending operation and the current key length or hit ID. Each initialized
row uses four words. K stages the key before a read, validates UTF-8
and commits the text and offsets only on success. A capacity retry
reuses the reply. Rust keeps Arc handles for client pointer identity
and performs canonicalization and the requested workspace read.
The vector oracle exercises the original private capture closure, plus
an outside-root canonicalization. The inline Unix test is a separate
integration check. Binary search over an ordered suffix of row IDs
keeps the handle index stable. An insert moves the suffix in reverse
order. A singleton uses an implicit index. K and the host Arc still
hold separate copies of the captured text. The capture protocol assumes one synchronous
caller and stable, nonshrinking loans.

[observed] The first concurrent run reused a Cargo directory while
switching between checkouts. rustc reported E0460 for exact_svg_parse.
The stock package-design child process also failed to find its own
executable. The reference now builds in a dedicated subdirectory.

## Package input and metadata

[observed] The reader stages the module store, its JSON parser and
selected syntax lexer helpers in scratch. The JSON types join omits
their separate ABI annotations. Shape and field records match module
kinds 33 and 37. TypeExpr rows have kind 38 and carry the caller's span.
An explicit stack records list and option wrappers. The declaration
type tests distinguish string aliases from nominal names and preserve
the order of enum members. Shape tests read each row and field back,
including the span, repeated names and the first diagnostic. A malformed
shape map fails before local validation. A record with one object
member named record uses optional fields, including MIME names.

[observed] Agent words only expose validity and a JSON value, so a
mutation returning the wrong successful type went undetected. A
private row check now reads both an alias and a primitive. The other
misses in the initial reader sample involved a local package with no
suffix and a malformed extension query. The extra Rust schema case
and K transport test exercise these boundaries.

[observed] For operation schema input the Rust observer retains the
entry passed to the actual module constructor and the returned
extension and request. K builds the same entry and strings. That
comparison covers neither the other ModuleDecl fields nor the local
commands, streams or published values. The shared schema vendor has
ms_view_tag and ms_type_string. They expect schema rows, while the
reader takes JSON and still lacks the ViewCommandDecl conversion,
including its refusal behavior. The full declaration reader still
needs the target group's preflight issues and package requirements,
module policy and substitute validation, origin resolution, use rows
and publication of a syntax document.

[observed] A group member object without an over key panics in the
original Map index. A declared over with no field also panics. The
private observer catches these cases and records a distinct outcome.
The query transports it separately from ordinary bad groups. The
adapter raises it again. The provider cases use the original exported
owner and endorsement functions with temporary files. File reads are
recorded in a stand-in. K receives the already matched key and selected
target, checks each path segment, decides whether to request a file,
and computes a lowercase SHA-256 digest on its original bytes via the
base snapshot. K now orders the export keys and the linked path uses all
three provider queries. Canonical matching, export condition selection,
target policies and merging shared shapes still belong to Rust.

[observed] An initial provider run passed 69 of 83. Pilot reported
`slice.eq_at(0, len=2) out of bounds (slice len=1)` on the root key.
The guard now checks length first. All 83 passed on rerun. The
generator originally named a local `out` and got LSR0002. The K
reader needed separate `edit` annotations for its two byte loans.
A combined Wasm test emitted LSR0203 for the public JSON functions in
multiple private joins. Separate Wasm links retain all the assertions.

## Package views and integrated checks

[observed] The dependencies oracle creates package.json in a temporary
SDK fixture. The Rust standard lookup scans the fixture directory.
K checks the selected document. A separate observer calls declared_with
to check the first duplicate-tag error, keeping a prior declaration and
inserting a new one. The placed oracle uses a real PlanBuilder case
followed by 54 controls from the pinned instruction decoder. The
predicate accepts exactly Str(u32), Return on the module-name property.
Rust lends binding bytes and resolves the accepted string ID. It
retains the plan, ancestor walks, package selection,
declared props and events, layout rejection and local scope rewriting.

[observed] The placement pass sends matching strings back to K.
The module sort and compaction retain one tag per distinct byte string.
The adapter checks strict order before materializing the BTreeSet
required by the Rust signature. The detector traces the original
binding work separately from the set conversion.

## Compiler 3214567e follow-up

[observed] A public record file shared by the value decoder and
signature reader compiled for native and Wasm targets. The typed
reader uses an Arena[CliValueFrame] for nested containers. The two
words in CliBare retain a borrowed name and the list flag. A worklist
and visited names replace the recursive carries_bytes walk. They
handle a back edge followed by a field carrying bytes. The field and
type readers produce module rows which the adapter lifts into syntax
types using the caller's span.

[observed] The schema pass constructs a one-item operation list and
reuses its slot between operations. It keeps the descriptor prefix
alongside the first later schema refusal. A Rust module error while
consuming that prefix must take precedence. The extra prefix test
checks both the first request and the missing-name error. Local
commands still use the Rust ViewCommandDecl decoder. Raw and typed
schema probes therefore stop at the input to module construction.

[observed] The initial typed Wasm link reported
`cli_project_case (function 2) failed Lean cutpoint check`.
Separating tape unpacking from result traversal and using a counted
loop for wrappers kept the assertions and passed the gate. Early
mutations showed gaps at an eight-word header, a short capture header
and a second row with no index space. New cases cover all three.
The failed-reservation mutants left the status set until the caller
discarded the loan. The ledger records those equivalences.

[inferred] A retained test count is meaningful only with the same
inputs. The harness fingerprints the actual joined source, tests and
dependencies. A raw vector change triggers the same checks as a K
change. The generation harness counts calls after resetting transport
probes, including each opcode. The probe compares the installed
adapter helpers with private reference answers, poisons each binding
and separately links a driver substituting the reference result.
The latter must fail for lack of a call even though the value matches.
This tests helper calls in isolation. Case traces measure what the
integration suite reaches.

[observed] Before the changes, the full stock run also reported
`Too many open files (os error 24)` for interrupted publication.
The adapted run lacked that failure. Both retained the same four
package failures. See oracle/before.json for the names and output.
The pre-change evidence is kept separate from the new comparison.

[observed] The pre-audit comparison had no change in named results.
Contract had 2,273 passes, 118 failures and four ignored on each
build. All 19 dependent tests passed in both. The 551 reference
records include 88 new signature and traversal vectors and eight
additional capture steps. The typed projection added 292 K tests.
All 742 passed on the three builds and Wasm. Of 224 sampled faults
213 were refused and 11 had the documented equivalent output. None
timed out. The integration cases traced 16 of 16 package, 11 of 15
design and 10 of 21 icon threads. Missing observations include the
child watcher and SVG consultation paths.

[observed] The shared graph can record owners, missing paths and
consulted manifests once the caller supplies them. The small examples
in repro/graph_inputs.lsrk demonstrate this boundary. They cannot
recover which paths a real package references. In repro/lease.lsrk
the static C library exposes an editable Arena[CliDeclarationFiles].
The same build writes `// C only. No Rust ABI for cli_package_lease.`
in the generated Rust file. The deployed capture adapter keeps
scalar backing and Arc leases. The earlier u32 attempt count and maximum
loan sizes limited the original comparison.

## Audit follow-up

[observed] The old fixed vectors accepted the dropped closing checks in
the option predicates and the missing target sort. The new vectors
refuse all three. The native fault runner also refused J3 in the extra
predicate stage and P2 on permission input 5140 (zero-based). The
runner relinks the mutated archive before the original search path.
It checks a million regenerated inputs against the original private
Rust functions. A K test reads the resulting target table to verify
compaction. The shared merge already keeps one row per decoded key.

[observed] The original capture trace reached the low word limit and
stopped with status 7. A new vector initializes the test-only counter
in the original Rust DeclarationFiles at 4294967294. Two failed opens,
a successful retry and a cache hit end at 4294967297. All three K
arms failed the extended trace before the change. The new header
retains a high word and rejects an old completion with an identical
low word. The u64 limit is a protocol refusal. The boundary test
sets the counter directly and does not issue billions of opens.

[observed] The first clean audit invocation stopped during mutation
testing. A store edit that substituted the byte cursor for the row
count survived. The map test now puts sixteen nulls before the first
object, making the two bounds observably different. Two permission
edits kept visiting an edge or an empty stack indefinitely. I stopped
that sweep and discarded the counts. The fixed Wasm check now also
checks a visit bound on these small graphs. The original source is
restored before the generated stage. Both stalled edits fail
test_cli_perm_2 under this check.

[observed] Two earlier clean runs differed by one CPU-time assertion
each. See oracle/audit-attempts.json for the different test names
and measurements. The original schedule overlapped differential
work with stock and then ran the adapter. The current schedule runs
both suites after all the differential work. This removes one source
of uneven load. It cannot remove other users' CPU activity or prove
that contention caused either result. The gate still fails for a
single new or missing failure.

[observed] The first sequential run still differed on the 10 ms
assertion. The unchanged adapted binary failed that case three times
and passed five times in isolation. Its test body builds contract_lower
rows and runs exact_forma and contract_lower directly. It does not call
the package helpers. I therefore ran both arms with the same two
physical cores available and recorded the Linux CPU mask. That mask
is a measurement condition on this host. It is not in check.sh.

[observed] The controlled full run finished in 796 seconds from a
clean Linux checkout at 078439e9a0. Contract had 2,274 passes, 117
failures and four ignored per arm, and both dependent runs passed
19 cases. Every named outcome agreed. The check compared 577 Rust
records, 100,000 extra predicates, 806 boundary cases and a million
rounds for 40 measured operations. All 764 fixed K cases passed on
all four targets. The mutation ledger covers 288 edits, 276 refused
and 12 reviewed as equivalent. None of the four original runtime
failures in packages.rs was resolved.
