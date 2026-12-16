# File host research

## Unit and light requests

The oracle links the stock file host and includes the original private
debt and pool modules in an example. It extracts three boundary inputs
from held_tests.rs and adds zero and u64 extremes. Seven comparisons
passed all three arms. Mutations of the tear unit and each inclusive
bound were detected. Neither predicate contains a Lean check site.
The initial seven-line capture was absent on first run. The oracle
stopped at FileNotFoundError for oracle/vectors.txt before replay.
Subsequent checks regenerate and compare that capture.

The dc92ac9b sibling import works for FhRequest. The private web records
and constants still need a local join. No dependent type was forked.
The same fixed-width values travel between the modules and the adapter.
At this first checkpoint Rust still handled admission, charging, scheduling and I/O.

The first archive attempt failed with `ar: illegal option -- D`.
The first test link reported `ld64.lld: error: could not load TAPI file`
and `unknown architecture` for arm64e.x1-macos. The Darwin driver uses
llvm-ar and selects /usr/bin/ld, retaining both optimization and sanitizer
settings. See the lane BLOCKERS.md for the workspace projection.

## Measurement rule

Use the native admission workload over identical occupied and empty
logs. Compare every answer before timing and both checksums per sample.
Alternate release Rust and K order, report raw nanoseconds including the
binding, a Rust repeat for noise and memory. No replacement claim.

## Admission and service

The first full worker replay passed 34,226 rows on three arms and
44 mutations. A scratch observer inserts only reads of arguments and
service state into a disposable copy. It never supplies expected answers.
A separate example links the original crate and includes its unchanged
private modules, computes answers for distinct inputs, then restores the
original case order and multiplicity. The gzip capture includes the
24,000-row hourly case. Replaying one saved state per transition checks
outputs independently. The adapter tests exercise transitions together.

The first mutation run accepted three changes. The text for each was
`{"ok":true,"passed":20,"failed":0}` with native-o3, native-asan-ubsan
and pilot. Seeded NoNeed and UnlimitedJumps needed explicit inputs.
Raising the payload ceiling to 5,000,000 left the record ceiling intact.
That change is redundant on the ordinary input range. Test the error
returned at the first check as well as the exact combined limit.

The original Rust suites passed 1,007 file-host and 56 SQLite tests with
117 and 7 ignored. Replacing pool and debt in scratch passed those same
counts and the additional hourly service test. The first adapter attempt
reported E0463 for fh_k in the integration targets. Add the rlib directory
to the dependency search path as well as passing --extern.

The first timing on 549 admission vectors times 1,024 gave median
1,661,708 ns Rust and 2,126,208 ns K. Both process peaks were
2,277,376 bytes. Input validation calls both implementations before timing.
The full library, runtime and any allocations in startup contribute to peak.
The K admission operation has no per-request heap allocation.

Private arithmetic helpers took a positive denominator by convention.
Pilot's scalar probes reached division by zero with (4294967295,0)
and (2147483647,4294967295,0). The actual denominators are constants,
nonempty flush totals or a positive runway. The explicit `requires d>0`
on fh_ceil and fh_ratio removed both findings.
The checker now rejects any counterexample.

## Scope and limitations of group A

The new native root imports FhBounds, FhRequest, FhService and FhCharge
from one sibling declaration file. This removes a concatenation of the
schema for every replay and mutation. The compiler still rejects an
import of a function taking FhRequest with LSR0203. The runner joins A's
three function files and the unchanged constant lines from the vendored API
and web modules. The six providers contributed 55 unchanged K files from
a4758abd. The latest six changes leave both providers used in the build
unchanged. No replacement Exact3 functions were needed here.

The compiler has no u128 (LSR0101). Base snapshot 003 supplies no scaled
division, saturation or integer ceiling helpers. Local K functions fh_ceil,
fh_sat, fh_ratio, fh_whole and fh_more cover those operations. A private
FhPrice holds a whole count and the low 32 fraction bits. Its wide path
divides the product using a remainder and emits fractional bits without
doubling a large remainder unsafely. The ordinary path uses u64 arithmetic.
The service assumes a measured, admitted request, a normalized fraction
and a positive flush size when present. Its op codes are private to the
handle. Zero denotes an absent extent or flush. No OS service or Rust
arithmetic helper participates.

The audit moved the service initializer and test-only charge snapshot
through the binding at run time. The adapter keeps Rust field projections
to support direct accesses by lib.rs and the tests. Operations outside
debt.rs can still write fields such as waits, held and need. Group K
owns those callers. This prevents any inference of a K handle port from
the service results. The host-specific package depends on cfg(unix).
There is no standalone wasm32 store to exercise.

The independent pressure mutation record_charge initially escaped at
139,600 bytes. The replay returned
`{"ok":true,"passed":22,"failed":0}`. Adding 139,586 and 139,587
separates the strict bulk charge from a relaxed charge. The new suite
also checks equal limits before and after reserving the next light edit.

An additional maximum-counter probe returned
`{"ok":false,"passed":2,"failed":1}` on the first replay. At the
u32 jump limit the release reference wraps on an idle handle and
refuses a jump while work is waiting. K's checked addition trapped in
the idle case. K now preserves release semantics at that increment,
the addition of rewrite and flush calls, the seeded payment, the whole
charge and its fractional carry. Nine extreme transitions cover these
paths, including the case where only the fraction carries. Five separate
mutations restore checked addition and fail. This tests release behavior.
A debug Rust build can panic on these overflows.

## Admission baseline after the boundary additions

The native_admission workload checks 579 answers first, then takes 11
pairs at 1,024 passes over those inputs (592,896 admissions per arm).
Median nanoseconds were 2,318,625 for Rust, 3,035,500 for K with its
binding and 2,318,541 for a second Rust run. The median paired difference
was +30.93% for K and −0.03% for the Rust repeat. Sorted pairs 3 and 9
were +30.67% and +31.99% for K. Both child high-water marks were
2,260,992 bytes. Each child loads both implementations and checks both
before its own loop. RSS therefore includes the common executable,
fixtures and validation. This short, shared-machine measurement does
not isolate the separate heap costs or predict end-to-end I/O latency.
See benchmark.json for all raw samples.

## Verification and replay

The standalone K build passed with the reference tree absent. Lean
certification passed at dc92ac9b with 62 of 108 sites approved, 13 of
23 functions fully verified and zero counterexamples. The remaining
checks comprise 42 arithmetic sites, two bounds checks and two callee
preconditions. They stay live. The arithmetic result is conditional on
the private service invariants above.

The five service cases yielded 33,147 ordered calls with 9,999 distinct
input and state combinations. In order of decreasing size they yielded
24,027 calls at 24,000 mixed rows, 9,006 at 3,000 mixed rows, 84 in
the jump test, 26 in the reply test and four in the strict frame test.
Another 1,118 rows include mixed and held inputs, boundaries and seeded
data. All 34,265 passed in 281 K tests using native-o3, native-asan-ubsan
and Pilot. This count includes two private K tests for initialization
and refusal without partial publication. All 60 seeded mutations failed
at least one test against the smaller boundary and seeded corpus. The
mutations exercise selected behavior and cannot establish equivalence
for all possible states.

The offline projection checks out no git dependencies. All 51 registry
package versions and checksums match the pinned lock. A byte comparison
of 518 files under the selected store packages found only debt.rs
and pool.rs changed in the integration copy. The input observer alone
changes debt.rs in a separate copy. The answer copy adds two example
sources and registers the example in the file-host manifest. Neither
the original test inputs nor the SQLite sources change. SQLite uses
file-host as a Unix dev-dependency, including Directory and NativeDirectory
in conformance/tests/file_host/store_kind/creation_sqlite.rs.

## Final integration

The default file-host suite passed 1,007 with 117 ignored. The SQLite
dependent passed 56 with seven ignored. A comparison by test name and
outcome matched all 1,187 entries of the original default suites. The
additional hourly service case passed, giving 1,064 passes and leaving
123 ignored cases. This is rung 3 evidence only for the two substituted
modules and the five-case service test file. Feature-gated probes,
power cuts and the wider ignored schedules have no added coverage.
A separate K build without any Rust sources produced the identical
native library after the dependency refresh.

## Shared imports and launcher

At f4712c07 the launch plan combines the completed pacing subset with
names and faults as core. Every Rust path has one assignment. The
largest group has 5,948 lines and the smallest has 1,736.

A distinct constructor and field check for each of the 36 sibling
records passed all three arms. The probe exercises 273 fields. The
native build used two modules. A three-module variant shared FhRequest
between two consumers and passed a scalar across that boundary. A
record-valued argument and a record-valued return each produced LSR0203.
An explicit target returned `--target requires a standalone K or Beam source file`.
The native join therefore imports declarations once and joins bodies
that exchange records. See the lane BLOCKERS.md for reproducers.

## Fault and name trial

Appended three observer tests to the private modules of a disposable
stock workspace. Their answers cover 364 numbered fault inputs, 486
classification, tally, identity and latch inputs and 120 publication
histories. The 970 records are separate from the service trace. The
Rust callbacks and file model stay available to the tests. K chooses
the failure point, file refusal and visible prefix. Rust still stores the
trace, passes the callback, applies the model and checks the disk image.
The adapter substitutes selected native name methods. File effects,
event instrumentation and the unported name operations still use Rust.

The first oracle invocation reused a test binary from another scratch
workspace. Its output was `0 passed; 0 failed; 0 ignored; 390 filtered out`.
Selecting the observe build separates the new probe target from the
stock service target. The runner asserts the exact number of executed
probes. An early tally build rejected elif with `use an explicit return,
binding or assignment`. The decoder rejected bits&2!=0 with
`[LSR0010] mixing operator precedence classes requires explicit parentheses`.
The literal-slice failure is reproduced in BLOCKERS.md.

After fixing those syntax and generation errors, replay reported
`{"ok":false,"passed":77,"failed":3}`. A latched operation on an
already stopped writer was still installing a new failure. Rust checks
the stop record first. The guard now preserves both payloads. The 850
initial records passed, then all 970 passed with publication included.
A stale stage is unlinked only after a successful metadata check. A
zero-length put still records a write. Cancellation preserves the
completion prefix and closes an owned descriptor exactly once.

The six-source core build yielded 105 approved and 66 residual checks
and zero counterexamples. The focused adapter passed 18 cases, including
the unchanged positioned-fault test and all seven staging and stopped
session cases. The instrumented medium, legacy model and native I/O
helpers remain Rust. A passing test through these methods gives no
credit for the rest of the disk or store.

The new admission timing ran during a concurrent fault exploration.
The median Rust and K samples were 1,828,500 and 2,614,792 ns, with
2,277,376 and 2,260,992 bytes peak RSS respectively. The paired median
difference was +43.88%. Both timing arms had visible scheduling outliers.
The raw observations are in benchmark.json. This is a noisy baseline.

The combined runner was exercised on a scratch copy with two disposable
consumers of the shared schema. An injected `identity/check.sh exited 9`
was preserved while the later consumer still ran. No group files were
written through to the source checkout. This was a runner test only.
The scratch lines.json maps joined compiler diagnostics back to paths.

The focused hourly error explorer passed all 5,415 injected failed
operations with zero findings on the K-backed methods. The combined
fixture replay also passed 35,235 rows in 361 tests on the three arms.
The main gate now includes this hourly schedule in addition to the
service case. These are intermediate results until the complete root
check finishes on the current merge.

The combined six-source gate on 378c10b8 passed all 118 targeted
mutations and the full integration run. There were 1,007 passes and
117 ignored in file-host and 56 passes with seven ignored in SQLite.
The hourly service and error tests passed separately. The latter
reported 5,459 failed operations and zero findings. All 1,187 default
test names and outcomes matched stock. The store overlay modified
only debt.rs, pool.rs, fault.rs and native/names.rs. The pinned compiler
version was captured on the command line for this run and is now
recorded automatically. Two partial source files and their four
test files join the original three pacing paths at rung 3.

## Staging names and positioned writes

`Names::bytes` now passes a Unix path byte loan to fh_stage_path. Rust
converts the returned bytes to its owned path. K finds the file component
and extension and computes the required capacity. A short loan remains
unchanged. Raw Unix path bytes include non-UTF8 names. In a first run
the three arms agreed on two wrong answers, with `178/180 passed` and
failures `test_fh_case_24` and `test_fh_case_70`. Rust retains the last
component of `a.b/..foo/.` differently from `a.b/..foo`. The former
becomes `a.b/..stage` and the latter `a.b/..`. Checking for a trailing
separator or dot before applying the special case fixed both. In addition
to 95 Rust vectors the adapter enumerates all 87,381 names of length
zero through eight over `a`, dot, slash and byte 255. All results matched
the pinned standard library. An invalid fixture first produced
`error: unknown character escape: \`b\``. A Rust raw string now carries
the literal backslash. The K parser rejected `out` as a parameter name,
and take on a mutable slice lost write access. The two diagnostics and
the smaller fixed loan are recorded in BLOCKERS.md.

The positioning probe supplies only the write_at primitive to FileExt.
The original write_all_at method decides all retries, offsets, sizes
and final errors. Seven choices at each of three steps across five
sizes give 1,715 comparisons including short writes, EINTR, ENOSPC,
permission errors, no progress and zero-length requests. The new adapter
leaves kernel writes to Rust. K advances the cursor after partial success
and rejects oversized results and completions after cancellation.
Native event payloads, allocation of the byte loan, file model and growth
checks stay Rust. This still leaves src/native/names.rs partial.
All 18 selected integration cases passed in scratch after both additions.

The 378c10b8 system-ar recheck passed. The system linker is still
necessary on this SDK. The driver checks the Rust compiler version
against the pin and records the content hash of the running K binary.
The admission timing with the new code gave medians of 1,987,625 ns
for Rust and 3,210,333 ns for K over 592,896 calls. The process peaks
were 2,260,992 and 2,228,224 bytes. These samples were collected on the
shared machine during integration and have large outliers.

## Independent mutation sample on 378c10b8

With seed 1 and the default cap of 40 faults per source, kmutate tried
280 faults in eight core files. The pool reexport offered no mutation.
Every unchanged copy passed. No invocation timed out. In the initial
sample 261 changes were refused and 19 survived.

| Source | Seeded | Initially refused | Equivalent | New regression cases |
|---|---:|---:|---:|---:|
| pool | 0 | 0 | 0 | 0 |
| request | 40 | 36 | 4 | 0 |
| service | 40 | 38 | 1 | 1 |
| fault | 40 | 36 | 1 | 3 |
| names | 40 | 39 | 0 | 1 |
| publication | 40 | 35 | 0 | 5 |
| transfer | 40 | 39 | 0 | 1 |
| stage | 40 | 38 | 0 | 2 |

The six equivalences are in mutation-survivors.tsv. The fixture-only
command missed a paid slice with work still owed despite 573 instances
in the longer service trace. Four new stock observations now distinguish
one and two remaining calls with and without a read split. New private
checks exercise operation 9, invalid ordinals, an exhausted call counter,
nonwrites, an empty leaf, exclusive creation mode, cancellation without
ownership, EMFILE and ENFILE handling and exact and overflowing byte
windows. A one-byte sentinel detects a short output loan. An exact loan
and a sentinel after a parent component distinguish both remaining path
mutations. The regression set includes these targeted changes. This
sample covers a subset of the mutations available to the generator.

The ff3c572c6 merge replaced five API modules with store.lsrk and
renamed the files provider to Sfl. The join uses the API constants from
the new source. All 63 vendor copies match. After the change the
admission run had medians of 1,846,375 ns for Rust and 2,832,250 ns
for K. Peak process sizes were 2,277,376 and 2,260,992 bytes. These are
eleven paired samples on the shared machine. The observed spread precludes
a stable speed comparison.

## Provider order and error mapping

A scratch join appended the full API and files protocols after core to
simulate the first downstream consumer. Checking that order returned
`[LSR0114] invalid constant FH_SAVED. expression does not match the declared constant type`
and the same diagnostic for FH_MAX_RECORD. The earlier constant-only
prefix was omitted because the complete module had been selected, but
its declarations came too late. The root now places all chosen provider
files first, in their original relative order. The same twelve files
then verified and built without a Rust tree. A deliberately absent
header constant in scratch produced the expected LSR0114 at joined
line 517, which the runner attributed to core/request.lsrk line 11.
The current eight-file release uses the constant subset only.

The eight-module root check at ff3c572c6 passed 37,049 observations
in 475 K tests on all three arms and rejected each of 143 targeted
changes. Lean approved 128 sites with 94 left at runtime. The stock
test name and outcome comparison matched all 1,187 entries, including
ignored cases. Two hourly cases passed separately, bringing the total
to 1,065. The error explorer reported 5,459 failed operations
and no findings. The number of attempted faults varies across runs.

## Cleanup lists and attempted work

The volume uses the ordered list of names created by the current call
to clean up a failure before publication. A successful rename can put
two identical names in that list. The next unlink must remove both.
K now projects the complete new ordering onto caller-owned path slots.
Its comparisons retain leading current-directory components, ignore
interior dots and redundant slashes and treat parent components as
literal path components. The adapter materializes K's selected order
as PathBuf values for Rust's volume. It repacks the whole list per
operation, so growing a large list can take quadratic copying.

An observer compared 676 pairs with Rust Path equality and recorded
nine steps using the real Names operations on temporary files. The
initial path mutation run stalled when a changed comparison caused a
component scan to return the same offset. The optimized test process
remained on that case for over three minutes. I terminated that run and
bounded both loops by the input size. Flipping the same comparison now
fails 14 tests. A new sample refused all 40 mutations in made.lsrk
without timeout.

For accounting the Rust observer captured 168 states after real or
injected operations, starting from zero, 17 or u64::MAX. K charges
the write attempt once across all partial completions. It separately
charges speculative fill bytes and run allocations and counts sync,
rename, directory sync and unlink before observing the result. All
40 sampled changes in account.lsrk were refused without timeout.
The adapter also submits stop and optional-work checks to K before
issuing the callback. Native event storage, optional medium behavior,
several primitive controls and platform calls remain in Rust.

The ten-source admission sample had median times of 1,819,084 ns in
Rust and 2,908,250 ns in K. Process peaks were 2,260,992 and 2,244,608
bytes. This measures admission only, without path handling.

The ten-module root check at ff3c572c6 passed 37,902 observations
in 499 K tests on all three arms and rejected each of 164 targeted
changes. Lean approved 162 sites with 111 left at runtime. The stock
test name and outcome comparison matched all 1,187 entries, including
ignored cases. Two hourly cases passed separately, bringing the total
to 1,065. The error explorer reported 5,459 failed operations
and no findings. The number of attempted faults varies across runs.

## Numbered file images

The original numbered test observes each file operation through Files.
K now reconstructs its in-memory files, buffered edits and refusal state
from the immutable history on each callback, using sf_step directly.
An independent Rust Files receives each call and checks its complete
answer. The adapter returns the K result, including the observed bytes.
The replay retains failures because a write that reports no space can
still change the prefix. Rust retains the call log, callback transport,
error strings, oracle and test schedules. Replaying a growing history
copies earlier bytes repeatedly. This cost limits the model to short
histories. It does not implement physical storage or crash masks.

Joining the provider's entire session brought in sf_below from masks.lsrk.
Verification reported `"ok":true`, `"lean_certify_ok":true` and
`"counterexamples":1`. The root rejected that build. The lane's
BLOCKERS.md reproduces a possible remainder by zero at the helper
boundary. That witness alone says nothing about reachability from its
callers. The two unchanged provider modules used here contain the
required disk operations. They verify with zero counterexamples.

The first adapter trial reported `` error: type `fault::Files` is private ``
at disk.rs lines 230, 244, 317 and 338. The overlay now exposes the
handle to its parent. All 18 focused tests passed with one normally
ignored case. The original positioned-fault test passed a 76-call
control and 67 injections, covering 20 host failures, 26 short reads,
10 no-space errors and 11 tears. A separate observer harvested 107
prefixes, including inventory after deletion and a tear spanning byte 512.

The first 40 mutations of model.lsrk left seven survivors. New boundary
tests cover the last valid file id and read size, an empty input at the
end of the loan, provider capacity, exact output space and overflow.
Changing the final length guard from >= to > still passed all 329 core
tests on all three builds. The equality result is already the reserved
sentinel. This case is recorded in mutation-survivors.tsv and the
overflow trap remains a required mutation. Repeating the independent
sample refused 39 of 40 changes with no timeouts. The same equality
was the only survivor.

The 13-source build passed 608 K tests on 38,009 observations.
Lean approved 220 sites and left 181 runtime checks. The eleven paired
admission runs gave median times of 1,836,042 ns for Rust and 3,149,500
ns for K. Process peaks were 2,244,608 and 2,260,992 bytes respectively.
This workload excludes reconstruction of the numbered file history.

## Parent directory after publication

Both directory sync entry points now use fh_parent_len. They borrow the
prefix of the original byte string with no normalization or conversion to
UTF-8. The prefix can be empty for a relative leaf. Root and empty input
have no parent. An independent executable checked both the staging name
and parent against Rust for 87,381 sequences of up to eight bytes drawn
from slash, period, a regular letter and 0xff. All answers matched. The
26 committed parent cases include leading and interior dots, root runs,
trailing separators and parent components. Five targeted mutations each
failed at least four tests. The 18 focused tests passed.

The 14-source build passed 634 tests with 38,035 observations. Eleven
paired admission samples had medians of 1,821,958 ns for Rust and
2,988,833 ns for K with peaks of 2,244,608 and 2,260,992 bytes.
The independent mutation run rejected all 16 changes to parent.lsrk.
None timed out.

## Coverage handoff

R6 in WORKAROUNDS.md asks for one coverage row per file. All nine
rows under core matched the lead's rows after resolving the relative
paths. The lead ledger now holds the only copies. The 101 remaining
paths have untouched placeholders until their group publishes its own
rows. In a scratch simulation, keeping both identity ledgers produced
`expected 110 coverage rows, found 114`. Retiring the four placeholders
preserved the same order, 110 paths and 50,452 Rust lines. Substituting
a probes path in the identity ledger failed the ownership check.

## Missing stage versus refused lookup

A new observer test failed against the adapter at names.rs line 945.
For an armed publication with no stale file it printed
`assertion left == right failed: stale false`, `left: Ok(())` and
`right: Err(NotFound)`. An injected NotFound occurred before the real
lookup. The shim translated both the observer failure and the negative
lookup to ENOENT. K then requested creation in both cases.

The adapter now supplies errno 2 only for a genuine negative lookup.
It forwards a synthetic refusal as a failed effect and keeps the
original error for the caller. The probe passed with a missing stage
and a stale stage, including checks of the original bytes, event count,
latch state and absence of a published destination. All 45 answers in
core/oracle/lookup.txt matched a stock Rust observation. The native
probe runs on a separate overlay after the unchanged suites. Its count
is separate from the 1,065 integrated cases. Earlier evidence predates
this additional test.

## Cargo cache isolation

A focused run immediately after the new observer probe showed 372
filtered tests instead of 371. Listing the integration workspace
revealed 391 cases including native::names::fh_core_metadata. The
extra function was absent from the integration source. Both copies
had used the same Cargo target directory. Rewriting the source and
touching names.rs still left the extra name in the executable.

With disjoint integration-target and lookup-target directories, the
integration list had 390 cases before and after the 45-observation
probe, with no extra test. Those names matched the stock suite after
accounting for the single ` - should panic` annotation that appears
in execution output and is absent from the list. The full check now
also rejects any observer case in the default file-host suite.

## Store API names at 57ddbe47c

After refreshing the provider files, verification found
`[LSR0114] invalid constant FH_SAVED. expression does not match the declared constant type`
and the same error for FH_MAX_RECORD at core/request.lsrk lines 11 and
12. Line 77 reported `` [LSR0102] unknown identifier `SA_BATCH` ``.
The provider now uses Sapi, SAPI_ and sapi_. Each of the five constants
used by core has the same type and value after the rename. Updating the
callers and the targeted mutations restored the 14-source native build.
All 67 vendored files match their providers.

## Whole files and kernel identity bytes

The K reader requests a read-only open, individual reads and a close.
It owns the destination cursor, loan size, retry decision and EOF
policy. The ordinary read probes for EOF even after a short transfer.
The identity read stops after 16 bytes or refuses an early EOF.
The adapter issues one kernel read per request, retains the byte loan
and original error, and returns only a successful prefix. The kernel
owns descriptors. Rust still stores path buffers and the completion log.
The work counters keep one logical read regardless of retries.

The observer supplied three-step Read schedules to Rust's read_to_end
and read_exact, then EOF. The 1,024 schedules include interrupts, short
results, missing files, permission and space failures. Their observations
and the private boundary cases passed all three K builds. In the first
decoder trial K reported `` [LSR0109] expected constructor field `a` ``
followed by `[LSR0105]` on line 1778. FhIo arguments must appear in the
record's declaration order even with labels.

The real-file comparison first stopped at streams.rs line 54 with
`Os { code: 92, kind: Uncategorized, message: "Illegal byte sequence" }`
on creation of a name ending in 0xff. A second attempt at line 60
reported `left: Some(2)`, `right: Some(92)` when opening that path.
An unsuccessful create and an unsuccessful open can differ. The final
check records the creation error separately and compares both the error
kind and raw errno from each read against fs::read. It exercised 35
reads and one live identity on this host, including directories, dangling
links, missing paths, a non-directory ancestor, file lengths from 0 to
65,535 bytes and 13 direct versus symlink pairs. On a filesystem that
accepts both spellings the check requires 60 reads. The live identity
check observes a 16-byte result and the tally, never equality between
independent random draws.

The byte loan uses u32 indexing. A whole file that fills 4,294,967,295
bytes leaves no byte available for the EOF probe. K closes the file
and reports status 8. The adapter returns FileTooLarge. Rust Vec can
hold larger files on a 64-bit host. The host tests cover small files
and the final boundary is tested directly with the K status helper.
Replaying all preceding completions has quadratic work in the number
of reads. Use this path only for the small metadata files read by name.

The first independent sample refused 38 of 40 changes. At exactly
16 bytes, returning zero and subtracting 16 from 16 are equivalent.
A dropped loan-limit check exposed a missing boundary test. The new
private status helper has assertions for both the last representable
prefix and its predecessor. Fourteen targeted changes failed tests.
The native join built with 15 sources, with 245 approved and 188
residual sites and no counterexample. The preflight passed 39,059
observations in 645 tests. All 18 focused Rust tests passed.
The eleven admission pairs had median times of 1,821,791 ns for Rust
and 2,272,250 ns for K. Both process peaks were 2,260,992 bytes.

On the revised reader a second independent sample refused 39 of 40.
Changing > to >= on a completed read's window still passed when the
test had two spare bytes. The updated history now presents exactly
4,096 bytes, consumes the full window and requires a growth request.
The previously surviving change fails one test. The complete targeted
set has 199 distinct changes, including this fifteenth reader mutation.

## Metadata and read observers

K requests the optional observer before issuing a no-follow metadata
lookup. It computes the distinction between an absent name and a failed
observer, including a NotFound refusal. For an observed read it chooses
whether to arm the writer, preserve the first failure or install a stop.
Rust still constructs the event payloads and holds the metadata object,
the injected callback, path and error text.

The stock observer supplied 25 metadata answers for a regular entry, a
missing entry, a dangling symlink, a non-directory ancestor and a directory.
Twenty observed reads combine pre-armed state, the ReadStops defect and
five observer responses. All 45 agreed with the integrated probe.
The 16-source native join verified with zero counterexamples, 257
approved and 190 residual sites. All 647 K tests agreed on 39,104
observations. The 11 targeted changes each failed a test. The
independent sample refused 39 of 40 changes with no timeout. The
surviving exhausted flag is consulted only for latch op 3, whereas
a read failure uses op 2. See mutation-survivors.tsv.

The admission workload had medians of 2,374,459 ns in Rust and
7,282,042 ns in K. Repeating Rust after the K measurements produced
a median of 1,834,458 ns. These eleven pairs on a shared machine
do not establish a stable throughput ratio. Peak process sizes were
2,244,608 and 2,260,992 bytes respectively.

After adopting SAPI_ in this build, the eleven admission pairs gave
medians of 1,828,375 ns for Rust and 2,863,250 ns for K. The Rust repeat
was 1,840,833 ns. Peaks were 2,244,608 and 2,260,992 bytes. One K run
took 22,778,375 ns. These figures measure the admission workload only.

The 14-source root check at d45a2a5d3 passed 38,035 observations
in 634 K tests on all three arms and rejected each of 184 targeted
changes. Lean approved 223 sites with 181 left at runtime. The stock
test name and outcome comparison matched all 1,187 entries, including
ignored cases. Two hourly cases passed separately, bringing the total
to 1,065. The error explorer reported 5,459 failed operations
and no findings. This run began before the observer refusal fix. The separate lookup probe passed on the corrected adapter.

## Exclusive creation, directory operations and barriers

The control request sequences creation, resizing, file sync, mkdir,
rmdir and directory sync in K. In a test build growth checks precede
the resize event. File sync records the event before counting a sync
in the instrumented medium. Directory sync opens its own descriptor
even if that medium will satisfy the sync. Exclusive creation updates
the work tally and made list before the event callback. A callback
error here leaves a created name but obligates a close. The caller
receives the descriptor only on success. K distinguishes borrowed
and owned handles on cancellation and preserves an earlier failure
when dropping a descriptor. Rust still holds handles, the event and
error payloads, test storage and OS effects.

The Rust observer collected 74 runs across the six operations. It
varied the armed bit, callback error kind, existing or absent names,
disk capacity and counted versus real sync. The first adapter cut
out the lease claim along with the metadata body. Cargo gave
`error[E0599]: no method named claim` at native/publication.rs:208
and native/mod.rs:521. The revised splice keeps claim. The focused
library run passed 18 tests with 1 ignored and 371 filtered out.
The first control history test failed at lines 2183, 2186 and 2189
with `[LSR1003] aliasing conflict on h: cannot acquire Exclusive
access while Shared lock (from 88486..88501) is active (Law 1)`.
Passing an inline prefix to each command lets K end the borrow
before the next result is written. The three builds agreed on the
new rows and rejected the first 15 targeted changes.

The 17-source join imported all 36 records. Lean approved 269 sites
and left 193 checks at runtime with zero counterexamples. The first
full replay passed 39,178 rows in 650 tests. The eleven admission
pairs had medians of 2,173,667 ns for Rust and 3,688,208 ns for K.
The repeat Rust median was 2,481,917 ns. Peak process sizes were
2,260,992 bytes each. This measures admission alone.

The independent sample rejected 39 of 40 changes with no timeout.
Forcing the callback after a successful growth check passed when
the medium and observer were always enabled together. The private
test now separates these flags for resize and file sync. The exact
change on control.lsrk line 55 fails the added test. The revised
replay passed 651 tests on all three arms. The isolated adapter
also matched the 74 control and 45 metadata and read answers.
The final admission medians for this build were 1,834,084 ns in
Rust, 2,598,375 ns in K and 1,901,167 ns in the Rust repeat with
respective first-run peaks of 2,260,992 and 2,293,760 bytes.

## Record calls on 2f0700f0

After the merge at 9a723f226, the native compiler checks types.lsrk
by itself. The probe now makes a separate module construct every
record and take a read-only copy of each record. The root also
constructs each record and checks every returned field. The 72 public
calls and all 273 fields passed on optimized native, ASan/UBSan and
Pilot. A separate wasm32 build returned true from each of the 36
read-only probes, checked through both the status and the result byte.
An initial native run outside the normal driver failed to link with
`ld64.lld: error: could not load TAPI file` for arm64e.x1-macos.
Using the existing Darwin compiler driver resolved it.

The same experiment with an edit parameter gave LSR0203 on every
record. Public functions taking an arena also give LSR0203. The
join retains the shared private helpers and these mutable calls.
The earlier explicit-target workaround is obsolete. The extra
wasm32 build of the full K sources failed on the disk provider with
`<stdin>:1559:30: error: unknown type name 'LaserArena'`. The one-file
reduction without any import failed at 1322:5 on the same type. See
the lane BLOCKERS.md for reproductions. File-host itself is Unix only.

The 17-source native join built without a Rust tree on the new
compiler. The new admission medians were 1,828,834 ns Rust, 3,177,250 ns
K and 1,880,125 ns Rust repeat. Both peaks were 2,260,992 bytes. The
independent repeat on control rejected all 40 changes. The prior
feature check with powercut-native and profile-reads compiled the
adapter with seven dead-code warnings. The repository checks passed
all 22 budget tests and checked 1,538 references before the merge.

## Independent ledgers and read integration

The lead coverage file holds only the nine owned paths. The 101
unclaimed rows are in pending.csv under the same schema until another
group publishes them. The gate rejects duplicate paths and checks the
full 50,452-line inventory. The 15-source integration on 378c10b8
passed all 645 K tests and 39,059 observations. All 199 targeted
changes failed. Both Rust suites matched the original names and
outcomes on 1,187 entries. The two additional cases brought the pass
count to 1,065 with 122 remaining ignored. The hourly explorer injected
5,459 failures and reported zero findings. Only the four expected
production paths changed in that integration. The 514 other store
files matched the pin.

## Streaming beyond one byte loan

The earlier whole-file read adapter kept the full completion history.
The new fh_stream_step takes only its previous effect and one result.
K advances the u64 cursor, sets the next window, retries interruption,
preserves the first error and orders the close. The host issues one
read into initialized storage. It retains the file and resulting Vec.
The work tally still counts one logical read. The same 1,024 Rust
schedules now check both the original small-loan interface and the
constant-size frame. The private cases cross 4 GiB and wrap the u32
effect index without allocating a file of that size. The real-file
comparison adds a direct read and symlink read at 1,048,583 bytes.
A synthetic cursor is weaker evidence than a real multi-gigabyte read.

The 18-source build on 2f0700f0 approved 284 sites with 194 residual
checks and zero counterexamples. The replay passed 652 tests on all
three arms and 39,178 Rust observations. Thirteen targeted mutations
failed. The first independent sample rejected 38 of 40. It missed an
overflow test at exactly the last u64 position and an interrupted
identity read with an inconsistent 16-byte cursor. Both new boundary
cases reject the corresponding change. The paired admission medians
were 1,831,000 ns Rust, 3,015,875 ns K and 1,833,458 ns Rust repeat.
The peaks were 2,260,992 and 2,244,608 bytes respectively.

## Independent path and adapter checks

The path generator runs in a separate test workspace against the
original tally, name classifier and Rust path operations. Seed
0x903ba88726721f41 produced a million pairs with arbitrary bytes, all
256 single bytes, long names, dot components, repeated separators,
embedded controls and decimal and incarnation boundaries. The run
compares staging paths, parent prefixes, equality, file classification,
counts and the effect on the ordered creation list. It agreed on every
case. These are lexical path comparisons. They do not claim that a
filesystem will accept a given spelling.

The first omission probe stopped with
`AssertionError: ('native::names::fh_core_names_vectors', ...)`
even though its Rust test passed. The expected rows omitted the
70 class observations. With the complete rows it stopped with
`AssertionError: {'fh_draw_valid'}`. The ordinary store tests use
seeded identities, so they bypass validation of a live random draw.
The isolated audit now checks an unseeded identity, a positioned write
against FileExt and replay limits against stock observations. It
instruments a disposable binding at the real call boundary. An early
return leaves the K call marker absent. The unchanged Rust suites
receive the normal generated binding, with no marker or bypass.

The root coverage file now contains only the nine lead rows. Pending
paths remain visible in pending.csv and in the combined inventory.
This keeps other writers' paths outside the coordinator's graded ledger
until they publish their own evidence.

The strengthened audit rejected 28 omissions. Twenty-six changed
a result or a test verdict. For fh_service_default an all-zero
substitute is the correct initial projection. The live draw was valid,
so always accepting it also left the outcome unchanged. In these
two cases only the missing call marker rejected the bypass. The
independent K cases separately check both invalid halves. The
repeated sample on stream.lsrk rejected 40 of 40 changes without a
timeout. The separate path run on the 18-source library matched
87,381 exhaustive short paths, one million generated pairs, 37
file reads and one live kernel draw.

The 16-source integration began on 378c10b8 before the compiler
rollout. It passed 39,104 observations, 647 K tests and all 210
targeted changes. The runtime adapter preserved all 1,187 default
Rust outcomes. Two more cases passed explicitly, including 5,459
injected failures with zero findings. The isolated probe matched 45
lookup and read observations. This is historical evidence because
the compiler was replaced during that check.

## Additional freestanding replay on 2f0700f0

The full Unix implementation failed to build for wasm32 because
LaserArena was undeclared. Excluding the numbered file model and
the two arena-based provider modules still left a release linker
failure. The exact error ended in `undefined symbol: __multi3`.
The original plain `a*b` probe now links. A low product followed by
the guard `b<=18446744073709551615/a` in the shape of fh_ratio still
reproduces the error. The lane BLOCKERS.md contains both reductions.

With optimization off, the other 15 production sources ran as a
freestanding module in Node.js. The additional check passed 543
tests with 39,071 observations. It asserts both an ABI success and a
true output byte on every export. The 107 model rows remain mandatory
in the native replay. No Rust or JavaScript substitute implements
the missing disk-model behavior in wasm. The extra check ran without
a Rust tree and is recorded separately in wasm.json.

## Control integration on 2f0700f0

The 17-source root run used digest
`16730fc3bebed1aa1e6dded9fef80675a99b8579da035b4fcd592194cac8f1cd`.
It passed all 651 tests on 39,178 observations, rejecting 226 of 226
targeted changes. It compared 35 file reads and one kernel identity
and matched the extra 45 lookup and 74 control observations. The
integrated file-host and SQLite suites matched all 1,187 names and
outcomes. The two hourly runs brought the total to 1,065 passing with
122 still ignored. The explorer counted 5,459 injected failures with
zero findings. The suite workspace preserved all 514 other store files
and the 51 registry versions and checksums in the projected lockfile.
The streaming adapter is a later change.

## Provider refresh at aa1a78cb3

The merge added four SQLite files including its compiler reproducer,
six web D files and three web E files. All 80 sibling copies match
byte for byte. The 18-source core root and shared schema after the
merge also match the in-progress combined run byte for byte. None
of the new provider files is an input to an implemented core method.
The updated delivery guide retains one request per effect, with K
choosing flags, interruption retries and directory cleanup order.
Host handles remain bound to frames. The streaming reader uses the
same outstanding operation rule with a fixed-size cursor.

## Integrated read cursor on 2f0700f0

The final 18-source check ran in an isolated copy while the previous
control run finished. The native implementation, schema, fixture,
adapter, tests and benchmark inputs were compared byte for byte with
the worktree. The optional wasm command and 13 new unused provider
files arrived separately. The native source digest is
`2f0a186501f0d9c3a982541669ae5e0b018b7c62deea9a984b051f1907136bbb`.

The native root passed 72 cross-module record calls and 652 K tests
on all three arms with 39,178 observations. All 241 targeted changes
were refused. The Rust suites passed 1,007 and 56 tests respectively.
All 1,187 default outcomes matched stock by name. The two extra
hourly cases raised the total to 1,065 passes with 122 ignored.
The explorer injected 5,459 failures and found zero violations. The
observer, million-pair path and 28-entry omission checks passed in
the same run. The earlier ledger simulation rejected a duplicate
with `expected 110 coverage rows, found 114` and rejected a probes
path supplied by identity. Retiring exactly the four identity
placeholders in that simulation preserved the complete inventory.

No additional file-host group or request appeared through aa1a78cb3.
The lead ledger retains two complete sources, two partial sources
and five replayed test files. The 101 waiting paths stay at rung 0.

## Direct checkout verification

The full ./check.sh rerun in the committed checkout at 61e3b747f
completed successfully after the provider refresh. It regenerated
both native evidence files byte for byte, including the 1,065 Rust
passes, all 241 mutation failures and 28 detected omissions. The
standalone build and ./check.sh wasm also passed without a Rust
checkout. The latter regenerated wasm.json byte for byte. Rustfmt
passed on all Rust scaffolding. The repository checks passed 22
budget tests, issue format and all 1,673 references.

The last synchronization at 04:45 Pacific on December 15 still
pointed at aa1a78cb3. There was no file-host group directory beyond
core, no outstanding request under For the lead and no additional
file-host branch visible in the fetched refs. These observations
cover published work only.

## One writer for successive groups

The lead now takes the open rows in dependency order. Each claimed
group has its own coverage, evidence and standalone runner. Core moved
its nine rows to its own directory. A combined build checks for name
collisions and stale assignments, while group integration isolates one
set of replacements at a time. This distinction matters when test names
are repeated across runs. Do not add test counts to estimate unique
cases. The group harness compares a sampled call from each test thread,
so the ledger keeps a test file at zero if even one case lacks evidence.

For ancestor publication I initially tested individual predicates.
A mock filesystem around the original private Rust method allowed a
stronger comparison. Supplying a prefix of completions exposes the next
operation, including the rollback rename on sync failure. The committed
vectors cover both possible rollback results. The adapter uses a real
directory and leaves error text in the retained host error. The oracle
models the compound stage and marker calls as single operations. The
nested operations still execute in Rust.

The first handles sweep left two retirement mutations. Returning the
allocation when allocation and physical length are equal has identical
behavior to returning the physical length. The other change reduced
the injected byte cap from u64::MAX by one. I added synthetic lengths
giving exactly both totals to the private Rust volume and the K replay.
The smaller cap then incorrectly syncs before unlink at u64::MAX.
The normal implementation must still sync the oversized file afterwards.

## Integrated measurements beyond core

The group runner inserts a TLS call marker immediately after a successful
K return. It records the first invocation per function per test thread.
Rust recompiles the selected private expressions and evaluates the saved
inputs before K replays the observations in optimized, sanitizer and Pilot
builds. The resulting count is a lower bound on the number of different
calls. It cannot show that a test covers a specific branch. That evidence
comes from the differential corpus and mutations. In particular, the
held request boundary enters debt directly. Its proof is the runtime
fh_light witness in the core omission audit.

The first recovery probe failed to compile. Rust reported E0308,
`expected u64, found bool`, and E0382, `borrow of moved value: id`.
The comparison had hidden the expected file id behind the expected
boolean result and the recorder had hidden an id behind the trace
filename. The entry now names the two inputs file_id and target_id.
No host result changed.

## Volume rounding on 2f0700f0

The first volume verification stopped at `AssertionError: 1` on the
counterexample check. `laser verify host.lsrk --lean` reported
`[div_zero]: cannot prove non-zero divisor` in fh_volume_round.
Both callers give a nonzero power of two. Guard the helper itself
and use wrapping arithmetic for release-mode round-up across u64::MAX.

## Partition carry

The first mask mutation, 4294967295 to 4294967294, survived with
`"passed":60,"failed":0` on three arms. Removing a single low bit
matters only if the product crosses a 64-bit boundary. The suite now
brackets the first fifteen boundaries of multiplication by 315,
independently of the random stream. It also runs both public Rust
partition functions against the complete adapter on generated text.

The first integration then failed with `error[E0425]: cannot find
function name_hash in this scope` at native/publication.rs:219.
The long-name fallback also calls this private helper. A bounded
iterator adapter now sends its unframed bytes through the same
K multiply with the format offset as the incoming state. Generated
tests compare the fallback too, including lengths 254 through 259.

## Pin change during integration

While the fill, volume and native integrations were in progress the
shared compiler changed from 2f0700f0 to 9d7587d8. The fill gate passed
both suites, then refused to stamp this mixed run with
`AssertionError: inputs changed during check`. The outstanding
joins waiting for the old compiler were retired. Discard the mixed
runs and regenerate the evidence under the new compiler.

## Update 4 wasm replay

The original arena-free replay still passes on 9d7587d8.
`python3 -B checks/wasm.py` additionally builds the whole core with
vendor/faults and the arena model on freestanding wasm32. All 107
previously omitted observations now run. The old unknown LaserArena
error is resolved on this host. No storage export is accessed by name.

## Rechecking nested Rust test modules

A trace initially credited tests/native_collection.rs for both
local tests. Its include also loads collection/tests/acceptance.rs.
The native collection binary ran 302 cases and ignored 23. The
coverage row is now untouched. checks/trace.py rejects a local-only
claim for an included suite. The separate include in joined_memory.rs
supplies measurement helpers, with no tests of its own.

## Final integration on 9d7587d8

All twelve standalone runs used the new compiler and the original
Rust pin. The build records the compiler digest. The joined root check
used FH_RESUME=1 after all standalone checks had written local stamps.
Stamps are outside the checkout. In addition, checks/overlay.py ran
the replacements together. Its 83 non-core binding markers and 1,013
passing file-host tests include the powercut guest's own cases. The
files and descriptors targets with observe passed 63 cases and
ignored 52. The separate SQLite dependent passed 56.

The independent sweeps over all 16 non-core K implementation files
refused 559 of 572 changes. Each of the 13 survivors is an equal-value
branch documented in its group's mutation-survivors.tsv. All results
repeated on 9d7587d8 for files first checked on update 3. The original
core sweeps span several revisions. Their non-equivalent survivors
are guarded by the targeted changes in oracle/mutations.tsv and
core/oracle/mutations.tsv. Keep those samples separate from the
510 targeted changes in the twelve default gates.

The full arena replay and the smaller original wasm check pass on
this Mac. The optimized full core build on 9d7587d8 still gives
`wasm-ld: error: undefined symbol: __multi3`. The two-line guarded
product in the lane BLOCKERS.md gives the same result. This limits
the supplementary release wasm target. The native release, forced
checks with sanitizers, and Pilot all passed.

All coverage tables preserve the file list from the assignment.
The 24 replayed rows include the test-only frontiers.rs under
native/explore_tests. Per-group test traces are available with
checks/trace.py. Missing platform evidence and remaining owners
are described in the group notes and the lane BLOCKERS.md.

## Compiler update 6 and shared ownership

The dependency graph in SEAMS.tsv comes from the partial production
rows. A line can wait on several owners, so summing the column double
counts work. The 43 rows describe the original 18 partial files. Names
was first with 6,046 lines in 13 files. Every named group is assigned
to the lead. The new declarations live in shared modules alongside
their private tests. The original 36 records remain byte-identical.
A borrower imports nested records from the same defining modules as the
owner. oracle/links.py stages those files without rewriting their bodies.
The shared tests run together to catch conflicts between imports.

The first adoption replaces src/native/retire.rs in scratch. The
outstanding list, its byte offsets, accounting, effect ordering and
failure transitions now live in K. Four names can be outstanding
normally. The fifth seeded slot cannot be discarded or merged with an
earlier one. A barrier for a staging operation may carry another
operation's unlink. The armed barrier requested by retirement has a
different observation. The driver therefore presents the exact original
path loans to K, even after an unsuccessful operation. A short
destination asks the host to grow the loan before attempting the unlink.
An unsuccessful unlink never appends a row. A failed barrier leaves prior
successful removals in the journal.

checks/retire.py compiles the pinned method and the actual adapter in
separate Rust modules sharing one recording host. After each call it
compares the result, attempted effects, held bytes, visible names,
lengths and counters. It regenerates 525 snapshots and checks the
committed bytes. The history replay also runs on wasm32. One million
generated paths exercise slash runs, dots, parents, non-UTF8 bytes
and nonzero loan offsets against Path::file_name. Observer strings
use Rust's lossy conversion after K has selected the leaf. The five
runtime calls each have two independent negative controls. The first
returns before the generated call. The second invokes K but replaces
the return value. Each must fail the comparison at a recorded step.

The initial source sweep accepted a sixth row contract, a missing
invalid-operation guard and writes to an unused fifth slot. ABI tests
now require status 4 for invalid loans and check unused storage in the
retry path. checks/deny.py deliberately tightens both halves of the
valid full-loan boundary and removes the bad-frame guard. These changes
must each produce an assertion in a journal replay. The independent
sweep results and equivalence arguments live in shared.

On 335a4d45, running the standalone scalar falsifier on the imported
test graph printed the following diagnostic.

    FALSIFIED (confirmed bug via Pilot PBT) test_fh_name_session: inputs=[] -> Unsupported("cross-module call `names_open` requires PilotState::new_program")

The root check was red at the original zero-counterexample assertion.
The minimal two-file example is recorded in the lane BLOCKERS.md.
The check retains every diagnostic in the test count and permits
only that specific unsupported-call result in test and refusal probes.
The graph-aware Pilot arm, optimized native arm and sanitizer arm still
have to execute every positive example successfully. The production
join and each production module require zero counterexamples. The
optimized wasm32 replay also links on this pin. The previous __multi3
failure on 9d7587d8 is historical.

A sweep on the staged pending set changed the insertion loop from
`i-=1` to `i-=0`. The wasm32 process stopped making progress. I stopped
that mutant, bounded the shifts by the original row count and reran
the changed module. Its new sweep seeded 38 changes, with only the
duplicate-key comparison surviving. The same bounded loop is used by
the later sorted insertions. The mutation driver also imposes a
30-second bound on each Node sample. The joined replay has no such
timeout. Capacity probes now allocate tiny arenas to test the first
failed insert and rollback. The survivor replays also cover first-call
versus retry state, range settlement, failed receipts, the u64 generation
limit, a zero-length edit range and the final permissible block boundary.

The update 6 run of all twelve groups completed before publication.
The first four joins passed under 335a4d45. During the fifth join
the active compiler changed to 3214567e. The input digest check
reported `Running core/check.sh` instead of reusing its result.
That mixed-pin job was terminated and the new run started with fresh
group checks. The original sweep counts are kept with their compiler
identity. The first repository check also printed
`LLP references and metadata: spawnSync python3 ETIMEDOUT`.
The standalone validator passed and the unchanged gate completed in
26.31 seconds on retry.

## Rechecking under 3214567e

The original group runners already called laser test on a single file
and required a successful exit, ok, the expected count and all three
arms. The new entry check reads version 2 results and requires every
named file to complete in order. All 1,773 cases across the twelve
positive replay files passed in one invocation. The parameterized
private guest helper formerly called test_record is now probe_receipt
so the new compiler recognizes only the zero-argument test entries.

All twelve independent checks were repeated under 3214567e. The
separate overlay also rebuilt under this pin and recorded all 86
additional bindings. Among them, the successful first calls per test
thread for retirement_step, retirement_event and retirement_at numbered
58, 349 and 7 respectively. The same test may exercise several
bindings. The negative controls in checks/retire.py demonstrate
that suppressing the calls or discarding the answers changes behavior.

The previous summary refused an intermediate workspace with a staged
entry_map and no result for it. Restoring the last checked set passed.
The summary now permits an open suffix of SEAMS.tsv while still
requiring exactly one history record per checked interface and full
agreement with the module list in the evidence. The completed ledger
has no open suffix. Shared proofs can be reused with FH_RESUME only
for a matching source, transitive graph, proof driver, compiler and
Lean checker. A full clean check starts with no proof cache.

The update 6 sweeps sampled 1,530 changes in 45 implementation sources.
Twenty previously accepted changes are reproduced by
checks/regressions.py. The journal boundary driver covers two more,
with both comparison sites on the same line checked independently.
The remaining 14 have equivalence arguments in
shared/mutation-survivors.tsv. For the 14 sources with changed tests,
the second sweep in shared/rechecks.tsv rejected 538 of 543 changes.
Its five equivalent cases are already in the first ledger. The two
samples overlap and are counted separately.

The web crate now exports SwIo. The added cross-crate test lends its
row to the original web request and answer functions. A nine-byte
read beginning three bytes before 4 GiB returns seven bytes, then two.
The file-host trace advances by the completed count and records the
second extent at 4 GiB plus four. The native, sanitizer, Pilot and
wasm32 results live in web-io.json. The web provider keeps ownership
of the row and operation payloads.

## Checked header selection on 3214567e

The native slot check and legacy search need different filters and
the same read order. I used the published header_accept with a single
decoded slot at a time. A host that eagerly read the whole file before
calling the filter could report a later read error after an earlier
match. The K controller asks for one offset at a time. A history can
contain an open and at most seven read completions. The original Rust
method supplies the next request or the terminal answer in the oracle.
The mock file takes decoded words. It makes no claim about the web CRC.

The new 168 fixed prefixes and one million seeded inputs cover both
policies, including unsupported versions, invalid headers, missing
files, errors, and slot exhaustion. The omission control bypasses the
generated binding. Seven targeted changes test opening, failure,
acceptance, result, count and offset. A separate sweep on header.lsrk
rejected 39 of 40 changes. The surviving change is equivalent over
all valid prefixes as detailed in identity/mutation-survivors.tsv.

The integration kept the native log version check in K. It observed
four first calls to that check and 405 to the new slot controller.
The two Rust test files remain unclaimed. The standalone trace covers
27 of 30 literal declarations in account_tests and 24 of 26 in next_tests.

The combined check found all six direct r4_tests.rs test names among
the successful header dispatches. In the identity trace, the old
three-slot test recorded only the initial request with an empty
completion history. That request does not demonstrate an independent
K replay of the old layout. Its row stays untouched.

The new root check ran on 3214567e after a fresh standalone run in
each group. The joined wasm digest includes the additional tests and
controller. shared/adoptions.tsv records the link to the unchanged
publication snapshot. The web provider gained pins, pointers and
valuing. All 145 provider files matched and the 36 frozen records
retained their digest. The repository check exceeded its budget on
four attempts at the reference scan. The scan passed independently.
A subsequent complete run passed in 27.32 seconds with the same
60-second limit and the same checks.

## Publishing a durable head

The recovery join now imports resolve_class and resolve_take to select
the scratch slot. The K caller needed direct imports for both
PendingClass and its nested FhResolution. The first two builds stopped
at LSR0203 for the missing types. The frozen schema did not change.
The verifier approved four sites and kept checks on the generation sum
and byte offset product. K uses no heap allocation for the controller.
The adapter holds the web image and the borrowed layout across effects.

The original heads.rs and the replacement run against the same
recording volume. Every generated case compares the state after an
attempt and again after retry. The recording codec distinguishes the
root layout from the hydrated layout and includes a payload field
which the head update must preserve. The comparison includes the
position and contents of failed writes. In particular the durable
slot is allowed to change after a successful barrier even if the
witness fails. The pending class survives that failure. A failed
barrier leaves the initial written slot visible without publishing
it as durable. The test host models the web codec boundary. It does
not compare the entire encoded image. The integrated tests use the
real codec and filesystem.

The K scalar fixtures include absence, exhaustion at both generation
limits, every failure prefix, and ties and exclusions for the spare
and witness. The separate kmutate run on publish.lsrk rejected 40 of
40 edits. The repeated heads.lsrk and open.lsrk runs rejected 39 and
37 of 40. The surviving edits are still the four equality cases in
recovery/mutation-survivors.tsv. The admission benchmark remains the
crate baseline. No timing comparison for the additional calls across
the publication boundary has been made.

## Loading the slots file

The volume check selects the three supporting constants and the
sw_slots_length declaration verbatim from the vendored web sources.
The module is small enough to check in isolation. Both the combined
and volume checks reconstruct the same text from those sources and
require byte equality. It has no private copy of a record. The Rust
oracle compiles the provider's original slots_length operation and
checks the damage text.

K limits the first read to 28,672 bytes without narrowing a larger
length. A version error precedes an invalid length. Exactly 24,576
bytes gives UnsupportedFormat with version 4. Sizes one byte either
side give the invalid length error. The epoch check distinguishes a
request for the maximum value from selecting a successor at the
maximum. The web provider still validates implicit epochs. The adapter
calls the existing version scan, web decoder and host and retains
the resulting opaque slot and layout. K allocates no storage for
these four decisions. The read buffer is still in Rust.

The first trial ran the group comparison and the three test arms in a
disposable copy. kmutate rejected 30 of 32 changes to slots.lsrk, all
40 sampled changes to volume.lsrk and all 18 available changes to
shared/sw_length.lsrk. The two equivalent cap comparisons are in
volume/mutation-survivors.tsv. Use the volume replay for the provider
fragment as well as the two group sources.

## Numbered charge and held slice bound

store/held.lsrk imports the unchanged web-host rate. The standalone
check pins it to the vendored module. The Rust reference uses its own
BASE, PER, THIRD and rate from store/web-host/src/debt.rs and the
original u128 calculation in file-host. Only the integration copy of
the path-included Rust module changes. The regular store supplies
size to the K price calculation. The observe path supplies the peak
size and the backpressure limit for the full bound.

One MiB contributes 256 whole units. Decomposing the limit into
4096-byte units and a tail leaves at most 4095 bytes to multiply
before rounding. Even the maximum rate, 10 plus u64::MAX divided
by 11534336, leaves room for the rounding addition. Subtract the
rounded charge and two last calls from u64::MAX before checking the
whole-unit product. Only a product that fits is evaluated. This
keeps the exact result even when adding a MiB to the original limit
would overflow u64. The calculation has no allocation. The live
debt ledger, peak size and web handle remain Rust state.

The generated comparison includes the last representable input and
both neighbors at many rates. The independent store replay rejected
26 of 27 edits to held.lsrk and 39 of 40 edits to store.lsrk. The
surviving changes return the same result at u64::MAX and at the
replay limit respectively. See store/mutation-survivors.tsv. All
five edits to shared/wh_rate.lsrk failed the store replay. The
admission benchmark does not time this path.

## R4 layout observations

The earlier identity trace established an open request only. The
volume integration now records fh_load_layout on every direct test
in r4_tests.rs. One test supplied 24576 and a successful version
scan. K returned 65540 for UnsupportedFormat version 4. The other
five supplied 28672 and got zero. The volume check compared the
captured results with the pinned Rust operations and replayed all
591 distinct observations on three arms. checks/trace.py native
verifies the six test names, arguments, results and passes in both
suites. native/r4.json binds them to the two group reports. This adds
one replayed test file. No other ownership claim follows from those
calls.

## Mutation names

The first combined store audit found 38 rejected edits in the
command log and 37 keys in the result. Two edits shared the label
flush. The earlier check exercised the worker flush condition and
the new one changed the flush charge by one 4096-byte unit. The
second result replaced the first in the report. The new label is
flush_units. checks/summary.py requires a unique label for every
row of each group mutation table beyond core and checks the set
against the report. Core has separate generated mutations.

## Combined replay after the three integrations

All 151 provider sources match the merged tree at aa4e82d684. The
compiler remains 3214567e. The new recovery, volume and store checks
each passed file-host and SQLite. The final FH_RESUME=1 ./check.sh
repeated the native join, shared tests, retirement differential and
optimized wasm32 replay. It verified eleven standalone results by
fingerprint and ran store again. Both flush mutations have separate
results. The worker condition failed 2 checks and the whole-unit
charge failed 20.

The shared production modules and the 39-source join have zero
reported counterexamples. Lean approved 342 joined sites and kept
242 runtime checks. The separate fixture has the same 58 unsupported
scalar cross-module calls as before. All 83 shared tests ran on
three arms. The Rust-free build and the full check agreed on 1,724
wasm32 tests and 41 expected refusals over 47,059 group vectors.
The simultaneous Rust integration reached 97 additional bindings.
The strict fill case called the bound branch in the observe suite.

The [report](REPORT.md) gives the full counts, measured admission
baseline, live Rust owners and host limitations. The file-host port
remains experimental.

## Checking the dispatch and the answer separately

An entry marker proves that the generated binding was reached. A
wrapper could still ignore its answer. In the scalar group comparisons
the generated binding now also supports a separate negative trial.
After K succeeds on the first recorded sample it inverts the returned
boolean or integer. The ordinary bridge must forward that changed
value. The Rust comparison must report a mismatch for that entry and
input. A crash, an omitted-call assertion or a successful Rust fallback
fails the trial. The omission and changed-answer cases run directly
without replaying earlier generators on the way to the chosen sample.
Neither switch is enabled in the positive comparisons or integrations.

The first isolated store probe used a fresh scratch root. Creating
its child failed with FileNotFoundError. The runner now creates the
parent as well. With the root present, all ten altered store answers
were caught. The new v2 checks inspect each test report for one
complete entry at the specified path, including negative runs.

## Fixed-vector mutation results

A sweep uses the generated fixed tests after the unmodified program
passes. It stops on the first surviving targeted edit. Only the
positive comparison runs the seeded Rust generator. A group can reuse
its targeted edit results when the source, vectors, scripts, test
programs, vendor files, host, compiler pin and binaries match. The
result digest also covers the counts by mutation name. The separate
independent kmutate samples retain the pins of their original runs.

A scratch test changed each of the source, imported K, vendor, vector,
script, generated test and compiler inputs in isolation. Each change
invalidated the result. Edits to the counts and digest also forced a
fresh computation. Restoring the inputs allowed reuse. The explicit
force flag overrode it. The group workers have separate Cargo targets.
Two Unix file locks limit concurrent mutation runs within the root
check. Its collection order is the order of GROUPS.tsv.

## Repeating the admission comparison

With the same 579 inputs and 592,896 admissions per arm the previous
medians were 1,820,833 ns for Rust, 2,804,667 ns for K and 1,822,958 ns
for Rust again. Both peaks were 2,260,992 bytes. On the pre-ledger run
the three medians were 1,763,417 ns, 2,293,167 ns and 1,767,417 ns.
The new peak measurements were 2,277,376 and 2,260,992 bytes for
Rust and K respectively. There were long outliers on both sides.
The admission code is unchanged. The variation across samples makes
this a baseline for the shared host only.

## Full check after the steering refresh

The lane still supplied 3214567e. The integration branch and provider
files had no changes. FH_JOBS=4 FH_RESUME=0 ./check.sh ran every group
and all 46 shared module proofs. No targeted mutation result was
reused in that run. Every group kept its previous Lean counts, replay
count and observed input count. All 94 scalar binding comparisons
beyond core rejected the deliberately changed answer. The 122
omission checks include those same bindings and 28 core calls.

The separate checks/mutation_inputs.py run regenerated the joins and
fixed tests without compiling Rust. It matched all 556 recorded
mutation results. checks/entries.py ran all 1,910 tests in a single
v2 invocation. Both staged consumers for the imported web functions
also passed their fixed vectors on wasm32 and the three test arms.
No implementation K or committed fixed vector changed in this
refresh. Fresh runtime observations changed some replay digests.
All twelve match their new reports. The independent kmutate
observations retain their original scope. A build in a fresh target
with RUST_TREE absent from disk reproduced the shared results,
proof counts and wasm32 digest.

## Web-host debt from 9103dc16d5

The web-host lane published its debt, pool, worker and session code.
The store now joins the complete debt module from that provider and
the unchanged web types file. SwPace is private to the joined source.
Its type is defined once. The group also reads the API entry-header
constant from the vendored store source. The existing joined build
already takes that constant from the same provider. The previous
wh_rate import works in both hosts. File-host imports web-host only
for debt. It uses the production seed in both test and release code.

The K ledger uses 14 words per handle. The adapter lends these words
to wh_debt for open, charge, refusal, range and payment. No loan
survives the call. The adapter has no code to calculate debt or
select a worker state. wh_query uses the same words. The share path
takes the final entries in Batch order, including deletes. The pinned
Batch constructor limits the entire submitted batch to four MiB,
so each length fits in u32. The bridge checks that conversion. K
adds the header and computes both bounds. Rust still owns the web
handle, its Pace readings, visitor and admission callbacks, pending
batch, refusal payloads, ledger storage, service cells and dispatch.

The differential compiles the original debt.rs and the file-host
adapter in the same program. It takes the actual API crate source,
Pace and its FULL constant from the pin. The Options projection has
the two fields read by share. The test adds a read-only projection
of the original private fields. Each case checks both the opaque
ledger and owed and state at zero, 4096 and 4097 bytes. The original
and replacement use separate state. The generator includes a key
overwritten in the batch, a delete, zero and maximum bounds, changes
in file size and payment at the unit boundary. It includes refused
work, Busy and file failure. It compares 1,000,016 transitions
across 62,501 batches. The first 32 histories and the last supply
528 fixed snapshots. Each of four direct bindings is suppressed and separately
given a wrong result or edited word. The check requires the ordinary
Rust comparison to identify the discrepancy.

The generator covers the file-host production seed. The web-host
test-only controls belong to that provider. File-host does not
expose them. Histories model monotone commit and maintenance counts
with bounded per-call increments. They do not establish equivalence
for arbitrary invented counters or overflows outside that domain.
The earlier admission microbenchmark does not measure this path.

### Credit earned before a charge

The first independent store sweep raised an assertion on five changes
to vendor/web-host/debt.lsrk. Four disabled provider fault modes with
nonzero seeds. The fifth disabled the branch at line 91 that banks
half of free maintenance. The 512 fixed snapshots did not distinguish
that change. The final history now opens an empty ledger, starts
work with a range, writes 4097 bytes with more work outstanding, then
charges 4096 units at rate 11. The reference recorded 2048 units
ahead and then zero, with 43008 owed. The 16 new observations leave
all the previous histories intact. Two targeted edits disable
credit or increase it on spending. The first repeats the surviving
change exactly. See store/oracle/mutations.tsv.

An early import of mutate in the sweep helper resolved to
oracle/mutate.py, replaying the core boundary vectors and then
failing with `AttributeError: module 'mutate' has no attribute
'consumer_files'`. That temporary replay briefly overlapped the four
scheduled runs. The helper now resolves checks/mutate.py first
and acquires one of the two sweep locks.

### Independent sweep and benchmark after adding the history

The independent check refused 36 of 40 edits to the web-host
debt provider, 39 of 40 to store, 26 of 27 to held and five of
five to the rate. No edit timed out. The four seeds and two
arithmetic equivalences are in store/mutation-survivors.tsv.
The root check verifies the recorded graph and results on this
compiler. The stock standalone suites reached open, charge, read,
payment and both queries. The driver also exercises refusal, entry
accumulation and share. The targeted check caught all 56 edits.

The repeated admission benchmark on 3214567e measured 1,819,500 ns
for Rust, 2,399,042 ns for K and 1,819,750 ns for the Rust repeat
over eleven samples of 592,896 calls. Both processes peaked at
2,260,992 bytes. The large outliers include 24,970,250 ns for K
in round 9 and 13,051,333 ns for Rust in round 8. These results
do not measure the browser ledger.

## Directory decisions and cross-group test coverage

At Exact3 fa6a2bcc, a staged ancestor can contain one unexpected
entry followed by an iterator error. An early refusal for the
unexpected entry changes the public result. The first error instead
wins. Even a None reply requires the second read. K now asks for
both reads, stops at the first failed completion and decides whether
the marker makes foreign contents acceptable. The adapter retains
the real io::Error and performs only the requested reads. The reference
substitutes unit for the unread DirEntry value. It uses the pinned
method body, including next, transpose and error conversion.

The 26 prefixes cover both marker values and every combination of
zero, one or two completions. For all 18 two-reply inputs the driver
also compared the actual adapter with the original method, including
the error text and number of iterator calls. The first sweep found
two occurrences of the header mutation's text after the new reads
landed. Selecting the entire original header branch removed the
ambiguity. The new run rejected all 32 targeted edits. The independent
identity sweep rejected 144 of 145 edits. Its surviving change is
the original header count equivalence in identity/mutation-survivors.tsv.

Native now lends either the absent-name bit or a byte window at the
end of the Unix component. The adapter does not need a UTF-8 check
or a u32 cast of the whole component. K returns distinct refusals for
a missing name and a reserved suffix. The caller retains the original
OsStr and failure strings. The million-case comparison now includes
the original method and the replacement on Unix paths. It exercises
trailing separators, dot components, malformed text and suffixes on
components longer than 65,536 bytes. All 31 targeted and 40 independent
native edits failed. The [combined trace](overlay.json) also records
the missing-name result, the Account.stage result and the full
iterator paths for the two interruption points.

The two identity test files span three adapters. [Related calls](identity/related.json)
links the four sibling cases by test name and evidence digest. The
otherwise empty successor child is counted through a child launched
by the original Rust suite, with an actual path and expected view.
The original reader still checks that view. The directory replay
record continues the wasm32 digest chain after the latest shared
module adoption. Neither the native nor the identity change replaces
the surrounding lease, admission or web store.

The handles check runs the gather and range workload with 24,000
mixed and 512,000 control rows. It includes the three read workloads
and all six checked pointer tests under observe. It combines those
ten cases with 18 from the default suite, and checks every observed
input against the pinned Rust fragments. On this run all 28 cases
dispatched to K and 49 distinct observations passed seven additional
replays on all three arms. These overlap the ordinary replay.

The first full descriptor run failed in the trace writer during
the create workload. At `src/fh_calls.rs:48:139` the adapter raised
`Os { code: 24, kind: TooManyOpenFiles, message: "Too many open files" }`.
The observation itself opened another file at the descriptor ceiling.
The new [recorder](checks/deferred_trace.rs) saves the first observation
per binding in memory and writes it when the test thread exits. Only
the scratch trace sink changes. The limits and the original tests,
including both required failures, remain intact. The parent and
child then passed. The first replay reported `invalid native K module
name: .../descriptor-limits.lsrk`, one entry error and zero tests.
Changing the file name to `descriptor_limits.lsrk` produced two
passing replay functions on all three arms.

The recovery window has a restricted-visibility test function.
The trace scanner now recognizes `pub(super) fn` as well as ordinary
test declarations. The [five witnesses](log/window.json) include four
appends with a computed end of 12,288. The existing-image case makes
no append. It checks a layout length of 28,672 in the volume adapter.
Each result comes from a named passing test with separate negative
controls for skipping the call or changing the returned value.

At 6af607bf61 the provider changes were the SQLite path group and
the web layout writer's root-presence word. Both copies are byte
identical to the merged providers. Neither changes the joined file-host
code, but both contribute to the mutation hashes. With the new copies,
the independent sweeps rejected 106 of 112 store changes, 144 of 145
identity changes and all 40 native changes. The survivors are already
listed in the group equivalence tables.
