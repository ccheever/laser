# Native package generation

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop
**Author:** Codex
**Date:** 2026-12-15

## Comparison rule

Measure all eight combinations of module, worker and view flags in
20,000 fresh outputs per sample. Use one optimized binary with both
implementations. Rotate paired order after warmup. Compare emitted bytes
before timing and accumulated lengths during timing. Record output capacity
and a Rust repeat as noise control. Require the paired median time ratio
and upper 95% bootstrap bound below one against equivalent and shipping
Rust before considering adoption. A section result cannot establish
integrated build parity. Retain shipping Rust. No language change proposed.

[observed] The first hook replay passed on all arms. A short window
leaves its sentinel intact. The adapter including initialization and
UTF-8 conversion took 2.44 times reserved Rust (95% interval 2.05 to
2.91) and 1.10 times shipping Rust (0.98 to 1.28). Peak output capacities
were 2048, 2048 and 2422 bytes respectively. Rust repeat ratio was 0.98.
See baseline-335a.json. This measures whole string production, including
extra zeroing and validation at the K boundary. No allocation or CPU
attribution follows from it. The absolute call time is small relative
to a compiler process. Integrated timing remains open.

[inferred] Full preflight works well for fixed fragments. Keep the
explicit cursor for the next variable-sized writer. No panel permitted
by this lane. Astra 6.3, Fable and Neon seats remain open.

## Registration and routes

[observed] The 91 Rust cases include the overlapping appauth and sample
routes, eight pump states, separate and inline registries and seeded
key sets. The provisional Rust driver used the unchanged bodies in
isolation. Three native arms and Wasm also passed two refusal checks.
The callback cursor advances monotonically because the caller supplies
the ordered map and set. The route writer accepts the protocol_routes
domain, where control characters are excluded. Byte frames borrow UTF-8
validated by base 006 and modules/schema. The scalar cursor preflight
uses no output storage. Both passes traverse the same ordered inputs.
No speed claim for these writers. An initial fault reversing the scheme
cursor guard hung in native test. See lane BLOCKERS.md.

## Typed provider declarations

[observed] The in-crate harvest emitted 140 vectors. They passed all
native arms, together with two misuse cases. The linked library
passed eight native_views tests and both active native_views integration
tests. K owns the schema traversal, byte conversion plan, declarations,
dispatch and rollback of empty record layouts. It borrows a projection
of the schema owner's typed row format. See vendor/modules/schema for
the copied Pascal spelling, Swift type, reachability and row readers.
vendor/base contains snapshot 006. The provider loader still owns the
validated schema. The adapter pads unused fields and cannot accept
untrusted schemas. Keep that invariant at the boundary.

[observed] The first mutation sample missed two list closers on byte
layouts. Added a nested named payload to the Rust fixture probe.
The scalar frame reader had one unreachable final comparison. Both
callers establish start <= length and ms_text never returns a position
past length. Removed the comparison. A seed that prevents invalid
frame rejection timed out. No correctness credit from timeout alone.

[inferred] K's explicit stack costs code but makes rollback visible.
The geometric stage starts at 1024 bytes and repeats generation on
capacity misses. This adds a copy and can double peak storage compared
with the final string. No integrated measurement isolates the cost.
Try reserving from a measured high-water mark before proposing syntax.

## Provider and SDK jobs

[observed] The in-crate recorder now has 234 examples. With six
private tests, 240 passed on optimized native, sanitizer and Pilot.
The reference generates the compile argument list, provider output,
registration suffix and manifest from verbatim regions of the pinned
functions in extra private helpers. The original tests stay unedited.
The directory job consumes an append-only completion log, with private
state rebuilt on each resume. It owns recursion, confinement, symlink
policy, first error and output order. One pending effect at a time
allows a synchronous caller to discard the entire job on cancellation.
The host owns the log and retains all path bytes until publication.
There is no concurrency or interleaved cancellation claim.

[inferred] The log is simple to audit but expensive for a large
directory. Replaying the prefix repeats state construction. Replacing
it with resumable arenas would require an agreed lifetime across the
host calls. The SDK path store similarly copies the ordered prefix and
suffix per insertion. Measurements for these owners remain open.

[observed] The first mutation sample accepted dropping the argument
boundary before a trailing -I, missing a separator on an empty path
and skipping the short compile frame check. Added the boundary inputs,
including a source path matching the output directory. New host vectors
also exercise repeated separators, a terminal dot and a sibling whose
name shares a prefix. The local path component comparator and argv
encoder cover behavior supplied by std::path and Vec in Rust.

## Linked ownership check

[observed] The installed overlay preserved four entire Rust test
files and the four embedded test modules. The harness hashes each
and tests for selected obsolete bodies and forwarders. This is a
source check, separate from execution. Only the five original
constants are materialized from K before the Rust compile. Other
calls cross the generated ABI at runtime. Individual probes cover
the empty output path, absent final argument, current directory,
non-UTF-8 names and the first duplicate in a folded SDK map.
The SwiftPM test compiled transitive local dependencies, ran two
providers and retired both mounts. The dispatcher cancellation case
passed. The device-product case initially returned exit 101 before
symbol inspection because its catalogue was absent. See device-initial.json.

[observed] The six-group native join built with compiler 335a4d45.
The join included 224 sources, with 8,177 approvals and 4,838 residual
sites. The isolated production library has 1,175 approvals and 723
residual sites. Both checks used release mode. A proof site count
does not establish that an arbitrary byte slice is a valid Plan,
ModuleSchema or trusted callback list.

[inferred] Keeping the schema projection private avoids another copy
of unused declarations. The projection and the registry are still
serialized per call. The largest remaining ownership issue is the
lifetime of a provider list across compilation, signing and cleanup.
The five entry points named by the lead are useful at different
granularities. The local and signing calls do not own a whole build.
No integrated parity result or language change follows.

## Faults

[observed] All 25 deliberate changes failed a named native test.
The additional seed-1024 kmutate sample spanned all 15 implementation
files. It refused 60 of 63 seeded changes. One survivor changes a
comparison against 2³¹ − 1. The stage takes only powers of two. See
mutation-survivors.tsv. Removing the arena push and removing the
malformed-field progress check each timed out after 100 seconds. Neither
timeout earns a refusal. The earlier 80-second call-writer timeout
failed a test on retry with the larger nested-layout corpus. The final
sample, including elapsed seconds, is in oracle/mutations.tsv. It is
a sample, not exhaustive boundary evidence.

The sample used five seeds per file for hooks, registry and routes,
four each elsewhere, all on compiler 335a4d45. Checks were run as
the corpus grew. To repeat, use LIMIT=5 with oracle/sweep.sh for
those three names, then the default for the remaining non-vendor
basenames from order. The sample and the hand-seeded checks share
the committed replay generator. They are not independent oracles.

## Framework admission

[observed] The image oracle extracts pinned Rust expressions for
the target, runtime path, install name, dependency scan and first
missing dependency. It compiles those expressions with rustc and
compares 41 rows before the linked test. The first replay passed
278 of 281 tests. Empty and short tool output and the bare iOS
target trapped on out-of-range prefix comparisons. Checking byte
lengths first fixed all three. The subsequent replay passed 281
tests on all three arms. The dependency filter retains non-system
paths in tool order including duplicates. The stage check visits
all selected install names before publishing a missing requirement.
Rust still invokes the tools, validates plist and load commands,
stages the bundle and drives signing.

## Source budget

[observed] The earlier linked library ran the tool's wider unit suite.
The outer harness reported 423 passes, one failure and 43 ignored.
The lead's PID 1 exclusion removes one case. Two embedded build
fixtures each ran a separate one-test executable. Counting every
summary would overstate the library passes by two. The checker now
uses the outer summary for a single binary. See tool-initial.json.

Both the Rust reference test executable and the linked executable
failed the same unchanged assertion at ratchets_tests.rs:119. The
reported Swift count is 23,066 and the ceiling is 23,000. The direct
comparison uses the Cargo test executables from harvest.log and
library.log. The reference has added private probes with the original
production bodies. The linked copy replaces the selected bodies.
See ratchet-reference.json and ratchet-linked.json. No Swift count
or budget edit belongs to this lane. This blocks rung 3.

## Host interface copies

[observed] The original host command compares all three public Swift
interfaces before launching the compiler. The new job owns the file
order, source bytes, equality check, truncation decision, byte offsets,
retries and first failure. The host owns one File slot. It returns raw
results and errno, closes on request and drops any remaining File on
unwind. Opening a missing destination causes a write. A source failure
closes an opened file before reporting the original error.

[observed] Eleven traces lower the original filesystem calls to
completions. Source and destination short reads, interrupted reads and
writes, unequal lengths, differing bytes, empty files and a failed
write are covered. The first 291-test replay failed the write failure
case. Its trace had incorrectly modeled a missing destination as a
successful read in that case. Fixed the lowering and added the separate
read failure case. Thirty-six compiler probes use the original Swift and
Clang flag bodies with tool help supplied by a double. Those inputs plus
one private test bring the three-arm replay to 329.

[inferred] Rebuilding the stage from the log avoids a live arena crossing
the ABI and makes the retry position explicit. It repeats parsing and
copying for each read and write. The effect log, source, destination
chunks and host write window can coexist. No throughput or peak memory
comparison for this stage is implied by the pump baseline. The compiler
rejected as_slice on an edit parameter. Keeping the loop beside its
local arena removed that borrow.

## Mutation follow-up

[observed] The three later implementation files brought the sample
to 75 changes across 18 files. The original runs rejected 69,
timed out twice and accepted four. The returned booleans in the image
and compiler-argument writers are discarded, so changing them cannot
affect either output. This leaves three equivalent cases including
the stage-capacity comparison. The remaining survivor at interfaces.lsrk
line 33 made the completion reader accept a truncated event. Its caller
still returned an error for the tested initial state. A new direct
test checks that the reader refuses and keeps its cursor. Two full
sample retries hit baseline timeouts at 100 and 340 seconds before
seeding. For the direct comparison, append test_at_interface_bounds
from oracle/loans.lsrk to the production join and run laser test
with --json. Replace the false return on that line with true and
repeat. All three arms passed the original and refused the fault.
See oracle/short-log.json. The sample preserves the earlier survivor.

## Byte-preserving imports

[observed] The first host adapter serialized the displayed output
directory. That loses the distinction between byte ff and the replacement
character. The original compares an argument string to the original Path.
Use a byte field for the directory and UTF-8 fields for the argument
list. A non-UTF-8 component cannot match a complete argument. K constructs
the HostAPI, Clock.o and ExactHost.o paths before display conversion.
It supplies the Swift and Clang help vectors and SDK import arguments.

[observed] The path recorder runs the pinned cache, SDK, clock and host
functions with successful file and tool replies. The volume rejected
creating an invalid byte path with OS error 92. The recorder exercises
five directories including that path, replacement text, empty text and
a repeated separator. Three native arms passed the 35 new cases and all
329 prior tests. The real interface stage and host tests still require
the filesystem. Hand-seeded changes include the invalid text check.

[inferred] The operation layout can remain private to K. Holding its
serialized output as an opaque byte buffer until registration removes
the per-field Rust allocation and reconstruction. The reference still
uses Operation in the unmodified Rust generator. A call can retain
the buffer across the compiler process without a K borrow crossing
the ABI. No measurement yet isolates that saving.

## Repeated samples and integration

[observed] The staging archive passed 329 native and Wasm checks, 35
hand-seeded changes and the four scoped tool runs (8, 5, 2 and 1).
The active dependent passed 128. The five ignored Swift cases were
run separately. Their ordinary run lists them as ignored. The last
two passes in the tool count include one Rust-only link-map fixture
before connecting the symbols group.

[observed] Resampled reuse, cache and interfaces with seed 1024 and
SWEEP_TIMEOUT=240. The Swift cache-flag guard at reuse.lsrk line 17
survived changing false to true on malformed UTF-8. The existing help
test exercised a different guard in the Clang probe. Added byte ff to
the Swift test and repeated the same sample. All twelve current
changes failed, including the interface completion guard on line 33.
The current 75 samples have 71 refusals, two equivalent variants and
two timeouts. The discarded cache writer result in mutation-survivors.tsv
was from the earlier sample. Commit 6128412780 retains that table.

## Fixture scope

[observed] The two additional probes call create, cold_route, document
and verify_document directly from the original fixture file. Each
probe reads both providers through the schema owner and asks K to
emit the provider surface. The entry provider produces calls and views
and a sample scheme. The document provider has a view alone. Both SDKs
produced FolioKit, then the linked graph staged and signed it. Each
probe linked a minimal executable with the emitted flags and ad hoc
signed the containing bundle. The original verifier checked the two
signatures, the framework executable and the absence of Modules. The
linked library passed ten cases including these two. The probes
make no assertions about displayed content, app startup or gestures.
The fixture stays partial while real launch scenarios are unavailable.

## Lead graph on 549c1a092f

[observed] Release and Lean accepted 267 sources across controls,
diagnostics, symbols, selection, seeds and packages. The total was
9,581 approved sites and 5,761 residual sites. The integration test
uses the symbols and packages pair, including the shared types file.
Its counts are 1,843 and 1,093, respectively. In isolation packages
has 1,301 approvals and 798 residual sites. In the full join the
compiler rejected duplicate plan and TOML declarations. See the
328-source build transcript in joined-failure.json. The subset build
does not qualify the full graph.

## Expanded check

[observed] The default run regenerated 357 Rust answers and passed
those plus seven private cases on optimized native, ASan with UBSan,
Pilot and Wasm. The Wasm test module had 5,878 approved checks and
865 residual checks. Each of 38 deliberate faults failed a named
test. The source audit found all eight original test modules or files
unchanged and checked 27 forwarding names. The unmodified tool cases
passed in groups of eight, five, two and one, alongside the two extra
fixture probes. The active dependent ran 128 tests, with 77 ignored.
The live symbol test now uses the K ledger. See evidence.json.

[observed] npm run check exceeded its total minute on three attempts.
The last run passed all seven budget categories, then the caps tests
timed out. Running its remaining commands separately passed all 22
caps tests, issue format and ref-check (328 LLP documents, 2,233
references in 54,229 files). The combined gate remains a failure.

## Outer suite after linking symbols

[observed] The wider tool library rerun reported 425 passes, one
failure, 43 ignored and one filtered. The two extra passes are the
fixture probes. The same 423 original cases passed. The scoped suite
and this outer run overlap, so do not add the counts. The unmodified
reference bodies and the new archive both returned 101 for the exact
Swift ceiling assertion. See tool-evidence.json, ratchet-reference.json
and ratchet-linked.json. No threshold or unowned source changed.

## AppKit product checks

[observed] The first additional ignored AppKit run passed the cold
protocol launch. The PDF view test obtained “stale” instead of “visible”
at ibex.rs:440 after the original framework verifier had succeeded.
Two TypeScript applications could not reach their builds because the
private HOME lacked bin/esbuild. See appkit-initial.json. To distinguish
test environment problems from regressions, rerun with the existing
versioned tools via EXACT_TS_TOOLS_DIR and compare with an isolated
copy of the same Rust pin. The stock harness checks that every Rust
source in apple/tool and host/macos matches the pin before invoking
Cargo on the selected tests.

## Shared reader and device catalogue

[observed] The merge at 3dfd1fda9d removed the plan collisions.
The full graph still failed, now with missing base_toml, base_toml_get
and base_toml_sorted. The two TOML readers became identical. The join
renames the first and removes the second by digest. With a byte
equality check followed by disabling scoped_toml in the scratch
Python process only, the 353-source graph passed native and Wasm
with 13,753 approvals and 7,732 residual sites. All five Wasm smoke
calls passed. The unchanged six-group subset built 267 sources with
9,596 approvals and 5,754 residual sites. See NOTES.md for the fix.
The previous 328-source failure remains in joined-failure.json.

[observed] The device publisher refused its first commit with “the
archive source list changed” after the probe and adapter were updated
during compilation. On a fixed tree it restored all 50 archives
and verified the publication. The ordinary Cargo launcher and the
Python direct launcher still asked for catalogue fc1250d7, while the
publisher verified 1b570b3f. Running the same test binary immediately
after prebuild in its shell proceeded to product compilation. No
stamp or product verification was modified.

[observed] A retry with EXACT_TS_TOOLS_DIR pointing to the pre-existing
esbuild 0.28.2 and tsc 7.0.2 directory passed the cold protocol launch,
the provider edit and retest, and the release list worker. The PDF
application again wrote “stale”. The verifier had already checked
the nested and enclosing signatures. The UI result is a separate
assertion about the selected page and removal of its superview.
See appkit-evidence.json. This run used the 335a4d45 archive.

## Device products

[observed] The original control_readers_link_by_use passed in
1,261.39 seconds using the 335a4d45 linked build. That run inspected
the release link maps of all nine products, including the four input
controls. See device-published-test.json for the exact result and
per-product hashes. The earlier exact-name test checks a longer
symbol with a matching prefix. Both cases call the symbols group's
K ledger at run time. Keep native_input_links at rung 1 because
these product executions use the native archive only. Their success
does not exercise any of the nine simulator UI cases.

[inferred] The shell environment matters to catalogue selection.
Use oracle/device.sh to keep the publisher and test in the same
shell. The two failed launchers and their original catalogue
diagnostics remain in device-evidence.json and
device-direct-evidence.json. The precise input responsible for
the change of key remains unidentified.

## Compiler update 7

[observed] The new test runner reports a complete entry and a name
per test. On 3214567e the standalone replay and the replay inside
the full check each passed all 364 tests on the three native arms.
The Wasm runtime passed 364. All 38 hand-seeded faults yielded an
exit of 1 with at least one named failure. A file-level error or
an invalidated entry would have stopped the check. The change in
compiler and result parsing left the K sources and vector corpus
unchanged. The sample in oracle/mutations.tsv remains the earlier
one. Keep the new named failures separate from the sample counts.

[observed] The fourth repository gate ended at 60.14 seconds.
Seven budget categories passed. Its three later commands timed out.
The separate runs all succeeded, including 22 caps cases, issue
format and 2,288 references in 337 LLP documents. See gate.json.

[observed] The same Swift ceiling check failed on the rebuilt Rust
probe and linked binaries, each with exit 101 and the same 23,066
lines against the 23,000 ceiling. The wider tool count above is
from 335a4d45. Only the failing assertion was repeated separately
on 3214567e.

[observed] Repeating the pump benchmark with compiler 3214567e in a
private target gave a K/Rust median of 2.39 against reserved Rust
(95% bootstrap interval 2.09 to 2.86) and 1.10 against shipping Rust
(0.78 to 1.19). The Rust repeat was 0.99 (0.90 to 1.41). All arms
emitted 16,125,000 bytes per sample. Peak capacities stayed at 2,048
bytes for K and reserved Rust, 2,422 bytes for shipping. See
baseline.json for the 17 paired samples. This shared machine had
concurrent builds. These measurements leave a clear reserved Rust
gap and an unresolved shipping comparison. They measure neither
integrated cost nor process memory. Retain Rust.

## Isolated control and integration result

[observed] The isolated Rust run passed the same three additional
AppKit cases and failed the PDF view assertion at the same line
with “stale” instead of “visible”. See stock-evidence.json. The
tool and host Rust sources matched the pinned tree. The host test
source digest is in that file. Each run used a separate Cargo target
with the same existing TypeScript tools. Both exited 101.

[inferred] The failure reproduces without the K adapter. The
observation does not identify the cause or settle app parity. Keep
the UI assertion and the original Swift budget in place.

[observed] The 3214567e scoped check completed with 146 linked
passes. Lean approvals and residual sites were 1,303 and 796 for
packages, 1,845 and 1,091 with symbols, 5,880 and 863 for the Wasm
test module. Each gained two approvals with identical source and
vector digests. The 335a4d45 evidence remains alongside the new
results for the additional product runs.

[inferred] The next useful comparison requires the shared build
owner and the live plan and schema handoffs described in NOTES.md
and ../NEEDS.md. Keep the five source rows partial until K owns
the remaining state, effects and failure paths. The two incomplete
test rows require isolated simulator access. No crate-wide rung 3
or adoption claim follows from the scoped tests.

## STEER, provider ownership

[observed] Before changing the implementation I repeated the whole
default check at 3214567e. All 364 replays passed on each arm,
38 faults were refused and 146 linked tests passed. See
steer-baseline.json. Compiler update 7 was already active.

[observed] The new arena stores the offsets for each admitted
AtPackagesProvider. Name collisions use the first owner, with the
same error the Rust BTreeMap produced. K constructs target directories,
ordered source paths, imports, glue paths and link arguments. The host
performs writes and presents byte loans to the chosen compiler. The
Rust tests still read bindings via an observation-only test projection.
The old production Provider vector and duplicate map are gone.

[observed] Seed 1024 generated one million comparisons against the
pinned Swift target and compile loops. The first four-fault sample
accepted an omitted refusal for an incomplete bindings field.
Truncating each prefix of the row and its store then caught that
fault. All four refused on the repeat. See oracle/providers-initial.tsv
and oracle/providers.tsv. These sweeps use 3214567e. The unaffected
18-file sample remains on 335a4d45. A test-only prefix check
postdates the first 409-case run.

[inferred] Reconstructing a typed arena from the opaque store can
rescan older providers per claim. Command and binding bytes also
cross the boundary again. This trades extra memory traffic for a
single K owner without a persistent foreign pointer. The pump
benchmark says nothing about the cost of this operation.

## Native view scenarios

[observed] The first instrumented run found 33 successful ABI
returns by name and no calls to at_packages_local_views or
at_packages_pump. Even 146 passing linked tests missed this.
See provider-audit-failure.txt. The checker retained both obligations.

[observed] The new plan recorder ran first with the pinned Rust
bodies, then with the K adapter. It used the original panel, map,
plain-map, clipping and sizing setup expressions, Shop, and three
fixture apps on each platform. For all twelve plans the flags,
purposes, schemes, legacy paths, registration, route text and
pump bytes matched. Both signed document probes also passed.
See fixture-inputs.json. The original integration test file remains
unchanged. A plan comparison does not exercise a simulator or prove
that an app rendered correctly.

### Fixture helper row

[observed] All four functions in tests/native_views/fixture.rs
have now run on both platforms. create, document and cold_route
produced six original contracts, each compiled and passed through
the Rust and linked plan selectors. verify_document accepted both
signed probe products with the framework staged by the linked
build. This test helper file has no test functions of its own.
Its inputs are replayed. The separate caller owns each launch
assertion, including the unresolved AppKit PDF result. The probe
bundles use minimal executables.

## Discovery and admission

[observed] Native view discovery now asks K for the raw
modules/apple path. The admission job requests the iOS resolver,
consumes its typed success projection or forwards its exact error,
and selects the first refusal. local.rs owns the resolver itself.
The native_views.rs adapter performs filesystem requests and
translates the returned resolver request into the sibling call.

[observed] One million generated admissions and root paths matched
the original Rust expressions. The independent discovery run
compared another million generated trees and error traces against
the unmodified walk and discovery bodies with path and filesystem
observations supplied by the recorder. Forty-five of those inputs
also run as full trace vectors. The 501-case native and Wasm
replays passed. The initial sample missed a removed tag and length
guard. Tests of short, long, invalid-tag and non-Boolean completions
made all four sampled changes fail. See oracle/native-initial.tsv
and oracle/native.tsv on 3214567e.

## Framework stage

[observed] The adapter no longer holds Framework objects or a dynamic
list of them. K reads the inspected rows into AtPackagesImage storage,
resolves dependencies in order, and issues the copy, version aliases,
cleanup and optional lipo calls. An unresolved dependency emits its
exact terminal error after the earlier admitted work. One million
generated image groups matched the pinned Rust stage statements.
The recorder sees each cleanup directory probe and captures the host
operations. The twelve fixture plans and both signed probes passed.

[observed] The staging sample initially missed truncated version
and malformed dependency fields. An all-prefix test, a short
header that would reparse at zero and a bad dependency payload
made both changes fail. All four mutations refused on 3214567e.
See oracle/staging-initial.tsv and oracle/staging.tsv.

[inferred] Retain partial status. The inspection half still uses
check_tree, mac_framework_alias, lipo and vtool observations, and
serde_json::Value for the plist. The host still executes filesystem
operations and resident::copy_dir. The emitted instruction sequence
requires additional bytes until consumed.

## Compiler dispatch and staged interface ownership

[observed] K selects the ordered operations for flag discovery,
SDK creation, clock compilation, public interface copies, host
command construction and host compilation. The first host effect
error exits the sequence. An import rewrite returns to K before
the cache probe decision. The Rust shim supplies std::fs,
xcrun, run_swift and the configured swift_module_cache root. It
holds the open file only until the K close request.

[observed] Five million generated invocations compared the control
sequence and the arguments with the pinned reuse functions. Each of
the five entry operations ran one million times. The recorder
supplied successful file effects and instrumented the import rewrite
and the SDK argument publication. The earlier interface vectors
exercise failed and interrupted operations. Three compiler_job
mutants failed. The remaining one changed a parameter ignored at
phase zero. See mutation-survivors.tsv and oracle/compiler_job.tsv.

[observed] All five original Swift tests passed through the updated
compiler jobs on 3214567e. See swift-steer.json. The successful traces
check ordering and arguments. They cannot measure the cost of a Swift
build. No K syntax or lifetime change was needed.

## SDK publication and SwiftPM

[observed] K now names all three SDK collections with one record of
offsets. A graph insertion returns a successor after validating the
name and the insertion position. The caller consumes the success
byte before replacing the prior graph. The duplicate diagnostic
uses the spelling of the incoming stem and both display paths. The
adapter holds one opaque buffer between requests. Another operation
chooses lock actions and writes SwiftPM arguments, search roots,
archive and directory names and ordered resource destination pairs.

[observed] One million store requests and one million command or
path requests matched the Rust reference. The reference extracts
unique, SwiftPM argv, destination, archive and search statements
from sdk.rs. It records lock effects and uses literal path examples
for constant subpaths. See oracle/ownership.py and oracle/sdk_jobs.rs.
The first sample accepted changing required==0 to false. The original
examples never selected the invalid UTF-8 stem. Extending the replay
to those input indices caught it. See oracle/sdk_store-initial.tsv.

## Cost of building the SDK graph

[observed] The section benchmark builds the three collections in
interleaved order with unique paths. The same shipping Rust unique
function and Graph layout perform the equivalent inserts. Both
implementations receive borrowed paths. K uses the real adapter
without return tracing. Check all three resulting path sequences
before measuring. Each size uses two warmups and 17 rotated batches,
with 12,000 inserts per batch. Intervals resample paired median ratios
4,000 times. See sdk-baseline.json.

| Inputs | K / Rust time (95% interval) | Retained heap K / Rust | Peak heap K / Rust |
| ---: | ---: | ---: | ---: |
| 3 | 2.92 (2.90–2.96) | 128 / 1,754 | 473 / 1,754 |
| 12 | 5.95 (5.84–6.22) | 476 / 2,120 | 1,865 / 2,120 |
| 48 | 7.92 (7.82–14.09) | 1,868 / 7,136 | 7,433 / 7,136 |

Heap measurements count requested bytes via the Rust allocator in
a separate executable. They exclude the borrowed inputs, allocator
overhead, any private Laser runtime allocations and the inline graph
(24 bytes for the K buffer handle and 72 for Rust). Timings include
dropping the graph. All Rust repeat median ratios round to 1.00.
The 48-input upper bound is particularly noisy on the shared machine.

[inferred] The current adapter copies the previous store to frame
the input, sizes and fills the successor, then copies the payload
again. A job that accepts a batch of paths could amortize the ABI
crossings. Profile those copies against folded-stem search in the
integrated build before changing the representation. Retain Rust.
The section result leaves end-to-end time and peak memory open.

[observed] The final SDK sweeps refused eight out of eight changes.
Across the six new files 23 of 24 changes failed. The phase-zero
cache argument is the sole equivalent change. The file list, compiler
pins, source hashes and counts appear in oracle/steer-mutations.json.
The initial samples remain separate. The archived 75 attempts on the
unchanged 18 files retain their earlier compiler pin and two timeouts.
The 389-source join also passed with the lead's reader fix, including
the five Wasm smoke calls. See joined-steer.json.

## Verification before the independent audit on 3214567e

[observed] The full check passed 730 cases per target, 49 deliberate
faults and 147 linked tests including 128 active exact-macos tests.
The 12 fixture outputs match the Rust recorder. The 36 required
ABI names all returned successfully. The body checks rejected 46
skipped calls and nine original source replacements. See evidence.json.
The standalone gate components all passed after the timed gate failed.

[inferred] The request protocols and typed offsets remove Rust maps
without requiring a new language feature. The first audit missed two
calls until the comparison exercised the original plan inputs. Keep
both the runtime observations and body checks. Five sources and three
test files have finished their current verification. Four files still
need the shared jobs or simulator owner in REPORT.md. The measured
regression and missing integrated costs preclude adoption.

## Independent audit on 3214567e

### Directory traversal and file copies

The old driver asked K to review the entire history after each system
call. Repeated duplicate searches and sorted insertions amplified that
work. The audit measured 65,414 ms for 1,000 sources and 1,415,263 ms
for 3,000. The new nine-word request holds the generation, completion
number and next effect. Directory lookup uses open addressing, compares
collisions against the original bytes and rehashes at half capacity.
K merges runs by borrowing two paths and advancing 64-bit indices.
The host moves path handles between two vectors. For n files the merge
makes O(n log n) comparisons. Path length, hash collisions, directory
depth and host filesystem caching still affect cost.

[The real volume test](oracle/scale.rs) reverses file creation order,
compares both answers, then alternates the first implementation in
each pair. The clock covers the function through result creation.
Comparison and destruction follow the timed interval. Each interface
size applies to all three source files. Trials time the equal-file
case. The untimed controls also create and replace the files and check
published bytes. Deep discovery uses 120 nested directories plus
96 siblings. Temporary trees, aliases and iterator creation are local
to the test. The pinned Rust functions are extracted from source and
compiled with rustc -O. K uses the real adapter and release library.

The times below are independent column medians. Ratios are medians
of paired K/Rust times. Intervals are empirical 2.5% and 97.5%
quantiles from 4,000 bootstrap resamples with seed 1024. Short series
on this shared machine cannot establish parity. Bytes are retained
and peak live Rust allocator requests above the pre-call baseline.
A separate metered executable uses the same generated source. This
excludes private K runtime allocations, the stack, input trees and
OS caches. These numbers do not measure whole-process resident memory.

| Workload | Size | Pairs | K ms | Rust ms | K/Rust (95%) | K retained / peak B | Rust retained / peak B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| discovery | 200 | 9 | 10.564 | 86.290 | 0.18× (0.10–0.93) | 29,344 / 41,221 | 29,344 / 40,992 |
| discovery | 1,000 | 9 | 70.454 | 86.777 | 0.75× (0.45–1.11) | 140,576 / 183,173 | 140,576 / 182,944 |
| discovery | 3,000 | 9 | 146.245 | 177.516 | 0.85× (0.74–1.09) | 446,304 / 611,781 | 446,304 / 611,552 |
| entries | 200 | 9 | 1.712 | 1.608 | 1.19× (0.77–2.06) | 29,344 / 40,910 | 45,744 / 50,544 |
| entries | 1,000 | 9 | 7.529 | 74.096 | 0.42× (0.09–1.02) | 140,576 / 182,862 | 222,576 / 246,576 |
| entries | 3,000 | 9 | 99.661 | 188.277 | 0.55× (0.40–0.93) | 446,304 / 611,470 | 692,304 / 764,304 |
| deep | 1 | 3 | 612.224 | 552.346 | 1.14× (0.91–1.75) | 443 / 76,778 | 443 / 180,777 |
| interfaces | 0 | 5 | 0.117 | 0.103 | 1.29× (0.62–1.33) | 0 / 33,175 | 0 / 645 |
| interfaces | 16,383 | 5 | 0.129 | 0.105 | 1.23× (1.17–2.48) | 0 / 49,558 | 0 / 33,156 |
| interfaces | 16,384 | 5 | 0.321 | 0.300 | 1.11× (0.94–50.40) | 0 / 49,559 | 0 / 33,158 |
| interfaces | 16,385 | 5 | 0.149 | 0.129 | 1.16× (1.03–1.53) | 0 / 82,048 | 0 / 33,160 |
| interfaces | 1,048,576 | 5 | 1.496 | 0.758 | 1.92× (1.47–2.26) | 0 / 1,605,760 | 0 / 2,097,542 |
| interfaces | 4,194,304 | 5 | 5.067 | 2.563 | 2.01× (1.30–2.30) | 0 / 6,324,352 | 0 / 8,388,998 |

The smaller request removes the repeated-log cost. The interface
job retains one source buffer through publication and caps individual
host-to-K transfers at 32 KiB for comparisons. Tests cross 2^32 with
synthetic offsets. The two independently timed runs are preserved in
[scale-first.json](scale-first.json) and [evidence.json](evidence.json).
Do not combine these timings as if machine load had been constant.

### View declarations and the cost of lending names

The shared plan owns its strings. K receives ID, declaration names and
ordered pairs of package and requested tag. It compares tag components
in place. This avoids creating a formatted String for each candidate.
A short ID trapped before the first successful replay. The explicit
length guard on the prefix now covers that input. The check compares
one million plans with the original Rust filter and local::view_tag.
The linked provider still calls the shared loader and access checker.

The timing comparison includes the installed framing and bridge code
for K and the original Rust filter over identical borrowed objects.
A hit requests all n declarations in order. A miss appends one absent
tag. Each of 17 batches alternates order and consumes all returned
errors. The recorded time is the median per call in microseconds.
The allocator measurement uses a separate executable. Rust and K both
scan the declaration list for each requested view. Matching the prefix
only once avoids repeated formatting, but loan creation and transfer
remain part of the K cost.

| Case | n | K µs | Rust µs | K/Rust (95%) | K retained / peak B | Rust retained / peak B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| match | 1 | 0.460 | 0.070 | 5.62× (5.03–7.70) | 0 / 166 | 0 / 54 |
| match | 12 | 3.150 | 5.068 | 0.62× (0.60–0.78) | 0 / 1,796 | 0 / 54 |
| match | 48 | 13.283 | 86.795 | 0.17× (0.12–0.22) | 0 / 6,500 | 0 / 54 |
| miss | 1 | 1.026 | 0.208 | 4.57× (3.88–4.97) | 45 / 316 | 68 / 102 |
| miss | 12 | 6.029 | 5.930 | 1.01× (0.99–1.09) | 45 / 1,796 | 68 / 102 |
| miss | 48 | 25.418 | 84.273 | 0.31× (0.21–0.32) | 45 / 6,500 | 68 / 102 |

The [cost data](costs.json) and [SDK samples](sdk-baseline.json)
identify the linked source digest. The SDK store is still expensive.
Its paired K/Rust estimates at 3, 12 and 48 inputs respectively were
2.85× (2.61–3.17), 5.69× (5.31–7.10), 9.16× (7.64–9.55). A future integrated
pass should profile the cost of publishing a new byte store on every
insert and of framing the plan on each provider check. Compare the
whole package build with the shipping tool before considering adoption.

### Language and verification observations

Wide effect cursors and borrowed mutable arrays are sufficient for
the streaming walk. A short slice is still a hazard at eq_at. The
requested-view test with one byte trapped when comparing a six-byte
prefix. Keep the guard next to each use. A checked prefix predicate
would avoid duplicating the length comparison. There was no need for
a new declaration layout. The remaining Rust boundary is the live
plan, schema and resident file services and the process launching them.
The lane rules exclude additional agents or a review panel here.

## Published package loans on 3214567e

These measurements use a shared arm64 host. Time ratios are medians
of paired times with 95% percentile bootstrap intervals, 4,000 draws
at seed 1024. A ratio below one favors K. Concurrent work and the
widths of the intervals limit performance claims. The meter runs in
a separate executable. Its peak counts additional requested bytes
through the Rust allocator, including the adapter. It excludes K's
private native allocations, allocator overhead and process RSS.

| Workload | K / Rust time (95% interval) | K peak bytes | Rust peak bytes |
| --- | ---: | ---: | ---: |
| Swift files 200 | 1.47× (0.60–2.76) | 109,500 | 40,992 |
| Swift files 1000 | 0.73× (0.45–1.36) | 413,240 | 182,944 |
| Swift files 3000 | 0.62× (0.58–0.94) | 904,856 | 611,552 |
| SDK entries 200 | 1.28× (0.18–10.59) | 109,189 | 50,544 |
| SDK entries 1000 | 1.10× (0.33–4.57) | 412,929 | 246,576 |
| SDK entries 3000 | 0.97× (0.35–1.39) | 904,545 | 764,304 |
| Deep walk 1 | 0.99× (0.32–6.19) | 76,802 | 180,777 |
| Interface bytes 16384 | 0.62× (0.31–1.64) | 49,559 | 33,158 |
| Interface bytes 4194304 | 2.05× (1.69–2.59) | 6,324,352 | 8,388,998 |
| Map providers 1 | 5.52× (5.22–6.19) | 1,519 | 2,015 |
| Map providers 12 | 5.21× (5.02–5.67) | 12,730 | 13,226 |
| Map providers 48 | 7.19× (6.54–8.04) | 47,856 | 48,352 |
| SDK inserts 3 | 5.97× (5.81–6.59) | 473 | 1,754 |
| SDK inserts 12 | 11.24× (10.82–11.86) | 1,865 | 2,120 |
| SDK inserts 48 | 17.89× (16.24–20.50) | 7,433 | 7,136 |
| View match 1 | 5.35× (5.13–5.90) | 166 | 54 |
| View match 48 | 0.20× (0.18–0.21) | 6,500 | 54 |
| View miss 1 | 4.75× (3.63–5.91) | 316 | 102 |
| View miss 48 | 0.32× (0.29–0.36) | 6,500 | 102 |

The [walk pairs](evidence.json) include filesystem work and the K
path page index. The [SDK build](sdk-baseline.json) includes all
insertions, checks three ordered maps and compares with shipping
Rust and a repeated Rust run. The [view and memory probes](costs.json)
use the installed framing code. The [pump](baseline.json) took
2.50× (2.37–2.62) against reserved Rust and 1.09× (1.03–1.16) against
shipping Rust. These are separate workloads.

The [package snapshot](map-baseline.json) starts from the same
owned grants and routes, with repeated purpose keys and overlapping
schemes. Both arms include input cloning and destruction. The Rust
arm uses the two original extend calls and retain predicate. K includes
the installed adapter's encoding, measured write, second call and
decoding. The harness compares the complete result before the 17
alternating timing pairs. Each batch executes 12,000 divided by the
provider count snapshots. This isolates publication. It does not
exercise contract resolution or Xcode. Run python3 -B oracle/map_bench.py
on the same target after the linked check.

Retain shipping Rust. Rebuilding framed maps copies previous data
and K reconstructs ordered rows on both output passes. Profile those
copies in the integrated job before considering an alternative
representation. A useful language change to evaluate is a read-only
reborrow of an editable record slice. The SDK reader currently returns
to a fixed-array owner to produce a compatible view. Arena-backed
source IDs would also benefit from typed slice loans. Both operations
must prevent writes or growth through aliases while the loan is live.
The brief excludes external review in this lane.
