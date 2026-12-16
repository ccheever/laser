# Web census and admission

## What ran

[Observed] Rust 1.100.1 at the Exact3 pin compiled the unmodified method
bodies in a scratch tree. A child test of census reads the private
expected set. The scratch build adds that test, a diagnostic adapter module and the link search path.
Source in RUST_TREE and the crate's existing tests stay unchanged.
A second tree replaces selected bodies for the integration run. See
[evidence](evidence.json) for pins, commands, counts and results.

[Observed] Before the independent audit, the original crate supplied 237 answers. These include a
compiled feed plan, the four omission keys from the census tests,
handler undercounts, conflicting classes, duplicate entries, binding
settlement, refusal order, reserved dataset words and account errors.
The 69 full-index comparisons observe all three sets after each of
23 transitions. They cover a document change, cache replay into only
one destination, empty and non-ASCII keys and repeated classes. The
fixture includes class sets larger than the two-class mixed exception.
Index outputs retain the first occurrence in bytewise key and class order.

[Observed] On 335a4d45, with 35 boundary cases and one facts fixture, the initial 273 passed
on native-o3, ASan/UBSan, Pilot and Wasm. The linked Rust harness ran
one million inputs per entry for dataset names, record destinations,
site kind and index, line offset, source index, account compiler fix and
warning ID. Three more million-input comparisons exercise delta encoding,
the ordered class index and the live record stream against both original
Rust maps, including duplicates, stale cache rows and resets. It regenerates the expected byte strings, offset and tag
choices from the Rust code and standard library on every run. It tests
malformed UTF-8 for the first two every 256th iteration. This generator
does not cover full publication, arbitrary malformed event streams or all OS paths.

[Observed] On the first diagnostic build on 3214567e both native64 and wasm32
received 349 Lean approvals out of 502. Its 153 residual sites keep runtime
checks on row extents, caller slices and arithmetic in the private
tables. The earlier graph on 335a4d45 had 322 of 475.
On this host clang needed the toolchain's rust-lld exposed as wasm-ld
in scratch. The compiler itself stayed unchanged.

[Observed] The silent-result audit found five dynamic needles in the
group. Equal lengths bound byte equality and previous keys, the word
prefix checks its minimum size and both fix suffixes check the remaining
length after the delimiter. A new replay covers different bytes at equal
length, short needles and haystacks, exact matches, duplicate keys and
prefix boundaries. The production join compiled with no unresolved or
duplicate declaration. The production fixed arrays hold ten or twenty decimal digits. All internal arenas use the zero budget form. There is
no f32 arithmetic, Slice[i64] or NaN comparison in these sources.

## State and dependencies

[Observed] Snapshot 007 of base supplies byte comparison, UTF-8 validation,
search and decimal parsing and rendering. WebSpan imports directly
from the lead's types.lsrk. Private records and helpers share a unit in
the order file. The standalone build stages the reachable records functions and their
private helpers in names.lsrk. Its path API supplies relative path offsets.
The lead's web join resolves the records declarations in place. After the integration merge at 85595e109, facts supplies
web_plan_baked_path. The standalone harness stages the sibling's own
two path functions and their PLAN_NONE definition. The combined web
module already contains those declarations. Census consumes the immutable
node, region and arm rows and marks visibility and dead-length claims.
A cross-group test uses the facts Rust fixture in both dead-length
extremes. The refreshed adapter passes this same plan layout to K. Route
inclusion and active expression dependencies still come from Rust.

[Observed] The local data.lsrk implements the portion of contract/lower
dataset spelling, paint exceptions and projection host reservations
needed for authored_data. All word tables are in the source. There is
no Rust-to-K generation at build time. Full auth, compiler sessions,
JSON, source identities, snapshots and plan evaluation are open
dependencies. See [integration notes](NOTES.md) for the requested row.

[Observed] A sorted arena built per call settles each required item,
compressing the observed classes to missing, single, markup/script pair
or conflict and retaining a build bit. The independent full index returns
all classes. The refusal table implements both replacing admission and
first-wins insertion, with distinct keys for command sites. A caller
can discard a failed call and retry from immutable bytes. The original insertion loop moved a suffix for each reverse-ordered key. The audit follow-up replaces this loop. Rebuilding tables also repeats work the Rust
publisher does once. The lead accepted WebCensusEmission at the integration merge d4768576f.
The K consumer validates both byte spans and the destination mask before
serializing an event. A cache entry from another document can still
contribute a publication class. The new adapter intercepts projection resets,
activation cache extensions and region transactions. Its two byte logs
retain static class references for Rust snapshot compatibility. K
indexes them in a private arena and emits the actual stream that feeds
handler counting and settlement. The remaining Rust maps are boundary
snapshots for the cache, serialization and direct iteration. Rust also
owns lifetime and allocation of the backing transport buffers. The
groups sharing compilation and publication must supply the rest of the
attempt context before Census can be independently K-owned.

## Audit and limitations

[Observed] In the new adapter, expected keys are appended in input
order. K deduplicates during settlement. Diagnostic inserts use the K
refusal index, then retain serialized K answers at the returned ordinals.
The original adapter rebuilt the table on each insert. The current adapter collects a log and defers K indexing until a read. Editor state uses the lead's WebRequest,
WebCompletion and WebProgress. The state machine accepts synchronous replies for the current session handle. A failed root
canonicalization requests the original app path. A compiler refusal
never requests preparation. The two [reproductions](repro) distinguish
the missing external effects and the required outputs.

[Observed] The explicit mutation gate first builds and runs an unchanged
Wasm control, then requires an assertion failure on each of 38 changed
programs. The larger kmutate audit exercised all candidates on common
and census, and sampled the other files. The audit uses the actual
private functions and a reduced import closure to keep each link small.
The three-arm differential and released Wasm runs use the full imports.
The refreshed sweep uses the full replay corpus. Initial survivors included
propagation of short writes, the exact handler prefix, the wrong mixed
pair in either order, malformed UTF-8, a hint at offset zero and a
zero command distinct from absent. The boundary tests and targeted
rechecks preserve those fixes. [Equivalent edits](mutation-survivors.tsv)
are documented individually. A sampled sweep cannot rule out other
misses.

[Observed] The alternating benchmark compares a million
one_handler calls per process, including construction of the owned error
on both sides. The unchanged Rust method was compiled with rustc -O.
The other arm used the generated binding and a release K archive.
In the first audit pass, median elapsed time was 6.39 ms for Rust and 11.13 ms for K. Median
process peaks were 2,532 and 2,340 KiB respectively. K samples ranged
from 8.51 to 12.39 ms on the shared machine. These samples do not
establish a speed advantage. Startup is excluded from elapsed
time and included in RSS. The ABI, allocation and shared host load
matter at this scale. This result measures only one small method.

[Observed] On 335a4d45 the 11 kmutate sweeps attempted 481 of
1,989 possible changes. All 317 census and 20 common edits ran,
plus 16 sampled edits for each of nine other files. The first run
rejected 470. Ten survivors are equivalent, including a less-than
comparison reached only after an equality return. One fault escaped. A changed return value reported success when the
private arena rejected an insertion. The
[recheck](oracle/entry-recheck.json) uses a one-byte arena, an exact
16-byte arena and a duplicate that must fit at capacity. All 274
cases passed on all four targets. The unchanged set of 16 entries
mutations went from 14 refusals to 15. The resulting 471 rejected
changes and ten documented equivalents cover this sample. Commit
bad96f2a83 retains the earlier driver output and its mutation failure.

[Observed] Twenty targeted rechecks cover old misses and alternate
operator positions. The generated ABI control ran all 42 entries and
returned early at each one in turn. All 42 omissions failed the
post-call count. These are call-presence tests with default arguments,
separate from comparisons of returned values on the real inputs.

[Observed] The original 91ed8193 run was superseded during the
mechanism matrix test by compiler 335a4d45. The completed library and
Duo Lab outputs remain in [superseded.txt](oracle/failures/superseded.txt).
The new graph uses the records module after its path-end addition,
the same facts path query and the new K live reader. All fresh runs
started with the compiler and Lean checker named by the environment.

## Diagnostic ownership on 3214567e

[Observed] The published diagnostic interface points to the Exact3 diag
owner. Its record and builder helpers are private. Census imports the
lead's WebDiagnostic and the records owner's diagnostic, range and path
functions. The standalone transport imports dg_run from the runtime
assembled by the diag owner's join. The staging code selects its reachable
declarations and makes duplicate base exports private. This avoids a
second TOML build entry and a second public base_Decimal. No definition
of DgRange or WebDiagnostic is maintained in this group.

[Observed] The light web record lacks expected, ordered fixes, host facts,
related records and consequences. K emits a field operation and argument.
The diag runtime updates the complete record, preserving other fields.
The adapter provides scratch buffers, carries serialized payloads through
the refusal index and converts at the typed Rust API. A mutable message
callback in the publisher, Debug quoting of hatch words, source
provenance and the session and publication graph still involve Rust.
[Notes for the lead](NOTES.md) specify the missing handle and callbacks.

[Observed] The first replay passed 281 tests on the three native arms
and Wasm. All 38 explicit faults were rejected and all 50 generated
entry omissions detected. The changed implementation files have 201
possible kmutate edits. The first sweep rejected 46 of 52 attempts.
Two edits to common and one to issue are equivalent. The other three
revealed two uncovered Unix path rules. Rust Path::strip_prefix with an
empty app still shortens a/. to a. A literal backslash stays intact in a
file name with or without the app prefix. These checks are now in
oracle/issue_tests.lsrk. The [identical sample](oracle/location-recheck.json)
then rejected all 16 changes in admit_issue. The three updated files
therefore account for 49 refusals and three equivalent edits.
The expanded replay passed 282 tests on each native arm and Wasm and
rejected all 38 explicit faults. Its production source hash matches the
initial full build. The ten unedited files retain their hash-checked
335a4d45 results in commit dd2c99324a. The audit follow-up replaces that historical sample.

[Observed] The Rust comparison matched all 237 saved rows and 18 groups
of one million native comparisons. The eight new groups compare refusal
construction, field updates, the applied diagnostic, node labels, repeated
site and hatch messages, compiler refusals and account locations.
The harness checked each generated wrapper twice, once with a skipped
call and once after replacing its returned length or status with zero.
All 16 checks detected the injected fault. These are comparisons against
the Rust answers and assertions on returned bytes and lengths. The broader
50-entry call count check independently tests whether each entry ran.

[Observed] The [repeat](oracle/capacity-recheck.json) capped workspace
growth for each slice at u32::MAX, including the table of u64 elements.
All comparisons and the 16 controls passed again. The boundary assertions
exercise capacity arithmetic, without allocating multi-gigabyte buffers.
The owner's dg_run requires contiguous input and output slices. Inputs
or encoded records beyond that binding still need a streaming interface.

## Independent audit follow-up

[Observed] The [audit response](AUDIT-RESPONSE.md) describes the fault
controls and the changes to settlement. The first revised native64 and wasm32
builds each have 353 approvals and 168 residual checks. The additional
sites include the span merge, the borrowed walk storage and overflow
paths. The Rust oracle produced 386 vectors, including every reserved
word. The additional admission cases isolate each request bit and test
single-slot, two-slot and three-slot work stacks. An error in the first
borrowed stack test used a u64 budget where K requires u32, then moved
a loan in a loop. Separate arenas allowed the tests to compile.

[Observed] On the shared machine the [repository gate](oracle/failures/repository-audit.txt)
exceeded the 60 second limit. [Separate checks](oracle/failures/repository-audit-parts.txt)
passed the source budgets, 22 caps tests, issue format and reference
validation. The latter found zero errors in 2,307 references and 61,800
files. The Darwin SDK selection was exercised against simulated SDK paths
on Linux, including an explicit override. A real macOS run is outstanding.

## Cache snapshots and Debug strings

[Observed] The first [census sweep](oracle/failures/census-first.txt)
accepted changes to the event push and merge failure codes. Settlement
now borrows separate arenas for events, scratch rows and aggregate rows.
The new tests exhaust each one independently. They also require equal
keys to keep their first observed class, even in descending class order.

[Observed] The activation cache retains two ordered row lists in the
scratch adapter. K emits the ordinals and marks group boundaries for
both destinations. The adapter no longer builds a BTreeMap of BTreeSets.
The first extra test used the reserved name out and immutable take
on an editable slice. Renaming the output and using take_mut fixed
the compilation errors. Scratch compilation also requires a versioned
wasm-ld, which check.sh provides on this host.

[Observed] The committed K Debug writer comes from kernel/style. Its
Unicode table is checked against the owner's generator with rustc
1.100.1. A separate comparison of every Unicode scalar against Rust
Debug checked both isolated characters and a letter followed by the
character and a control. All 1,112,064 comparisons agreed. The new
formatter and grouping sweeps refused all 45 and 65 mutations.

[Observed] On 3214567e both revised targets have 404 approvals and 199
residual checks. All 450 tests passed on each of the three native arms
and Wasm. The 38 explicit changes and 36 targeted repeats were refused.
The release scale check compared every byte for one million ascending
and descending keys and took 120 ms and 347 ms respectively on this
shared host. The first cache revision at fd30d28f07 had median elapsed times
of 6.56 ms for Rust and 12.18 ms for K per million one_handler calls,
with median peak RSS of 2,460 KiB and 2,444 KiB. The earlier experiments
are not measurements of this version.

[Observed] The [revised repository gate](oracle/failures/repository-revised.txt)
again timed out after the budgets passed. Its [four individual commands](oracle/failures/repository-revised-parts.txt)
all exited zero, including 22 caps cases and 2,371 references in 66,351
files with zero errors. The complete [repository check](oracle/repository-check.txt)
then passed within the time limit in 31.66 seconds, including 2,371
references in 66,354 files.

[Observed] The [superseded assigned run](oracle/failures/first-assigned.txt)
completed the library and three assigned targets. Its driver was stopped
after the assigned batch and the failed mutation sweep. The revised full
check uses its own scratch directory. The [joint build](oracle/joined-audit.json)
with records, facts and modes resolved 88 sources in three modules.
After the integration merge at 9d23ff93aa the [same check](oracle/joined-current.json)
included file_map and resolved 91 sources in four modules. The staged
production program, tests and the seven imported module files remained
byte-identical. The records owner now consumes shared file and plan rows
but still needs the node-to-source locations and typed selection program
for provenance. The two census dependencies remain open in SEAMS.tsv.

[Observed] The driver at 7fdb0114d5 recorded all 88 web targets and the
dependent. It also marked five named targets missing because the checker
guessed the source path from the Cargo name. Each has an explicit path
under tests/support. The corrected checker compares each batch with the
source paths from cargo metadata. In a scratch replay, removing one
target at a time from the actual parsed target table detected all 89
omissions. The earlier driver failure and its full output remain in
7fdb0114d5. No test limit or expected target count changed.

[Observed] An archived K-only build with no Rust files, no reference
tree and fresh caches matched the production digest, 450 passes and 38
seeded refusals. The [receipt](oracle/k-only.json) was produced by
check.sh k. The main check compares the 386 saved answers with a fresh
Rust harvest. The revised [baseline](baseline.json) measured 7.86 ms
in Rust and 7.74 ms in K with median peak RSS of 2,448 KiB and 2,460
KiB for one million calls. The change from the previous samples on the
same sources illustrates the effect of shared machine load.

## Earlier integrated experiment on 335a4d45

The original evidence and failure logs for this section are in commit
bad96f2a83. The current package logs are replaced on each full run.

[Observed] With the 335a4d45 archive, the scratch overlay ran the original
library, all 86 Cargo integration targets and documentation. The library
and three assigned targets ran together, then the dependent, then the
remaining 83 package targets in seven batches of at most 12, then the
doc test. Separating the links limited disk use. The package passed
1,032, failed 52 and ignored 250. The [package log](oracle/failures/exact-static-web.txt)
includes nested test output. Totals count each enclosing Cargo target
once. The [dependent](oracle/failures/exact-web-routes-check.txt)
passed 85, failed six and ignored 21. An earlier [run](oracle/failures/routes-before-output-directory.txt)
also failed two file writes. Creating the scratch workspace target
directory fixed those two cases. The lead's Linux runner denied Internet
sockets, including loopback. Four library cases lacked bin/esbuild.
Other failures include versioned output names and byte limits.

[Observed] All 50 package failures in the [lead's stock results](../stock.json)
matched by name and panic site. All six dependent failures matched by
name and five by site. The [local controls](oracle/local-controls.json)
reran the three differences on both the original and the adapter under
the same settings. Both builds passed the drawing regression that had
taken 1.111 seconds against a one-second limit. Both failed the browser
fixture parser and declared split byte record at the same locations with
missing rolldown/parseAst. This leaves the full runs failing. Matching
a panic site cannot establish that all earlier values were identical.

[Observed] Trace records after the binding returned successfully show 35
distinct K calls in the package and 20 in the dependent. All required
names were present. Each test thread records a name once. This measures
presence only. Some assigned tests have no direct calls on their own
threads. For example, the transitive resource test still exercises Rust
traversal. In the editor probe, passing a double reference to the Rust
overlay setter initially prevented compilation. Destructuring the extra
reference fixed the probe. All 12 observations then matched on the two
trees, with the path prefix normalized. The six buffers cover the saved
feed, a valid edit, missing name, unclosed string, empty source and a
return to the saved feed. Each used both a fresh and a reused session.
This checks real diagnostics, including error ranges, on those paths.
The state machine is also tested with synthetic cancelled and stale
replies. The Rust probe does not force those replies.

[Observed] The assigned files account for 26 ordinary passes, one failure
and six opt-in cases. All ten matrix tests passed, including the 2,701
publications. Both package cases, four author cases and five ordinary
census cases passed. Five Duo Lab cases passed and the development
popover reached 36,009 raw and 10,228 Brotli bytes against limits of
35,717 and 10,086. The lead's [stock output](../oracle/failures/stock-exact-static-web.txt)
shows the identical overrun. All three extra census cases passed separately.
The first Duo Lab preparation wrote two censuses, but the
[census](oracle/failures/extra-duo_lab_census_matches_its_awaited_refusals.txt)
and [publication](oracle/failures/extra-duo_lab_publication_matches_its_awaited_refusals.txt)
checks both reported a missing exact-web-bake. Building that workspace
package offline and passing the Cargo artifact via EXACT_WEB_BAKE
allows the same staged executable to use the pinned evaluator.

[Observed] A second attempt inherited CARGO_PROFILE_RELEASE_LTO=false
from the harness. The [census](oracle/failures/bake-no-lto-duo_lab_census_matches_its_awaited_refusals.txt)
and [publication](oracle/failures/bake-no-lto-duo_lab_publication_matches_its_awaited_refusals.txt)
reported exhausted WebAssembly fuel at the document source. Removing
that override for the Duo Lab processes restored the evaluator's own
fat LTO setting. All three cases then passed with the original fuel and
byte limits. Preparation and live publication each reached 18 bindings
including settlement. The saved census comparison reads the resulting
JSON in Rust. The earlier evidence preserves both attempts. Across
the assigned ordinary and opt-in cases the final count is 32 passes
and one failure. Full K ownership of the providers is still missing.
Both source rows remain partial at rung 2 and all test rows at rung 0.

[Observed] The [first repository check](oracle/failures/repository.txt)
exceeded the 60-second wall budget. All [four parts](oracle/failures/repository-parts.txt)
passed separately. The [repeat](oracle/failures/repository-repeat.txt)
passed the budget checks, 22 caps tests and issue formatting before
timing out during reference validation. Running the latter on its own
checked 2,169 references across 49,102 files with zero errors.

[Observed] On 3214567e the [repository gate](oracle/failures/repository-diagnostic.txt)
passed budgets but exceeded 60 seconds. [Separate runs](oracle/failures/repository-diagnostic-parts.txt)
passed all four checks, including 22 caps cases and 2,305 references in
60,871 files. The original timeout remains a failed run.

## Final integration on 3214567e

[Observed] The [full run](evidence.json) on the revised checker exited
1. Both target sets were complete. All 44 web and 23 dependent binding
names observed include the entries required by the driver. The Rust
harvest independently compared 20,112,064 generated results and checked
all 156 binding faults. The million-key test took 85 ms ascending and
188 ms descending in this repeat. The two counter configurations
preserved eight post-call states, including the two caught panics.

[Observed] The original web tests passed 1,032 cases, failed 52 and
ignored 250. The dependent passed 85, failed six and ignored 21.
Both totals exclude six successful opt-ins and the twelve matching
editor observations. The assigned cases passed 26 in the ordinary
run and all six opt-ins. The literal popover development fixture was
36,009 raw and 10,228 Brotli bytes against limits of 35,717 and 10,086.
The authoring, mechanism and package groups had no failing test.

[Observed] The 50 failures from the lead's web run and all six
dependent failures matched by name. The additional browser fixture
failed on the original too. The deep drawer regression timed out
only in the mixed build, although it passed in 7fdb0114d5. The
[paired comparison](oracle/local-controls.json) returned 1. Both
trees lacked rolldown/parseAst at the browser and declared-split
sites. The drawer case took 1.60 seconds for a depth-30 publication
in the mixed run. The full mixed run saw 17.90 seconds at depth 3.
In both instances it reported the correct refusal and wrote no
output before failing the elapsed-time assertion.

[Observed] check.sh timing rebuilt each test executable from its
own tree and saved it before the other build could reuse its path.
Six pairs alternated which image ran first. The [measurements](oracle/drawing-timing.json)
cover both development modes and both depths. All six runs in each
arm passed, with maxima of 14.83 ms in Rust and 10.90 ms in the mixed
build. Only the mixed test reached the replacement binding. The repeats
do not explain the two earlier failures or establish timing parity.

[Observed] The [post-merge gate](oracle/failures/repository-postmerge.txt)
timed out at 60 seconds. The [four checks](oracle/failures/repository-postmerge-parts.txt)
passed separately including 22 caps cases, issue formatting and 2,475
references with no errors.

## Integration at cf2c777adb

[Observed] The [repository gate](oracle/failures/repository-final.txt)
on c2e300666e exceeded 60 seconds. All [four parts](oracle/failures/repository-final-parts.txt)
passed separately, with 22 caps tests and 2,510 verified references.
After merging 2eb275736a the [combined check](oracle/joined-integrated.json)
of records, facts, modes and census passed with 91 sources and four
modules. The [gate on this merge](oracle/failures/repository-integrated.txt)
exceeded its budget again in 60.04 seconds.
The [individual commands](oracle/failures/repository-integrated-parts.txt)
all exited zero, including 22 cap tests and the check of 2,549 references
in 82,987 files.

[Observed] The merge updated exact-diag's handling of source literals
and filesystem paths. Its imported runtime module changed. The compiled
census source and replay, names, plan, types and the three base modules
remained byte-identical to the full run. The census adapter requests only
diagnostic updates 30, 33 and 36. It does not walk fixture directories.

[Observed] The [vector rerun](oracle/postmerge-vectors.json) exited
zero. The staged dg_owner.lsrk SHA-256 was
54f8c5e98b378539a8727e90de41abb613e1a491a07686e6da0b75d9ab39f47b.
The replay Wasm module grew by 1,296 bytes. The compiler and Rust pins,
source and vector digests, both Lean totals, all replay counts, 38
seeded refusals, 156 binding controls and the twenty generated result
counts matched the full run. The Cargo integration results remain the
ones recorded in f0e9ebe13a.
