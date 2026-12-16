# Apple tool port study

## First slice

The two Format 7 event predicates need only the discriminant column of
a validated Plan. The Rust example links the untouched tool and includes
its private gesture module by path. It compiles both sources from
pan_tests.rs, checks the captured input projection through the public
library, walks EventKind::ALL and varies handler order and length with
a fixed seed. The 219 cases matched on all three arms. Changing Pan
to Select failed both original fixtures. Lean approved two sites. These
checks say nothing about the second pan test's style refusal or the
simulator tests.

## Baseline rule

Measure the pure predicate over all 92 EventKind values in declaration
order, repeated in memory. Compare an optimized Rust body and the
generated optimized K ABI in one process on this machine. Record paired
samples in alternating order, median elapsed time, quartiles of paired
change and a second Rust call as noise control. Check the same accepted
count for every arm. Record heap calls and requested bytes during the
loop. Exclude compilation and fixture construction. This measures a
call boundary on a shared machine and cannot establish shipping parity.

On the first slice the 21 post-warmup pairs in [pairs.csv](oracle/pairs.csv)
gave medians of 1,322,750 ns for Rust and 1,469,542 ns for K per 920,000
calls. The median paired cost increased by 11.03% (middle half +10.32%
to +12.73%). The repeated Rust control changed by −0.10% at the median.
Both loops recorded zero calls and bytes in the Rust allocator. The
predicate uses scalar temporaries only. Host counters cannot see C heap
calls. The K path includes status checks and FFI. The Rust example uses
opt-level 3 on the comparison crate, including the body by path. Other
dependencies use the development profile. This is a microbenchmark.

## Controls and gestures

The second slice moves the entire header, editor choice, conditional
select delivery, date helpers and policy pan into K literals and writers.
These are source fragments. Rendering one neither runs UIKit nor decides
which controls an application needs. Those decisions belong to other
groups. The append window belongs to the caller. K computes the complete
end offset using i64 before writing. A negative return gives the required
end with the whole window unchanged. Empty output at zero returns zero.
A successful retry publishes the exact end, preserving the prefix and
the unused suffix. The four pieces are bounded internal literals.
The imported cursor uses a two-word local array. The emitters use no
heap, file, process or clock. A Rust String remains the caller's storage
in the integration harness.

The native and Wasm graphs import AtEmission from the single types file.
The cursor and fields are unchanged from base snapshot 005. The direct
K caller reads the vendored plan's typed handler rows, both lent and
materialized. Its five original files are unchanged. The row reader and
types are private, so this consumer joins those files in scratch, then
imports the public gesture predicate. The three controls fragments form
one public ABI module. No local replacement for another crate is needed.
The updated compiler accepted a record parameter in a separate module
and the multi-file Wasm build. The first cross-module plan build failed
the caller's no_alloc certificate. Declaring the same requirement on
the scalar predicate let both certificates check.

## Differential evidence

The [vectors](oracle/vectors.jsonl) comprise 92 individual events, 127
handler lists, one header, both policy pan variants, both editor classes
and the complete 16-row Boolean table for the two delivery paths,
optional date controls and no output. Every writer checks refusal at one
byte short, an exact-fit retry after a two-byte prefix, and a spare
suffix with a canary. The 240 cases agree on the optimized, sanitizer
and Pilot arms and in freestanding Wasm. Another 127 native test cases
read the same event sequences twice, once from wire bytes and once
after materialization by the plan owner.

A seeded differential compares another million valid individual events
and a million handler lists natively. It constructs typed Rust plans and
passes the corresponding bytes to K. It includes empty, singleton,
repeated, late-hit and 256-element lists. Invalid enum representations
are outside the Rust interface. There is no text parser in these files.

The library has 30 approved and 14 residual Lean sites. The graph with
the private plan reader has 950 approved and 59 residual. The Wasm
graph including assertions has 501 approved and 14 residual. These
overlap. Residual sites retain runtime checks. The private plan graph
requires Arena and fails the additional Wasm build with
"unknown type name 'LaserArena'". The native storage tests and the
portable slice tests cover different interfaces.

The complete kmutate sweep tried 88 changes. It refused 87. The one
[equivalent change](mutation-survivors.tsv) enlarges a private two-word
cursor by an unused element. Nine focused changes each failed at least
one assertion, including faults in header text, direct and captured
delivery, choice of editor, date, pan, scan order, a tag and the exact
capacity guard. A compiler failure alone cannot pass these nine checks.

## Adapter and host results

The adapter reruns the original Rust harvest against K. In separate
scratch copies it records calls immediately after generated FFI returns.
The trace counted 92 event and 127 list queries, 4 pan, 4 editor,
32 control and 2 header invocations. Each writer invocation pair sizes
and fills the output. An early return inserted in each entry individually
removed the matching trace and changed the answer. These counts belong
to the harness. The unmodified crate test binaries use clean bindings.

The [integration results](integration.json) are mixed. No row has rung 3.

| Run | Passed | Failed | Ignored | Limit |
| --- | ---: | ---: | ---: | --- |
| Apple tool Swift hook filter | 52 | 0 | 0 | Subset of the library below |
| Apple tool library | 423 | 1 | 43 | One additional test filtered for the signal restriction |
| Apple tool date_picker | 2 | 0 | 0 | Device object symbols and separate Swift test |
| exact-macos, default tests including doctests | 128 | 0 | 77 | Includes 13 library passes and one library ignore |
| exact-session-ios library | 44 | 1 | 38 | Fails while checking a missing captured design |

The full macOS dependent command was also run separately on the same
adapter. The Apple library starts two one-test Cargo fixtures. Only
the final outer result counts. The first log parser included both inner
results, reporting 425. Re-reading the outer result corrected that to
423. On the first broader attempt, a reused Cargo target mixed paths
from two source roots. The resident test refused the duplicate
exact-canvas lockfile packages. With a dedicated target, the same test
passed on the reference and adapter. The remaining assertion at
ratchets_tests.rs line 119 failed on both with the same diagnostic.

    Swift has 23066 lines, ceiling 23000; reduce its source

The skipped test terminating_an_exited_process_is_done_and_a_refused_signal_is_not
calls terminate on PID 1 and an artificial PID. The lane can signal
only its own processes. No expectation or limit was changed.

The initial iOS dependent run reported "fatal: not a git repository"
because the Exact3 export lacks Git metadata. Initializing an empty
local repository in the scratch copy lets git ls-files enumerate
untracked sources. The rerun reached resident_tests.rs line 723.
It expected "captured compiler input design/ink.forma:" plus recovery
guidance. The actual output exposed the scratch path and ended in

    [forma-unreadable] the app's design <path>/design/ink.forma: No such file or directory (os error 2)

The cause of this mismatch has not been isolated. The two controls
files do not implement captured design recovery. No iOS pass is claimed.
The first adapter trace build accidentally redirected the pan fixture
include and reported "couldn't read .../pan_tests.rs". Restricting the
rewrite to the two module paths restored the original fixture.

Both pan contracts reach the K handler scanner. The moving-box case
also asks for product-specific style refusals. The selection adapter
now calls K for the product, drag, reorder, gesture and listener checks.
Both cases passed through that adapter. The second date case invokes
only a Swift executable, leaving its file without a full K replay. The ignored
gestures XCTest needs a simulator and launches external build jobs.
The S2 textarea test manages a simulator and runs production Swift
without invoking the Apple tool. The platform rule leaves those rows
untouched. The rest of the crate belongs to the other writer groups.

## Repeat measurement

On the expanded library, the [21 further pairs](oracle/pairs-expanded.csv)
gave Rust 1,300,583 ns and K 1,497,042 ns per 920,000 calls. The paired
median increase was 15.00% and the middle half was +12.18% to +18.93%.
The Rust control median was −0.36%. The observed host allocator counters
were again zero. The workload excludes plan projection, growing strings,
compilation, SDK calls and host memory. It does not measure application
build performance.

The initial multi-module link with the macOS 27 SDK reported
"unknown architecture" for arm64e.x1-macos in libm.tbd. The check
selects the installed Command Line Tools 26 SDK for Laser test. An
initial archive invocation put a flag where the output filename belongs
and ar reported "illegal option -- -". Supplying the filename immediately
after --static-lib fixed it. Git's whitespace check flags the final blank
line of vendored plan/generated/typed.lsrk. Its bytes are deliberately
unchanged from the plan owner.

## Combined library and record imports

All 97 frozen records can be passed by value between separately compiled
K files. Two sibling consumers check every field and an executable root
calls them on native and Wasm. The compiler needs a concrete ABI entry
at that root. Importing declarations alone did not create an archive
entry. The plan reader also has private functions and storage types.
The native build therefore joins those definitions in scratch and imports
the needed shared records once. The plan and base sources are unchanged.

The combined checker walks the writer manifest in dependency order and
records the paths and source digest in joined.json. The first joined
controls and editor graph passed 1,303 of 1,509 Lean sites. Both adapters
called the same library in a scratch checkout. The filtered Apple tool
library run passed 125 tests, ignored six and filtered 337. The macOS
library run passed 13 and ignored one. A separate harness calls each
selection adapter on the unmodified library's harvested inputs. It logs
successful K returns and independently replaces each of the 12 adapter
calls with a constant. Every such change failed comparison and suppressed
the corresponding K trace. This check does not claim broader Rust test
coverage. Full dependent and Apple tool results above used controls only.

## Downstream consumers

The selection graph now consumes two further existing K implementations.
The upstream kernel/schema control classifier and engine/core-plan/sites
ancestor traversal are vendored byte for byte. The projection helper
selects complete declarations at fixed source boundaries for both builds.
The local scene catalogue mapping in selection/native.lsrk is temporary.
No kind_of_schema or Kind::named body is available in the scene port at
this revision. See the group study for the case and ordinal comparisons.

The 39-source graph adds required-link decisions over borrowed code
units. The exact-plan layout and width rules remain the upstream K
implementation. The current probe observed 106 successful scanner
returns over 82 cases and rejected 35 adapter bypasses across selection.
In the same archive, the original Rust suite passed 125 filtered Apple
tool tests and 13 macOS library tests. The full sweep in check.sh is
independent of this targeted join.

## Nested build path

The combined check in a deeper scratch directory passed the 272
selection replays and rejected the expected 753 of 757 mutations, all
nine directed changes and all 34 bypasses. Both exact-macos library
runs failed in resources::tests::refuses_links_secrets_special_files_and_recursive_output.
The failing line was host/macos/src/resources_tests.rs:136:64.

    called `Result::unwrap()` on an `Err` value: Error { kind: InvalidInput, message: "path must be shorter than SUN_LEN" }
    test result: FAILED. 12 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out

The fixture creates an actual Unix socket under runtime/link. The
nested target directory exceeded the socket address limit. The macOS
test driver now gives temporary files a shorter scratch root. Both
the joined and controls-only reruns passed 13 and ignored one with the
same scratch build path, test command, filters and original assertions.
The earlier failed combined run is not counted as an integrated pass.

## Base snapshot 006

All five files under vendor/base match 006. The change from 005 affects
radix. The present callers use decimal formatting. The root check walks
the writer directories as well and compares raw bytes against the
published snapshots, reporting the newest exact match per path. A
private copy differing by one comment was rejected. The new site facts
file from core-plan appends three functions outside the declarations
used for image hits. No local record layout changed.

## Accessibility and style providers

vendor/scene/walk_stub.lsrk and vendor/apple/stamp/classify.lsrk are
unchanged upstream files. The join projects scene_ascii_space,
scene_named_role and the stamp heading predicate with their dependencies.
Selection still needs local metadata for the UIKit feature flags and
native style groups in scene/tables/scene.json. AT_STYLE_FACTS indexes
the kernel/tables/schema.json style bits. In low-bit order its columns
mark layout, border fields, overflow axes, background colour or image,
typography, styled text measurement and implicit heading style. The
populations are 100, 17, 2, 2, 14, 17 and 3. These projections stand in
for the Rust-generated schema and scene accessors until the providers
export equivalent K queries. No runtime Rust JSON decision is involved.

## Bytecode integration

The bytecode files, types, selected upstream constants and Rust table
projection under vendor/engine/core_plan are copied unchanged. The
join selects complete declarations for command scans, source ownership,
press domains and wake analysis. Public records come from the provider's
own types file. The native and Wasm replays use the same instructions.

The five UIKit refusal entries and the Canvas drawer flag are the
local selection projection of scene/tables/scene.json. The static K
strings include the exact description and guidance. Replace them once
the K scene catalogue publishes those columns. The Rust adapter only
decodes the returned frame.

## Compiler update 4

On 9d7587d8 the private plan graph passed all 127 cases on Wasm as
well as on the three native arms. The minimal Arena example also
builds. The Wasm plan tests had 1,082 approved and 59 residual sites.
Controls and the uninstrumented plan retained their previous counts.
The plan graph imports the same frozen types and gesture predicate.
The additional Wasm test module exports test functions only.

The 59-source run crossed the compiler switch during mutation testing.
It was stopped without credit. The combined checker now compares the
compiler executable digest before and after running the groups.
The first scratch benchmark launcher missed the base snapshot path.
After setting AT_BASE_SNAPSHOTS to the checkout's published snapshots,
the 21 paired observations in [pairs-update4.csv](oracle/pairs-update4.csv)
gave medians of 1,209,333 ns in Rust and 1,457,625 ns in K per 920,000
calls. The median paired difference was +19.10%, with middle half
+13.48% to +20.20%. The host allocator counted no allocations in either
arm. This does not measure allocations inside C.

### Refresh of broader host tests

The first Apple tool library run on 9d7587d8 passed 422 and failed
two. The second diagnostic was "package collision in the lockfile"
for exact-canvas. The carrier archive embedded the previous scratch
root. I ran cargo clean with --offline --locked and -p exact-engine-carrier
on the disposable target. The single preflight test then passed.
The original library command passed 423 with one Swift ratchet
failure, 43 ignored and the PID 1 test filtered.

The first iOS library run passed 43, failed two and ignored 38.
The exchange test failed at lib.rs:693 with "path must be shorter
than SUN_LEN". The same short temporary directory used by the macOS
test fixed it. The rerun before and after rebuilding carrier passed
44 with one diagnostic failure and 38 ignored. The 128 macOS passes,
77 ignores and both date-picker passes were also reproduced.
Integration evidence retains the unsuccessful attempts separately.

## Canvas roster and selection

The selection study records 106 raw worker payloads and 94 selection
requests. The roster decoder uses base 006. The selector uses the
carrier's K roster search and the kernel style Debug string writer.
The GPU fallback wording is a pinned scene table literal pending an
upstream K query. The probe substitutes recorded results only at the
worker boundary. The latest comparison checks parser error text too.
K reuses the base 006 token reader and number writer, the core-link
syntax messages and kernel style string formatting. No live worker
was built. See selection/research.md for the comparison
method, the empty-name ID correction and the two build failures.

## First group integration

The diagnostics and symbols groups landed on 49a000de2. Both used
published base 006 sources. The shared layout digest did not change.
The first join failed at line 3029 because digest.lsrk uses spaces and
text.lsrk uses tabs. Converting leading pairs of spaces to tabs in the
joined buffer kept the original sources unchanged. The archive then
built with 100 production units and 3,115 of 4,863 Lean sites approved.

The standalone symbols link reached macOS 27 stubs that the pinned LLD
does not accept. The combined runner now supplies the already detected
macOS 26 SDK for external group checks too. The group script passed
with this change. The joined mode runs these group checks in scratch
on each merge, alongside the controls and selection native and Wasm
replays and the joined Rust adapter tests. Full mutation and generated
comparisons continue in the default check.

The origin slice imports the link constants and selectors unchanged
from engine/origin/links.lsrk. The collection projection borrows seven
facts from an admitted plan. K chooses an archive, checks compatibility,
selects the constructor and feature set, formats refusals and appends
the clock opener to the two registry strings. The adapter still relies
on Rust to decode envelopes, supply plan facts and compute clock entries.

The foreground filter uses the unchanged svg/filter, length, paint,
style_viewport, words, numeric and SVG parsing sources from kernel/style
and the core-link cl_blur query. The projection pulls in whole required
declarations alongside the numeric reader already in the motion sources.
K now owns the complete foreground query. The Rust call is confined to
the independent oracle.

The schema metric reader and ROM are unchanged copies of kernel/schema
metrics.lsrk, build/rows.lsrk and rom.lsrk. The K lookup distinguishes
neutral-only metrics from nonmembers. The projected admission functions
do not yet expose core-plan's fixed_literal lookup. selection/theme.lsrk
implements that part locally against name, role, value, kind and slice
count columns. Replace it once a complete upstream query lands.

The UIKit support lookup in selection/catalogue.lsrk is a local
implementation of the scene build rule until scene publishes the
generated uikit_style accessors in K. The kernel ROM and its row
helpers are unchanged. The input spellings are checked against
scene/tables/scene.json and kernel/tables/schema.json. The probe compares
the basic and image-enabled Rust builds independently. See
selection/research.md for the 256-bit catalogue comparison.

On 0b618a2e6 both group checkers detect the macOS 26 SDK for native
Laser tests. Setting SDKROOT on the entire child process also changed
the SDK used by Swift in a dependent test. The root passes the SDK
location in AT_SDKROOT and leaves the toolchain default alone.

The wire source query uses the ordinary GUI entry point from the
upstream K codec. All vendor/plan files match the plan checkout at
0b618a2e6, including the refreshed schema/rows.lsrk. The call-local
source projection reuses decoder scratch and the existing core-plan
query. K resolves the table vocabulary from pinned Format 7 spellings
until the plan group exports field name lookup. Its own K display
templates handle plan and code errors. See selection/research.md
for the provider order, borrowed storage and Wasm growth checks.

### Gesture predicate on 91ed8193

The [21 alternating pairs](oracle/pairs-update5.csv) measured 920,000
calls per arm. Rust took a median of 1,220,208 ns, K 1,485,500 ns and
the Rust control 1,217,167 ns. The median paired K difference was
+21.85%, with the middle half from +21.09% to +22.83%. The Rust control
difference was −0.0034%. Host allocator counts and bytes stayed zero in
both arms. This measurement excludes allocations internal to C.

The first Update 5 rollout replaced the configured Lean checker after
the compiler was installed. The root runner now records both digests
and rejects changes to either executable between startup and exit.

### Ordinary plan links on 91ed8193

Merge 7ed7c602a supplied the code-unit walk and account classifier.
The full decoded readers now use plan/account/units.lsrk and
plan/account/classify.lsrk. The local copies of the walk and classifier
were removed. Typed loans carry indexed columns, so they still use
the typed K scan. The separate account envelope decoder below is still
local. The earlier cookie fixture is documented in selection/research.md.

### Group target paths

Reusing an isolated Cargo target through a scratch symlink exposed
two spellings of the same Swift module cache. The overlay derives its
home from TMPDIR, while other drivers resolve the path first. Resolve
the target in the launcher so both paths agree. A launch probe using
the aliased parent confirmed that the subprocess receives the physical
group directory. No compiler or module cache was cleared.

The collection reader now imports the plan provider's declaration,
admission and notebook checks. The local account frame and validation
helpers in selection/wire_origin.lsrk cover the missing decode_with_account
path in plan/src/collection/account.rs. See selection/research.md for
the replacement boundary and the 44 whole-envelope comparisons.

### SVG root selection

The lead copied 32 vector and SVG provider files byte for byte. The
selection build projects 243 declarations from them. The local root
walk is a stand-in for the unpublished vector plan traversal. Its
replacement contract is in selection/research.md. Identical vendor files
can have different projections. The combined graph now takes the union
of intact declarations before deduplication, preserving the full base
JSON source requested by diagnostics.

### Controls on 335a4d45

The release predicate comparison used the same 92 events and 10,000
passes per sample. After three warmups the 21 alternating pairs had
medians of 1,282,583 ns for Rust, 1,498,667 ns for K and 1,282,416 ns
for the Rust control. The middle half of paired K differences ran
from +16.69% to +17.48%, with a median of +16.75%. The paired Rust
control median was −0.006%. All four host allocation columns were
zero. The host allocator cannot count internal C allocations.
See benchmark-update6.json for the two executable digests.

## Platform application inputs

The controls reference takes the literal date contract from date_picker.rs
and compiles it alongside that test's Hello control and the apple-gestures
app selected by gestures.rs. The event lists have 2, 0 and 18 entries.
Only apple-gestures selects a gesture commit. The original 240 rows are
byte-identical after the three additions. The app fixture source is
copied into the disposable Cargo examples for both the reference and
adapter checks. These checks do not execute the standalone Swift
calendar arithmetic, XCTest operations or the simulator text harness.

### Release runner archive inspection

From a fresh AT_WORK run python3 -B oracle/workspace.py and then
python3 -B oracle/clock_archive.py reference. Use a separate AT_WORK
with the joined adapter installed for the linked argument. The harness
requires an unchanged clock_selection.rs and refuses a mismatched
workspace. Set EXACT_APPLE_CATALOGUE_CACHE to the same scratch directory
for both runs to reuse catalogue builds. After each run, invoke
python3 -B oracle/runner_symbols.py with its original AT_WORK. It follows
the first matching Rust member in each link.map, hashes the archive and
records stdout and exit status separately for each available reader.
The Rust LLVM reader is an independent diagnostic. It never substitutes
for the xcrun command in the original test.

## Store lifecycle and negative controls

The 311-line store no longer runs a Rust store implementation in the
linked workspace. The original remains the reference in a separate
module of a disposable Cargo example. The live adapter fragments for
this row total 448 Rust lines across lifecycle, store, machine, prune
and io. They include 241 lines for the Rust interface and dispatch of
the synchronous host calls. Catalogue-wide Rust adapter fragments total
502 lines. The host retains physical files, byte buffers, path handles,
the caller's closure and a mutex. The K rows own their logical state.
A three-word store row replaces Once and the byte limit. A two-word
publication transfers the builder file. Return values distinguish
bypass, original failure, integrity conflict and successful publication.

A file name consisting of byte ff did not exercise key validation on
this filesystem. It failed before reaching the encoder. The original
conversion and the real adapter's record function now also see those
OS bytes directly. The probe needs a changed observation or a failing
process as well as proof the call was reached. The initial probe missed
the skipped conversion. All 38 controls then failed as required. Aimed
tests also exposed six changed identifiers that were invisible when
checking only the final restore action.

## Command configuration

The archive command uses the unchanged TOML render, position and
diagnostic files already vendored by world, and the same number,
field and text providers. The renderer receives one 16-word event,
tag 14, with the byte length in word seven. The separate Wasm import
lost a no-allocation proof for the position helper. Joining the provider
declarations in scratch preserves the certification and the original
declarations. The root resolver now also finds the already-vendored
renderer when resolving an import in shared/. The two initially failing
builds remain documented in the lane blocker log and report.

## Verifying the Update 7 package change

The 376-source rerun used the package writer’s current verification entry point. It cleared the package failure from the 371-source run. The Swift line ceiling still fails in the reference tree and in the linked tree. After the combined build returned, I checked the joined source digest and reused its library with a fresh Rust copy for the seven linked selections and field probes. All 169 tests and 111 refusal checks passed. Keeping these results separate from the combined exit prevents the reference failure from being masked.

## Rechecking unchanged interface reports

The 391-source targets run spent about 139 seconds on the native stage of
45 interface suites and three vector probes. About 127 seconds went to
the interface suites. The suites run independently with an explicit list
of input files. I separated that list from the driver so a newly added
suite does not change how an earlier one is tested. An optional earlier
targets directory supplies reports only for unchanged native suites.
The key covers the full K input map, toolchain, checker implementation,
host and relevant settings. The previous targets run must have succeeded.
Recheck the exact native report including the three arms. Reject changed
bytes, invalid entries and mismatched counts. Always rebuild and run every
Wasm suite and rebuild both joined targets. No evidence for a new suite
comes from this path. The default build and mutation commands remain fresh.

The nine native report and reuse tests pass, including changed sources,
changed pin, changed SDK, tampering, missing arms, wrong file, mismatched
counts and an unsuccessful prior join. Run them from `oracle/` with
`python3 -B -m unittest native_reuse_tests native_report_tests`.

The 392-source run provided the first complete baseline. The following
393-source check revalidated 46 unchanged reports and ran openstore
fresh. All 115 Wasm interface cases ran again. The three vector probes
are outside the reuse path, even though their logs share a parent with
the interface suites. They originally inflated my estimate of the
reusable suite count by three.

## Cargo.lock projection oracle

The base TOML provider publishes optional modules in `base/toml/ADOPT.md`.
I copied map.lsrk unchanged to vendor/toml. Its reader, position, diagnostic
and render companions match world/vendor/toml byte for byte. The reader
uses snapshot 007’s 16-word sorted tape. Removing a child updates the AVL
index and the traversal links together. A detached package array still
owns its ordered table elements.

Building position as a separate Wasm module rejected the provider’s
no-allocation certificate (seven residual sites). The projection test
now joins the unchanged provider bodies, like the command tests. This
retains the certificate and puts the allocation-free callees in scope.
The two projection cases passed on native and Wasm. The isolated provider
and projection graph received 1,180 Lean approvals and 795 residuals on
each target.

`oracle/lock_reference.rs` performs the Rust table removals in
`locked_packages` with the same toml rlib as the original apple tool.
The two ABI drivers traverse K’s detached package array in source order.
They frame the common serialization followed by each dependency-free
serialization with a little-endian u32 length. This framing is just for
the comparison. Only the payload bytes enter the catalogue digest.
The isolated native and Wasm drivers matched the reference’s 664 documents
and 94,797 bytes on the pinned Cargo.lock. Reproduce against the combined
graph after a fresh `./check.sh targets` with `AT_WORK` set to its work
directory, `RUST_TREE` pointing to the pin and
`python3 -B oracle/lock_compare.py "$REFERENCE_CARGO_TARGET"` using the
original debug build’s target directory. The probe rejects an ambiguous
toml rlib or an incomplete output.

## Catalogue comparison with the original Rust function

The workspace key takes the whole TOML table after removal of three
workspace lists. Reserializing a small choice of scalar fields would
miss a profile, resolver or toolchain change. The comparison compiles
the original root_manifest_input in a private module against the one
toml rlib from the pinned Cargo build. Native and Wasm return a signed
size. The probes compare the sign and every byte including the diagnostic
suffix. The actual workspace, valid alternate table and array shapes,
a parse error, invalid UTF-8 and a truncated character all matched in
the staged join. An exact capacity test covers the parser diagnostic
occupying all 110 bytes of text scratch.

Run oracle/manifest_compare.py with the reference Cargo target directory
as its sole argument and AT_WORK pointing to the passing targets build.
It verifies the compiler, reference and graph before recording the result.
The companion oracle/lock_compare.py compares ordered, length-prefixed
Cargo.lock documents against the same TOML library. Each driver writes
only under AT_WORK. These comparisons do not promote the input test files.

## Decimal providers in the canvas join

The first join at aa4e82d684 repeated 17 declarations from the vendored number reader and plan bundle. The join compares the affected declarations before dropping a duplicate. It keeps the independent declarations and leaves both upstream copies intact. With oracle/environment.sh sourced, python3 -B oracle/number_join_test.py exercises canvas alone, both orders with selection, and two incompatible in-memory edits. A conflicting declaration aborts before compilation.

## Dot stems in dep-info paths

Generated input 258 ended in two dots followed by byte 02. The original uses Path::with_extension on the replaced stem. A stem of two dots has no file name when it ends the path. A trailing slash or dot component changes which bytes Rust uses when replacing the extension. Regression vectors come from dependency_record itself. Preserve raw spelling until the extension decision. See catalogue/oracle/generated.json for the seed and binary digests.

## Hourly declaration loans

The split_whitespace decision uses base_scalar, base_validate and the unmodified Unicode flags in vendor/base/text.lsrk. Validate the whole loan to preserve std::env::var semantics for an invalid suffix after a matching token. The driver compiles the pinned declared body by path extraction and calls it with raw OsStr values in its own single-threaded process. Empty arguments in the separate recipe generator have independent allocation addresses so the oracle can locate borrowed spans.

## Cargo message order and request replay

The artifact pass runs before the build-script pass, even when scripts appear first in the output. Each decoded package ID replaces the previous manifest directory. A record is read once across both passes. A later invalid filename must not preempt an earlier read error. Cargo paths have component ordering, while package IDs use raw string ordering. Encoding byte zero and byte one in private keys keeps the component terminator distinct and preserves the original path in the output arena.

The check_compiler_inputs adapter resubmits completed observations on each request. Only the current read or file lookup reaches the filesystem. This gives a simple replay oracle but repeatedly parses the Cargo stream. It also leaves the observation pool and raw JSON spans bounded by the u32 ABI. The existing build controls and the new planner controls use separate overlays because replacing the whole planner bypasses the old Rust call sites for the individual helpers.

## Traversal and private directories

The walk retains only a depth in K. The host stores ReadDir objects at the requested handles. A child can overwrite the current path because its parent resumes with a next-entry operation and reports any iterator failure without that parent path. This removes recursion from the adapter. Reading a symlink and opening an empty directory have separate traces.

A missing private directory falls through to a keyed load. An invalid private stamp or a symlink refuses immediately. The reader distinguishes an explicitly empty publisher from no publisher. Invalid Unicode publisher bytes are treated like an absent std::env::var. The raw products path can contain non-UTF-8 Unix components.

## Discovering Cargo configuration

The first marker and first following double quote delimit the path, including when the marker occurs inside other text. The reader reuses the hourly predicate for the same split_whitespace behavior on the suffix. Duplicate discovered paths retain their source positions. The pinned device input test provides both generations of the debug log.

### First matching Cargo artifact

Cargo may emit several receipts naming the same archive. The first matching artifact owns the answer even when its fresh field is absent or malformed. Matching a nested string, discarding a row with no flag, or comparing path spellings byte for byte would change that answer. The archive reader uses the shared Cargo decoder, base pull depth and the catalogue input component comparison. The private scratch arrays can be enlarged without changing the result. Three mutations suppress an early exit after the candidate array has closed. With the parser already in completed phase no later field can produce another string event.

### Cargo build sequence

The cleanup decision cannot follow only Cargo's successful exit. A first fresh receipt on a miss discards the target and triggers one more build. K chooses the cleanup and retry and checks the result. Initial mutations showed that an option array captured after JSON insertion could never end in a bare --config. A raw-array test now checks the missing value and both spellings of a final release config. The generated reader also varies the Unix directory independently of the argument list.

### Allocation failures in the compiler audit

Shortening a scratch slice does not cover failure of an arena push. The test now lends one byte for original path storage and stages a planner with a single byte available for manifest rows. The former must fail without publishing a span. The latter requests retry without issuing a record read. A separate two-byte absolute path leaves enough output space to reveal a lost undeclared-environment failure. The adapter replays a successful observation prefix on every request, which can be quadratic on long streams. The ABI requires u32-addressable input and observation buffers.

### Publishing a wrapper

The existing-file path must check symlink metadata before opening a snapshot. The private overlay exercised a directory, symlink, executable with the wrong permissions, extra mode bits, short file and same-length changed bytes. Only the low nine mode bits matter. On the miss path the pending directory is removed before snapshot validation even after a successful hard link. Cleanup failure does not replace a prior error. The reference harness injects one OS failure per run and records every reached operation.

### Input locks and verification

An archive lock protects the export only. A second lock must stay alive until the caller finishes checking the source and configuration. Consuming a marker before running the command prevents a later reuse after a failed attempt. The two-cache test waited until the original holder released its inputs. The refusal test also restored the original bytes and mtime. On retry it obtained a clean archive. The test's own early-marker seed reproduced the stale reuse.

### Loaded configurations

A prefix match incorrectly accepts a loaded directory when only a descendant was present. It also freezes a nested configuration under an external home when the file's immediate parent differs. Two mutation survivors exposed missing tests for these cases. A private check now covers both. Parent canonicalization can succeed on a symlink alias even though the final component is no longer present. Resolving the entire path would lose this distinction. The current packed array scans the present inputs for each loaded path.

### Ordered symlink resolution

Normalizing a whole path before watching it can bypass a directory that Rust had already visited. Replaying each prefix retains that observation and permits a parent component after a symlink to apply to its target. The request loop reuses the audit normalizer on bounded prefixes. This can take quadratic time in the number of components. The initial vector emitter offered only the final normalized length. Paths containing repeated separators or cancelled components exposed that error. The normalizer needs scratch space equal to its input, and a separate check verifies its negative size reply.

### Cargo home isolation

Copying the configuration bytes alone would change relative paths and silently split package cache locking. The original test constructs an external home, a nested workspace and an alias to a watched ancestor. The K path selection preserves all three cases. Missing lock files still need symlinks, since another Cargo process may create them later. Duplicate frozen configurations keep their observation order, including an empty payload. A synthetic read-directory failure skips only that enumeration.

### Watch events and metadata

Changing a directory's contents alone does not invalidate the watch. Its own move or removal does. The captured traces exercise kqueue, inotify and the metadata fallback. The inotify mask admits bits 10, 11 and 15. A short or failed metadata response is treated as a change. Symlink verification reads the target even when lstat fails, as both operands of the Rust match are evaluated. A failed Darwin registration closes that directory immediately and preserves the first OS error while the queue remains owned by the job.

### Selection order and catalogue identity

Catalogue membership and digest order have different semantics. Package names and targets are two ordered sets. The versioned SHA-256 stream retains the original command order and every duplicate. The joined adapter reuses the catalogue_inputs batch and key providers. The replay uses a deterministic input provider and the original load_recipes, frame, names and directory bodies. The size boundary test projects the production arithmetic over scalar lengths. Short versions of the same function bound the frame arena to one or 26 bytes, or the hash destination to 31. This exercises both allocation refusals and a failed hash without exhausting the machine.

### Staging path extensions

The pinned Unix PathBuf implementation gives different results for a dot stem depending on the original trailing separator. Replacing the extension of /a/..x with building produces /a/.., while ..x/ produces ..building. The initial comparison failed at cases 52 and 53. The new tests cover 21 more spellings and operations, including the analogous private suffix. Removing a prefix compares components but preserves interior repeated separators in the returned suffix.

### Publication after an interrupted compile

The restart uses committed entries from an incomplete publication even though the final stamp was never written. The pending directory is disposable. The machine store has an independent lifetime. The unchanged 34-entry fixture killed its own child after 18 and 29 commits, then checked restart counts of 16 and 5. The separate environment-read fixture expects future admission logic. The pinned Rust auditor presently leaves its archive keyed. Preserve that result in a differential port and keep the unmet assertion visible.

### Host build order

An error preparing the third command prevents execution of the first two. The harness records all configurations before the first execution and checks every failure point. The target is one string even when it contains whitespace. A target equal to a double dash affects the insertion point of Cargo's JSON option. The wrapper request uses the previously selected target throughout.

### Metadata diagnostics

The target lookup runs after canonicalization. Escaped object names and the final occurrence of a repeated key therefore agree with the pinned serde_json reader. The malformed inputs compare the whole diagnostic, including byte columns after multibyte input and the recursion limit. The implementation reuses the unmodified web-bake JSON formatter with the same base scanner that rejects the input.

### Borrowed arguments and loader paths

Empty arguments can share the same raw offset. A borrowed configuration of length zero may therefore be represented by the empty suffix of its predecessor. The adapter returns the exact slice from the selected offset. Command probes observed the real Command environment with no paths, an empty path, mixed empty segments, non-UTF-8 data, NUL and a colon. The OS operation is lent the resulting bytes only after K has validated every offset.

### Cargo values for Rust callers

A formatted JSON round trip can change a floating-point value. The K reader lends original accepted ranges and supplies the type and bits of each number. The unchanged device wrapper test consumes the resulting artifact object through its existing Rust API. The standalone tests also cover negative zero, exponents, overflow, escaped surrogates, duplicate keys, bad rows and deep input.

## Choosing the read result

A declared reader can see an absent private directory, a valid publication
or an invalid entry. Falling through on all errors would silently hide a
damaged publication. The handoff loop lends observations to K and retains
the native error handle until K chooses it. The private-reader test and
the pre-store stamp test exercise separate entry points. Both lose their
expected result if their K call is skipped or replaced. Both regain it
under each isolated Rust substitution. The ordinary replay omits those
substitutions. Its 44 invocations have distinct keys.

## Catalogue test adapters after integration

Six of the catalogue library cases call target_libraries directly.
Retaining the stock snapshot would let these pass without testing the
K directory provider. The file runner borrows the sibling Libraries
adapter and the K comparison of file observations. It also uses the
sibling streaming digest, option checks and loader. A changed provider
split write into a string front end and byte writer. The publisher now
selects both complete functions.

The source inventory covers 61 original functions. Seven forward calls,
construct closures or initialize native storage. The recipe directory
lookup moved into the recipe runner. Reintroducing each of the other
54 original bodies independently caused the structural guard to fail.
The guard checks for retained text and missing callers. The isolated
runtime controls are still necessary to show that returned values matter.

### Snapshot equality and cache isolation

The stock snapshot built all seven archives. A private clone of those
entries let the linked publisher exercise its restore branch. It restored
seven of seven and produced the same name-to-digest map. This checks
selection, content and publication. It gives no evidence for a cold build
speedup. The ordinary gate copies the committed stock entries, verifies
both digests, rejects hard links and ignores lock files and staging paths.
A scratch fixture with a changed source byte, a changed destination byte
and an incorrect key failed all three checks individually. The unchanged
fixture passed twice. The pinned library lookup failed before publication
in both copies. Both supplemental runs used the same installed device
runtime. See the pinned and supplemental records separately in
catalogue/oracle/initial-cases.json.

### Watch lookup ownership

An earlier adapter called K for path equality and event matching but
used Iterator::any and a Rust loop to choose which rows to lend. The
new adapter reuses the first-change cursor on a single borrowed list
for both operations. This keeps the list order, stopping condition and
result in K. I linked the same scripted OS used for stock harvest to
the standalone ABI and checked full line sequences, including descriptor
release after registration errors. All 84 matched. These tests can
exercise Linux responses on macOS. They do not measure kernel behavior.

### Reconstructing sweep inputs

The original ledger recorded providers and filtered tests. Filtering by
a direct call missed five cases present in the actual compile replay
and did not track a changed runner. I reconciled 37 raw tables with
their source lines, compiler identities and the eight follow-up files.
I also ran the archived focus scripts with the current test bodies and
captured their staged K before execution. All 33 emitted the same K
bytes and counts as the current focused driver. The four specialized
entry scripts matched byte for byte. This reconstruction did not rerun
the historical mutants. The recorded driver hashes now invalidate
results if the replay implementation changes.

The 5,232 original rows contained 125 survivors. On eight files I
rechecked candidate edits at 72 column positions, including ambiguous
operator positions on the same line. After that work, 94 equivalent
edits remain and 5,138 are refused. All 37 current input records matched
on a second pass. In a disposable copy I changed the watch generator,
raw vector spacing, focus driver, K whitespace and explanation table
separately. Each invalidated the watch entry. Restoring each file made
it reusable. The focus run itself passed 86 cases on all three builds.

### Read and configuration order

The path classification actions specified which reads required tracking,
but the shim still issued watch and read calls in sequence and iterated
the loaded path list. I moved both sequences into K. The new stock
fixtures retain the original methods and supply failures at the
filesystem interface. There are 83 read traces, nine directory and file
verification traces, and 23 loaded-path comparisons. They include five
failures with explicit cancellation of later requests. The uninstrumented
adapter produced all 115 exact traces. Four skip and discard probes
changed the trace or the returned error. All 20 sampled mutations in
the two new functions failed. One older release-suffix mutation in the
40-sample read suite is equivalent. See mutation-survivors.tsv.

### Final paired archive replay

The handover graph completed both simulator and supplemental device
publication. The linked run used a separate store. The seeding step
checked the directory key, SHA-256 of every archive, matching digest file
and distinct file identity for each of 100 entries. The capture-reuse
case also compared the seven named outputs directly. See
catalogue/oracle/catalogue-cases.json for all 45 paired outcomes and
four helper results. Keep the pinned failures when reproducing with
AT_CATALOGUE_DEVICE_TOOLCHAIN=stable. It affects supplemental child
processes only.

### Dialog probe boundaries

The simulator tests construct most of their input before acquiring a
device. The recorder preserves the source replacements and the original
list of control and fault cases, stops at the host call and reads its
arguments. The first pass compiled all 37 emitted Swift invocations.
The lengths and source digests in dialogs/oracle/initial-swift.json
belong to that first pass. Ad-hoc signing, simulator reports and UIKit
observations have no recorded success. The accessibility build loop
also admits a separate check of the actual contract rows without starting
XCTest. Opaque bundle names preserve the link between its build and
install requests.

### Reused native bar probe paths

The search and Back seeds overwrite the same Swift path on successive
iterations. Snapshot each source at the compiler request. Seventeen
distinct source sets reached Swift via the emitted K arguments. Digest
the bytes again just before the driver reads them. Callbacks that
depend on one edited filename would otherwise see only the final edit.
The product recorder stands in for compile_app_from at the request
boundary until products lands. The original compile-only test is run
separately. No simulator status is attributed to the recorder.

### Forms input boundaries

The recorder copies each overwritten Swift variant at command creation.
A late read of the final file would lose earlier seeds. Product build and
publication functions have no landed sibling in this checkout. The
forms recorder substitutes named handles and captures contract digests.
K owns product requests, anchor replacement, ordered installation,
profile names and serialization, reply and observer argv. Rust supplies
the original fixture constructors. All device operations end at the
command comparison. A refused seed has no subsequent device events.

### Field walk inputs

The 17 field cases construct 115 builds from 28 distinct source texts.
Input order matters even for repeated walks. The ABI test therefore
runs all 657 requests, including repeated JSON and profile choices.
Native and Wasm replay the 415 distinct requests plus 27 controls.
The 11 plans supply five selection checks each. The request recorder
has no source for screen pixels or for the delivered text recorded by
a real application. Its short-lived product handles and the no-op
device lease substitute only for the product and device boundaries.
The captured input owner is absent from the checkout. No clipboard or
frame observations are inferred.

At a count of 4,294,967,295 an injected removal of the in-loop
capacity guard left billions of invalid iterations. After stopping that
trial I added an upfront bound. Every checkpoint needs at least its
terminator. Even the smallest possible output must fit before the
loop starts.

### Evidence under a moving compiler

Symbols reported stale receipts before the command could write its
evidence. In an isolated copy I repeated both suites on 3214567e49a7.
The combined checker accepts those two results only for matching
source, provider, vectors, test harness, frozen types, compiler and
checker hashes. The serial Cargo invocation is recorded separately.
The original exit status of the integration run remains visible.

The diagnostic comparison needs two published siblings beyond base.
The combined runner copies those reference files from the Exact3 K
tree. Three operation files differed in the writer's checkout. The
lead copy of cli/op contains the five files selected by diagnostics,
unchanged. Both the assembled library and the private group checker
consume those files. The reference comparison uses the independent
publisher tree.

## Navigation helper replay

The saved Swift spans, wake findings and resident messages passed 92
comparisons and 26 controls in all three native modes and on Wasm.
The first mutation pass missed a Swift marker at byte zero and a mode
outside the three extraction functions on valid input. A wake record
with no initial revision and a published zero distinguished the absent
field from a present zero. The repaired checks reject 109 of 112 trials.
The two closing-offset mutations cannot see byte zero after a matching
opening. Equal wake counters already fail the required difference.
The caller lends each record and a checked byte window. The Python
oracle projects label visibility and optional numbers from Rust JSON.
K compares the counts and revisions and formats ordered failures. The
tab wire borrows the live capability metadata for a single reply. No
device or socket was exercised by this comparison.

## Phase, inset and scroll requests

On the restored machine the Rust navigation binaries passed 13 non-ignored
tests and listed 51 ignored. The phase recorder retained 25 cases, 83 product
requests, 216 walks with 925 checkpoints, 56 appearance commands and 48
hostless engine traversals. The latter contain 88 states. The direct ABI
checked all 1,642 phase requests in order. Removing identical argument and
answer pairs for the independent runs gave 1,309 cases plus 49 controls.
The painted scroll plan selected appearance through selection/styles.lsrk.
The inset and late-scroll recorder retained 23 launches, six source edits
and 24 response actions. A second placeholder cannot have offset zero,
the only equivalent scroll edit. In total the first six navigation units
passed 1,551 tests per target and refused 228 of 232 seeded changes.

The extraction scripts compile the pinned input construction in scratch.
They omit device observations. Rust still runs the hostless engine, projects
its reads and provides fixture text. K formats the requests and checks
bounds, optional fields, source anchors, tab reads and exclusion order.
The phase joins borrow forms' existing JSON writer, product formatter and
replacement helper. The test ABI loans 16 KiB per call for comparison.
No claims about the compositor or a shipping performance win follow.

## Navigation controllers and modal probes

The controller recorder reproduced the original product and installation
order, 44 launches, two modal seed families and one shard invocation.
The selection provider read the actual navigation bindings, handlers and
native rows. The core-plan bytecode query read the held-press command
bodies. All 11 predicates, including scroll appearance, matched.
The app compiler and the measurement-dependent header height remain
outside K. The modal recorder retains hashes of all 22 distinct Swift
input sets before later seeds overwrite the same filenames. K supplies
the SDK, compiler and signing requests and the two possible launch
schedules. Xcode refused SDK discovery before any Swift build. The
shorter launch schedule is a control derived by removing four probes
when the inspector needs iOS 26, without a live runtime observation.

Both the fresh Rust run and the isolated build with no Rust source
path passed 1,742 checks per arm. The eight bounded sweeps rejected
308 of 312 edits. Four equivalences are recorded. The combined release
graph now has 535 sources across 17 groups, 17,552 approved and 9,683
residual checks per target. See joined-navigation.json.

The Swift extraction benchmark produced an owned result for each of
300 calls per sample. The 21 samples in navigation/oracle/pairs.csv
gave median totals of 408,875 ns for Rust and 30,992,375 ns for K.
The paired median increase was 7,246 percent. The repeat Rust control
was 4.9 percent faster. The allocator counted 900 requests for
1,590,100 bytes in Rust and 300 requests for 522,500 bytes through the
K adapter. These are cumulative requested bytes, not peak residency.
K had exact output sizes in advance. The reference used ordinary String
growth. The ABI, byte search and UTF-8 checks are included. The
comparison does not isolate any of their costs. Keep shipping Rust.

## Navigation fixture lifetimes and paint

The private recorder kept the original create, copy, write, drop and
Contract compilation operations. It supplied a fixed PID, distinct
timestamps and two loopback origin strings. The second create at the
first path failed without removing its owner. The refused app dropped
the product before its source. K now derives the next request from the
completion prefix, including the case where copying or writing stopped
before compilation. All six route variants reached the original compiler.
The fixture suite rejected 40 of 40 changed programs.

K accepts a rounded reference height in 1/64 points and writes the adjacent
value without invoking a platform float formatter. It replaces only the
first header. The original source and four supplied heights yielded twelve
path and source comparisons. Actual measurements require UIKit.

Six generated PNGs of varying sizes covered RGB and RGBA. A fixed generator
seed gives reproducible bytes. Rust supplied PNG decoding, label selection
and the original comparison functions. K clips signed layout coordinates,
samples the background and counts contrasting pixels. The capture loop
consumes centre RGB, readiness and elapsed milliseconds. It decides when
to publish a permit, retry, accept the last image or report a held timeout.
The logical clock supplies boundary observations without waiting ten
seconds. These inputs exercise the code in isolation. They do not provide
the missing UIKit screenshot or a measured readiness result.

Changing a dimension disjunction survived the first paint sweep because
the malformed shape also had a mismatched byte count. Supplying the exact
length for each malformed shape exposed that fault. Three equivalent
bounds changes remain. The final ten ledgers record 385 refusals, seven
equivalent changes and zero timeouts in 392 seeded trials.

The fresh and source-free runs agree on all 2,206 outcomes per arm. The
537-source target check used the 98 unchanged native interface receipts
from the 535-source run, rebuilt the Wasm checks, and rebuilt both joined
artifacts. Both reported 17,658 approved and 9,727 residual sites. The
985 Wasm exports include the fixture and paint entry points. Five joined
smoke calls passed. Independent selection, hook and dependent tests do
not exercise all those entry points through the Rust crate interface.

A second 21-pair run after joining both files is in
navigation/oracle/pairs-final.csv. Median totals for 300 calls were
344,541 ns in Rust and 27,087,916 ns in K. Median paired elapsed time
increased 7,568 percent. The repeated Rust control fell 4.35 percent.
Allocation counts and requested bytes matched the earlier baseline.
The exact-size advantage and scope limits above still apply.

## Linked library comparison on the restored host

The same mandatory exclusion protected PID 1 on both builds. Of 468
library tests, 419 passed, five failed, 43 were ignored and one was
filtered. Both Cargo runs exited 101. The five failure names matched.
The libtest output matched after removing thread IDs and elapsed times.
Nine lines of compiler diagnostics matched except for a process ID in
the overflow fixture path. The missing simulator SDK explains the
framework failure, and the unavailable Metal tool stopped three world
builds. The Swift limit still failed. The command returned 1 after
also running the three navigation targets and the macOS library.
See navigation/oracle/linked-libraries.json. Matching a baseline failure
does not satisfy the rung 3 gate.
