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

[observed] The vendor directory records base snapshot 007 (fields, number,
text, radix, pull, ignore and JSON), the collection remedies, location store and URL,
manifest string quoting and store/operation SHA-256. The joined build
normalizes indentation. wire.lsrk, codec.lsrk, drawing.lsrk and
images.lsrk specialize field lookup, duplicate detection and validation.
The arrival reader accepts reordered fields and ignores extra members.
The adapter forwards serde primitives, keys and enum choices to the
selected Rust format. Most lib.rs derives still require the caller's
generic Rust visitor. An arbitrary F or A on Turn can implement its own
serialization, default and equality outside this crate.

## Independent audit at 31a620780c

[observed] The reviewer's K2 and K4 programs failed the new Pilot
cases before the other implementation changes. The unchanged control
passed. K2 returned false for test_ea_box_exponent_13. K4 trapped
at bytes.set(25) with a length of 25. The new viewport and short
image loan tests also failed on the prior implementation. On the
corrected source the clean standalone suite passes 260 direct cases
and seven replay chunks plus 69 matrix cases on each execution path.

[observed] f32_from_bits followed by storage in a K record canonicalized
the incoming NaN. A lookup now selects the source range using integer
metadata and copies the selected words. The u32 arena rejected
as_mut_slice with "unknown Arena method". A borrowed arena supports
at and set, so the image table uses that interface only for the suffix
beyond the loan. The hash probe and pending report passes each use the
same storage abstraction. No partial batch is published on conflict.

[observed] The first focused sweeps found 10 survivors across 160 edits.
After the additional tests, the two files with new cases were run again
with the same candidate selection. The viewport result went from 34
refusals to 38 and the image result from 37 to 39. Bindings refused 40
and collections 39. Four equivalent edits remain, including the earlier
collection kind dispatch. The 33 unmoved results stay historical. No
new claim relies on treating a different compiler's runs as current.

[observed] A first adapter trial hit a malformed Python import and then
E0425 for an unqualified helper inside generated binding modules. The
bridge now uses crate::alter. The release check exercised the actual
stock Rust body after a successful K call for every audited method.
All eleven were rejected. In six probe modes, 81 of 85 early returns
changed output or exit status. All 85 substitutions made after the
native call changed output or exit status, including the four previously
caught only through a missing return marker.

[observed] The full run used an archive of e55a5e78d5, Rust
fa6a2bcc0b and compiler 3214567e. Cargo cached the dependency builds
before use. The standalone run used ea70678341, which has the same K,
vectors and standalone checks. The seven base sources matched snapshot
007. The 544 API checks include 260 direct cases and 284 chunks. Each
path also ran 69 matrix cases. The 17 shared module checks repeat cases
included in the 260. Lean approved 3,536 of 4,599 sites on each API
target and 4,011 of 5,267 on the full Wasm replay. All 94 API mutations
produced named Pilot test failures. The three additional matrix faults
were refused on all native test arms. The nine million generated inputs
matched stock. The separate viewport comparison matched 624 field
cases and 20,000 randomized inputs.

## Earlier compiler updates 6 and 7

[observed] At integration commit 549c1a092f the full pre-change check ran
on 335a4d45. The baseline passed 460 full and 183 standalone tests per
execution path. Lean approved 2,923 of 3,923 sites on each API target and
177 of 219 on the matrix. The adapter refused 75 bypasses across 63
exports. Snapshot 007 changed the TOML library outside this vendor set.
The seven checked inputs were byte-identical to 006.

[observed] The compiler advanced during the work. I merged the local
integration branch again and used a fixed copy of 3214567e and its Lean
checker on the clean export of 0633b3febc. Shared clock fields and serial
state, inventory and receiver rows now have one declaration per type.
The native graph tests passed 2, 13 and 2 cases respectively. The joined
suite includes these same 17 cases, so totals below count them once.
Private types and non-sibling vendored code still use the joined build.

[observed] Clock input now crosses the adapter as generic format events.
K records keys, handles duplicates and chooses the untagged form. The
clock generator checks the Cartesian product of nine edge inputs before
randomizing both positions. It compares the ingress complement, pair
presence and observed bits. The viewport oracle changes each of 48
float slots independently with nine bit patterns and compares validation,
projection, region and segment results against Rust. Runtime diagnostics
use immutable K message storage. Rust cannot evaluate the seven foreign
calls during constant evaluation. Generic serde outside the clock still
requires the Rust visitor or serializer.

[observed] Inventory rows and family counts are local numeric arrays
lent to a K summary function. A mixed family contributes zero sites.
The 38 real rows have 18 carried, eight interface, zero refused and
12 absent rows. The original Rust summary reports 128 fully covered
sites. Twelve synthetic tables test status and prefix boundaries. K
also compares direct and forwarded receiver names for eight configurations
and 48 synthetic declaration sets. The discovery of enabled declarations
still belongs to Rust. Compiler tests also use Rust to resolve dependency
paths and inspect diagnostics. The little-endian unit fingerprint now
comes from K and matches the original helper.

[observed] K selects the first absent field in generic drawing and image
maps and routes oversized store batches. Reply and drawing adapters lend
a generated counter record for a single checked edit. The image fixture
tests all 64 combinations of session, revision, generation, taken state,
operation and host result against the original Rust methods with a
producer double. K checks the verdict, producer call and remaining
flight state. Additional fixture cases cover styled measurements and
the write, release and cancellation predicate on private turns.

[observed] Thirteen changed files were swept on 3214567e. Of 441 edits,
422 failed tests and 19 were equivalent. The remaining 24 files keep
920 edits at 91ed8193 with 904 refusals and 16 equivalent edits. The
combined 37-file result has zero timeouts. The inventory prefix,
missing stamp, short output, trailing content, invalid key and detail
tag cases were added after the first sweep. The two additional private
range tests run with wire and collection mutations. An independent run
of the 255 direct tests plus those two passed in native optimized,
checked, Pilot and Wasm builds.

## Evidence and limits before the independent audit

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

[observed] The host synchronizes serial reservation and supplies
fresh entropy on a new construction. K uses SipHash-1-3 for the std path,
with separate zero-key hash comparisons. The no_std path uses a salt and
serial. Generation checks compare range, reuse and freshness across
10,000 generations and two children. Random outputs cannot be compared
bit for bit across processes. This sample cannot prove global uniqueness.
The drawing serial has its own lock and explicit exhaustion refusal.

[observed] Native -O3, ASan/UBSan with forced checks, Pilot and Wasm
each passed 608 tests. There were 284 frame chunks, 255 direct K checks,
68 matrix vectors and one matrix boundary test. The standalone K
build passed 331 checks with RUST_TREE, LANE_ROOT and KPORT unset.
It replays seven compact sample chunks in place of the full log.
Lean approved 3,480 of 4,517 sites for each API target, leaving 1,037
runtime checks. The standalone run produced the same counts. The replay Wasm build approved 3,955 of 5,185 and
the separate matrix builds approved 178 of 219.
Native comparisons matched 10,009 readings, 3,072 verdict and access
count cases, two million clock forms, 432 viewport field combinations
and 20,000 randomized viewport cases. The sweep varies six identity
and authority faults, three classes, two doors, four outcomes and two
window sizes. All 92 API mutations and three matrix edits produced a
failing K test. The reduced mutation corpus keeps two requests per method,
six examples of frequent operations and six per issue class and ticket
equality combination, subject to availability.

[observed] The native generator compared one million cases per input
family. The seed and grammar are in oracle/generated.rs. JSON comparisons
use serde_json with the exact workspace features. An accepted input must
produce equal values and an equal serialized byte sequence. An invalid
input must be refused. The byte codecs do not return the full text of
serde diagnostics. The generic visitor and serializer remain separate
integration paths.

| Family | Accepted by stock and K |
|---|---:|
| Arrival | 400,398 |
| ReplyStamp | 177,137 |
| DrawBox | 409,995 |
| ImageSize | 238,353 |
| DrawList | 351,204 |
| DrawFailure | 182,322 |
| Observation text | 429,314 |
| Location | 1,000,000 |
| Collection ID | 1,000,000 |

[observed] The exhaustive Unicode run covered 1,112,064 scalars.
Location and collection cases use valid Rust strings. The validation
suite separately supplies malformed UTF-8. A 100,000-report K stress
test covers equal duplicates and a conflicting final report with no
partial publication. It does not measure adversarial hash performance
or represent an equivalence check on arbitrarily large source arenas.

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

## Third audit and compiler updates 4 and 5

[observed] During the first long Cargo comparison the shared compiler
and checker switched from 9d7587d8 to 91ed8193. The standalone and
full builds of the same bytes differed by two Lean approvals. The extra
approvals were in gm_err and ea_admission_probe. I discarded that
mixed run as evidence. For the new runs I copied both tools to scratch
and checked their SHA-256 hashes against the installed pair before use.
The collection vendor matches 513a16a27, including the three new status
constants.

[observed] The previous reader misclassified an exhausted skip stack.
The audit case failed on the original build at depth 65,536 with an
equally long loan. The enclosing object adds another level. The empty
loan also failed on a 65,535-level array. K now grows local storage on
demand. The depth prepass ignores escaped delimiters in strings. The
grammar and subsequent field validation still run in base and wire.
The native sweep covers 54 combinations of reader, array or object,
depth and scratch size. Both targets pass direct small-loan regressions.
The fallback uses O(depth) extra bytes and a linear scan of the input.
A caller can avoid the extra pass with sufficient scratch.

[observed] The adapter exercises the separate byte path without using
serde on the K side. The host still supplies generic serde transport for
typed callers. ea_runtime calls the public viewport and collection API
and observes entry bits from the generated C functions in addition to
stock output. K returns are also checked by the separate probe programs.
Replacing the overlay viewport.rs with the stock file in a separate
scratch build failed the guard. Its mask was 1920 instead of 2047,
leaving just the four collection bits set. The reference and generator
link against uninstrumented native code.

[observed] Four enum declarations supply 60 names before sorting. K
orders and deduplicates these, and checks every configuration name.
The private fixture helper supplies identity mutations and expected
refusals. Independent parts of the harness supply the expected result
for all eight combinations of refused or accepted delivery, state
change and revision change. The inputs include both Snapshot debug
strings. K compares them, with Rust still responsible for constructing
and formatting the actual scene. The helper tests also cover fixed
measurement, response bodies and output capacities.

## Earlier independent rerun on 91ed8193

[observed] The pinned compiler is 91ed8193. The reference and the
scratch overlay both use rustc 1.100.1. The two reported silent
findings were negative language probes containing Rust declarations.
They now have .invalid extensions. The build copies them to scratch
and asserts the two rejection diagnostics. The joined-source audit
rejects untyped arithmetic on float literals outside the f64 library.

[observed] The viewport overlay replaces seven const methods with
runtime calls to the generated K library. This costs callers the
ability to use those methods in const expressions. The drawing
adapter now uses K to construct acknowledgements and project session
and stamp. K validates packed u8 fields and u32 image identities
before narrowing. Tests cover refusal order, including stale scope
before wrong session and invalid reported identity, and invalid
source bytes before a full output buffer. Reply identity exhaustion
releases the lock and returns a refusal that the adapter maps to
the Rust panic.

[observed] The independent audit found three surviving mutations and
twelve failing regression cases. The original code failed all twelve
new checks on each arm. In the replacement implementation the shared
snapshot supplies number events and a nonrecursive ignored-value
scanner. The Rust table generator and the exhaustive Display comparison
check the escape table independently. The generated JSON comparison
also found a single-precision rendering threshold mismatch. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for each repair and limitation.

[observed] The expanded sweep covered 31 files with 1,160 seeded faults.
There were 1,126 refusals, 34 equivalent survivors and zero timeouts.
types.lsrk and vendor/base/fields.lsrk had no candidates. I ran the
sweep by file groups in scratch copies, added direct tests and reran
affected samples. For the repeat with 91ed8193 I used the standard
driver for the updated collection snapshot. For the rest I copied only
the file under mutation, joining each copy with immutable neighbours and
the committed tests from the same export. Each unchanged join had to
match the standalone build input byte for byte. The shipped faults
driver copies the entire crate. Both runs agreed on all per-file totals and survivor identities.
oracle/results.py checks source lines, totals and
every survivor against mutation-results.tsv and mutation-survivors.tsv.

[observed] The extra sweep uses laser lower-k and the compiler's checked
Pilot library with five million fuel per test. It includes 776 committed
sample records or the 68 stock matrix observations and a boundary test.
The ordinary gate still runs the fresh replay on all arms. The separate
negative checks for 82 API variants share unchanged code to limit
compiler work. Each changed function and its transitive callers get a
distinct name. The runner requires an attributed failure and falls
back to an isolated variant when a batch cannot supply it.

## Integration and repository checks on 3214567e

[observed] The clean export used rustc 1.100.1. File hashes and
modification times were unchanged by check.sh k, check.sh and the
benchmark. The harness reported 70 default and 108 selected tests, plus
41 tests in exact-engine-worker. All 103 collection answers, 28 wire
answers and 62 image batches matched. Across six modes all 85 skipped
calls to the 69 production exports were detected. For 81 the output
or status changed. The missing return marker detected the remaining
four. Both Cargo profiles also checked eleven native function entries.
The two independent Cargo bypasses failed as required.

[observed] The repository's combined npm run check timed out during
the cap tests. Three runs reported 60.05, 60.18 and 60.07 seconds.
Using an empty template directory for the disposable Git repos also
timed out after 62.24 seconds. The script reported four failed checks
including the timeout, with no budget left for issues and references.
Separate runs passed the seven budget categories, 22 cap cases, issue
format and 2,288 references in 337 LLP documents across 58,260 files.
The timed gate remains open. Testing was on Linux x86-64. There is no
macOS arm64 result.

## Earlier integration evidence on 91ed8193

[observed] The clean Git export ran the default gate and standalone
K check on Linux x86-64. Crate manifests of file hashes and modification
times were unchanged. The selected Rust test suite passed 108 cases
and the default suite passed 70. The unmodified exact-engine-worker
suite passed 41. The overlay matched 103 collection cases, 28 wire
cases and 62 scoped image batches.

[observed] Across six probe modes all 75 individually injected early
returns were refused. For 71, output or exit status changed. The
remaining four were detected by the missing successful return.
Substituting the stock Rust executable for ea_probe in scratch also
failed the check despite byte-identical stdout and successful exit.

[observed] The two partial rows credited at rung 3 are collections and
viewport. The remaining four source rows include independently tested
K byte codecs. The generic serde overlay exercises only part of that
work, so those rows stay at rung 2. The nine test replays and the five partial
test fixtures also stay at rung 2. The compiler probes in borrowing.rs
and inventory.rs are untouched. No macOS arm64 run was available.

## Earlier repository gate on 91ed8193

[observed] npm run check repeatedly timed out on this shared host.
The final attempt reported "Gate exceeded its 60-second budget" and
"4 check(s) failed in 60.45s." The caps tests hit the deadline, then
the issues and LLP commands had no time left. Running the four commands
individually passed the budgets, all 22 caps tests, issue format and
2,089 references in 310 LLP documents across 47,005 files. The timed
gate remains a failure.

## Earlier authoring friction

[observed] Pin 91ed8193 accepts public records made of fixed-width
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
the scratch exec wrapper was installed. The test logger initially moved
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

[observed] The new integration example initially failed to compile
without native and canvas support (E0599 and E0433). The text and
drawing calls now have the same cfgs as their public API definitions.
In a direct probe, the first ReplyStamp visitor produced “invalid type”
for -1. The original visitor returned “invalid value”. Handling signed
numbers explicitly restored the original message.

[observed] The first archive run of the expanded overlay stopped at
the selected link. The new archive exported all three symbols, while
both cached ea-k rlibs contained the previous api.o. The errors were

~~~
rust-lld: error: undefined symbol: laser_ea_ack_words
rust-lld: error: undefined symbol: laser_ea_draw_field
rust-lld: error: undefined symbol: laser_ea_view_project
~~~

Cargo could reuse an executable built with the previous workspace path
embedded by env!. The script now reads CARGO_MANIFEST_DIR at runtime.
The library name carries a prefix of its SHA-256 so changed K code
also changes the link request. On the first retry Cargo reused the old
script output, including its old link search path. The same three
errors recurred. The bridge now takes a package version derived from
the library, binding source and overlay path. A focused preflight with
the warm cache embedded the current object byte for byte. In that earlier round I then
repeated the whole gate from a new archive and a fresh scratch overlay,
retaining the Cargo cache. For each profile I extracted api.o with ar
from the newly built ea-k rlib. Both objects matched the current
native object byte for byte. Both link search paths named the new
workspace.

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
pair=0 rust=3759802 k=2344731 rust_repeat=3479626 sum=2899414331082552320
pair=1 rust=3728343 k=2896849 rust_repeat=3525902 sum=2899414331082552320
pair=2 rust=3745245 k=2925773 rust_repeat=3630179 sum=2899414331082552320
~~~

The median paired time change for K relative to Rust was -22.3% (range -37.6% to -21.9%).
A second Rust traversal relative to the first gave -5.4% (range -7.5% to -3.1%).
These results describe one small workload on a shared host.

## Audit rerun on Linux x86-64

[observed] The selected and default dependency builds took 62m38s and
32m36s respectively. The final export used the same revision throughout.
After an interruption during the Cargo examples I resumed at ea_calls,
ran the remaining examples and checks and regenerated evidence.json.
The six probe modes exercised 69 bindings. All 85 substitutions changed
output or exit status. The two ignored failures reproduced on all
three runs. The supplemental benchmark used the same protocol as above.
The median paired change was -25.9% (-32.6% to -1.5%) for K and +3.9% (-1.1% to +62.2%) for
a second Rust run. Scheduling noise was large on this machine.

~~~
arrival_ingress samples_ns elements=1048576 input_bytes=32768 result_bytes=8 heap_bytes_in_loop=0
pair=0 rust=2658301 k=2618545 rust_repeat=4310659 sum=2899414331082552320
pair=1 rust=4138295 k=3066077 rust_repeat=4301311 sum=2899414331082552320
pair=2 rust=4161027 k=2804295 rust_repeat=4114630 sum=2899414331082552320
~~~
