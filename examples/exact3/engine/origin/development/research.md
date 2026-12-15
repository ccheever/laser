# Development engine port study

## First slice

The [oracle](oracle/vectors.rs) recompiled the Notes fixture before and after
the opacity edit. The same node traced to line 14 and then returned the
changed-source refusal. K compared the complete encoded plans, with a length
guard before dynamic `eq_at`. The helper has no heap or continuing state.
Seven boundaries and 24 seeded pairs brought the slice to 33 checks on each
arm. Two targeted faults and five generated faults were rejected.

The [first baseline](oracle/first-bench.txt) measures equality only. It
includes the K binding and excludes compilation and plan encoding. Across
13 pairs K's median elapsed change was −38.6%. Resident sizes reached
2,312 KiB on each side. The Rust controls varied even between adjacent
processes on this shared host. These samples establish no shipping advantage.

## Dependency boundary

The production join uses the unchanged engine API types and imports the
default function from its viewport file. The current snapshot at 49a000de2
also defines API message functions that need a codec. They are outside the
join. The complete upstream files remain in vendor.
The [order](order) is identical for Pilot, native and Wasm. The engine API's
floating viewport and private constructor need a join. Integer-only record
imports do not help this call. Other vendored files preserve the shared
contract, core engine, plan and style interfaces from the same snapshot
(57ddbe47c). Their owners still hold the opaque objects. Calling a style
helper on a fabricated engine or copying the plan into a second owner would
change those contracts.

The first origin snapshot at 9a723f226 supplied only clocks and field
numbering. The snapshot at aa1a78cb3 replaces both local helpers. The
adapter now lends all seven facts in the origin ABI order. The shared
[eo_for_admitted_plan](vendor/engine/origin/links.lsrk) computes the full
link mask, including Notebook priority and the choice of paged decoder.
The runtime calls eo_select before advancing the request. Origin validates
the typed links and constructs the opaque selection. The adapter installs the
paged decoder before or after mapped fields as specified by mask bit 64.
Both the capture and replay check compatibility on actual admitted facts,
including a mapped and paged contract with facts 81. A separate test checks
every pair of seven-bit masks against individual callback requirements. The fourth Rust test still
calls origin directly. Both session identities also run through the
shared [eo_matches](vendor/engine/origin/opening.lsrk) in the replay.
No local origin implementation remains.

[Development](development.lsrk) uses the request form from the port guide for
the remaining dependency calls. Each request tag is the continuation for one
synchronous operation. Core engine supplies mapped construction, account
classification comes from the opened collection plan, and Contract supplies
the compile and map operations. Origin owns the selection, the engine, the
running-plan transform and publication after a style read. The StyleRead
callback and StyleTrace values belong to style and its API. None of these
dependencies' implementations are included in this crate's coverage.
The frozen contract and core engine layouts do not yet provide callable K
compilation or live engine callbacks. The adapter borrows their actual Rust
values. No stand-in pretends that a compile, admission or style read succeeds.

The K signatures use scalar tags and exact byte loans. Session, node, property
and the path prefix pass unchanged through the typed binding. Rust's &str
already guarantees UTF-8. The K leaf name and refusal are ASCII. OS path
joining stays on Path, including non-UTF-8 directory names. No K allocation
survives the call. The adapter moves the directory into the mapping callback
and drops the table after the trace. A failure before that trace causes no
publication through style_traced. A style read that returns an error still
goes through origin's publication step.

## Verification limits

The three-arm replay checks the local policy with the results of dependency
calls. It compares the actual encoded plans and changed-source text. The
native overlay additionally compares whole traces, ordered scene rows, page
counts, URLs, original dependency errors and session IDs. The Rust error
containing the randomly named app directory uses `<dir>` for that prefix.
Some invalid typed handles cannot be minted through the public Rust API.
The K protocol tests inject failed completions at every request and check
the constructor tags, refusal order, short buffers, retry and invalid tags.
The Wasm execution covers K and its replay. It does not run an Exact3 engine.

The first expanded Rust harness assumed session 0 could open. It failed at
`examples/eod.rs:174:51` with
`called Result::unwrap() on an Err value: "session or generation is zero; supply nonzero identities"`.
The corrected harness asserts that exact rejection and retains the boundary.
An early attempt to sandbox the whole command also failed with
`development: failed to spawn laser-lean-check: Permission denied (os error 13)`.
The test runner now gets the private temporary mount separately.

## Expanded baseline

[Raw paired samples](oracle/bench.txt) cover 34 pairs, with Notes, altered
Notes and served running plans, seven boundary pairs and 24 generated pairs.
The harness compiles Rust with opt-level 3 and links the release K archive.
It alternates the first arm across 13 rounds after one warmup each. Each
process checks every result on 100,000 passes. K's median paired change
was −37.2%, with quartiles −52.2% and −13.9%. The peak process sizes were
2,384 KiB for Rust and 2,340 KiB for K. These figures include the executable,
vector decoding and process startup in RSS. The timed loops exclude startup.
Both use the same allocated input slices and perform no per-pair allocation.
One Rust control pair measured 156 ms and 53 ms. CPU contention dominates
that pair. This workload cannot establish a benefit for opening or tracing
a whole engine. Shipping Rust stays in place.

### Measuring the whole comparison

[Windowed comparison samples](oracle/window-bench.txt) include every
native call in the adapter's comparison loop on the same 34 pairs.
On the current compiler the median paired time rose 38.3% over Rust
across 13 rounds. Quartiles were −30.6% and +42.4%. Peak RSS was
2,316 KiB for K and 2,380 KiB for Rust. One Rust control measured 31.3 ms
and 46.5 ms. This variation limits the precision of the estimate.
These timings omit compiler and engine work.

## Compiler and binding audit

The updated compiler accepts a dynamic needle in eq_at. The call in
eod_compare checks equal lengths first. Empty, prefix, suffix and
single-byte edits cover the guard and content checks. The earlier
always-true behavior is the contents mutation. No joined name is
duplicated and both target builds check undeclared calls. The joined
viewport uses floating fields, with the three finite defaults compared
by their bits. No local uses signed slices, arenas or a large stack
array. The largest fixed array in the replay is 80 bytes. The adapter
has no serializer or parser. Contract and plan own their formats.

The generated native wrapper checks lengths with u32::try_from. A single
loan of a longer Rust Vec would trap. [The adapter](oracle/adapter/compare.rs)
now lends short windows. K keeps the decision on progress and failure,
including remaining lengths above 2^32. K tests exercise synthetic counts
through u64::MAX. The actual buffers used by [the sweep](oracle/sweep.rs)
extend through 131,073 bytes plus one possible appended byte. The seeded
native comparison runs 1,048,576 pairs through both direct and windowed
calls. It covers every leading byte, arbitrary invalid UTF-8, zero bytes,
different lengths, and edits at the first, last and window boundary
positions. Rust equality accepted 262,144 pairs, including 768 spanning
multiple loans, and refused 786,432. Both K paths agreed in every case.
The first sweep build reported `error[E0603]: constant EOD_CHANGED is private`
and the same error for EOD_COMPARE and EOD_TABLE. Including the generated
constants at the call site fixed scope without changing visibility.

## Check development

A hand-seeded path edit initially printed
`{"ok":true,"passed":58,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":2748.085}`.
The mutator replaced both copies of the filename, including the assertion.
It now requires exactly one match in production and replaces only that first
occurrence in the join. The assertion retains the original filename.

## Session checks at the Exact3 pin

Session results depend on the host. The independent audit saw 214 passes,
229 failures and 76 ignored on both stock and linked builds, with path
length and browser launch errors. The check now preserves a separate
short socket directory and looks for installed browsers when CHROME is
unset. It compares sorted per-test results and records the actual counts.

The first full adapter run reported `error: 24 targets failed:` with
213 passed, 230 failed and 73 ignored. One common error was
`path must be shorter than SUN_LEN`. Web launches also reported
`Cannot find module` for `node_modules/playwright-core`. With the browser
selected by CHROME and a private short temporary directory for test
executables, origin_session passed 16 tests and style_selection passed
11 with 9 ignored. The subsequent full session run still failed 11 tests
across six targets. It passed 432 with 73 ignored. These counts exclude
filtered child runs of the same test binaries.

Several failures have direct evidence in the pinned source.

* session/src/test_driver_tests.rs line 734 expects three tests. The Notes
  test file has declarations at lines 1, 7, 14 and 22.
* session/tests/support/walk.rs line 349 asks for an unmounted view at
  app.contract line 80. In apps/notes that line now injects a list.
* The checked Notes record mounts sites 2 and 3 on line 16. The emitted
  record mounts sites 4 and 5. The recorded handler location is 48:3 and
  the emitted location is 56:3. Three injected record faults encounter the
  whole-record mismatch before the expected checks.
* The emitted verify.incomplete finding includes a bounded list suggestion
  absent from the checked diagnostic.

The other observations are an ambiguous badge, an unselectable badge and
a wait for module-failed. The badge fixtures construct CoreEngine directly.
The module test uses the plain app fixture. None of the assertions, app
files, diagnostic records or expected counts were edited.

### Stock control

The unmodified development library and the same session tests produced
432 passed, 11 failed and 73 ignored with Cargo exit 101. All 11 test
names and all 12 panic locations match the linked run, including the web
child. The [panic output](oracle/session-failures.txt) matches after removing
thread IDs, backtrace hints and elapsed times. The experiment uses the same
private tree and builds exact-cli and the test targets again after installing
the adapter. The driver checks that stock recorded no development bindings
and that the linked dependent actually reached the open and mapping calls.
It reports a failure even when stock and K fail identically. Rung 3 requires
a passing dependent. The session package is the only direct dependent.

### Checking the native link

The first run after switching to the shared origin helpers reached the
Rust linker and failed. The current archive exported both symbols.
Cargo's cached build script still named the earlier scratch directory.

```text
rust-lld: error: undefined symbol: laser_eod_compare_next
rust-lld: error: undefined symbol: laser_eo_for_admitted_plan
```

The earlier join contained the previous development sources plus unused
declarations. Its successful tests did not prove the archive path. Cleaning
only this package's build outputs restored the intended link. The adapter's
build script now tracks EOD_ABI and its own file. The check reads the
build-script-executed messages for both test builds, checks the directory,
records the archive hash and requires no such link on the stock run. A
negative test using a substituted directory was refused.

### Linked controls

[The audit response](AUDIT-RESPONSE.md) describes the two checks for a
discarded K result. The first records each native return in order in the
linked Rust example. Its calls are deterministic, unlike those of the
concurrent session suite. The second builds another archive with named
copies of K functions, each carrying a single edited condition or value.
The generated bindings select one fault at a time. No variant is linked
during the ordinary Rust tests. The adapter is unchanged during the
wrong-answer trials. A separate build of the adapter injects the audit's
Rust substitutions. In particular, a2 still reaches the comparison binding
but returns Rust equality. With that substitution the linked equal-length
fault no longer changes the example. That is precisely the condition that
fails the check for a discarded K result.

### Results after the independent audit

The [evidence](evidence.json) comes from a clean Git archive of de022f9e8
with compiler 9d7587d8 and Rust 1.100.1 on Linux. Both production targets
had 22 approved sites and no residual sites. The narrower viewport import
removed the unrelated API calculations from the join. The generated native
comparison checks the lengths and uses memcmp for nonempty equal lengths.

Each of the optimized, ASan/UBSan, Pilot and release Wasm runs passed
65 tests. All 31 targeted mutations were rejected. The development file
rejected 154 of 154 generated mutations, origin links rejected 265 of
267 and origin opening rejected 26 of 28. All four survivors are equivalent.
The imported viewport function had zero generated faults. Hand mutations
changed each literal and the linked trials changed each output slot.

The native oracle matched all 62 stock rows with 164 successful returns
across 14 bindings. Of 13 linked K faults, three changed output and ten
triggered runtime panics. All 13 adapter substitutions were detected.
The restored library matched the stock rows again. The five crate tests
passed and reached eleven bindings in aggregate. The dependent reached
nine bindings. Stock and linked session results matched on all test names
and outcomes, with 432 passed, 11 failed and 73 ignored each. The 12
normalized panic reports still match [the capture](oracle/session-failures.txt).
The full check exited 1. The passing differential and failed integration
attempt are recorded separately.
