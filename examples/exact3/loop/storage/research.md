# Hourly storage study

The first slice uses the original logs module as an oracle. A test-only
child in a disposable copy invokes private filename and failed. The
input includes IDs harvested from log_tests.rs and deterministic escaped
IDs. All 37 vectors matched in each test arm. Changing the slash escape
or timeout status failed the replay. Native and Wasm each retained 7
of 26 checks. The extra capacity pass keeps a short loan unpublished.
Later stages extend the slice to filesystem and publication jobs.

A first shared-target Cargo run selected a stock executable without the
vector test and failed the one-test assertion. Refreshing the overlay's
source dates forced a rebuild. The check uses a distinct package profile
and requires newly written vectors. On this machine clang searched for
wasm-ld-21. A temporary link to rustc's wasm-ld supplied the same driver.

## File walks and publication

The next slice adds the same-volume descent decision, lock loop,
space fallback, path component resolution and postorder walk. The
explicit stack and the pending inode table share a resizable word loan.
The path resolver first copies a link target and the unconsumed suffix
past the old path, then compacts them. A separate counted copy let Lean
certify the graph after a cutpoint failure inside the traversal.

The K diagnostic search implements the literal alternatives and capture
precedence of the original regex. The display budget is in Unicode scalars.
The file cap is in bytes. Large vectors use a span around the split
and the full byte length for the notice fixed point. The original Rust
fixture still feeds the whole file through capture and reads the published
bytes. Base text validates UTF-8, number formats counts, and the landed
process policy computes tail offsets. No piece-table routine is invoked
in these modules. No code was taken from the example owners.

The combined graph approved 680 sites and left 644 checked in each
target. All 77 vectors and two private tests passed in each native arm
and Pilot. The separate storage adapter passed all eight unit cases
and all 26 integration cases. A later overlay replaces both modules.
The duplicate target panic occurs in dispatch. Two integration cases
call planning without any storage access. Preserve the distinction
between running the suites and porting their upstream dependencies.

## State, failure and replay

The first integrated graph uses a three-word capture row per command. K decides whether
to append, copy a recorded extent, write a fallback or propagate the save
error. A reusable job owns the request counter, live slots and first error
until completion. The caller initializes each new job and satisfies growth
requests without reissuing a read. No code in the K build reads Rust source.
The adapter loans are vectors. A job currently copies the input and the
host retains OS handles, error values, file names and shared file references.

Two regressions distinguished effect order from final success. The first
probe failed at test_lo_storage_cancel_commit. Before the fix a successful
rename could leave a consumed temporary file on the close stack, and a
committed record could have a zero publication count. Process those two
completions before honoring cancellation. The second failure at
test_lo_storage_read_error exposed that a batched read lost the successful
prefix on iterator error. An empty final name now carries the error to its
position in the walk. The original protocol batched these calls. The current log
adapter streams entries through the same job, as described below.

[Vectors](oracle/vectors.json) include 30 names, seven statuses, 14 excerpts,
seven file boundaries, 12 walks, six products and one space floor. The
product cases use Rust saturating_mul. The test driver adds 36 scripted
traces and 11 private tests. The traces include misuse, failures and effects
which the host cannot induce deterministically. They are specification
probes. They do not provide a Rust differential for every cancellation or
IO fault. The generated native comparison uses seed 147, exact optimized
private Rust bodies and one million sets of names, statuses, excerpts and
three-byte UTF-8 inputs. Its domain omits the full filesystem. In the
original Rust test overlay the unmodified large-output fixture checks
the actual persisted file.

The pre-update native and Wasm Lean builds each approved 764 sites and retained
653 runtime checks. All 124 tests passed on native O3, native ASan/UBSan
and Pilot. Rejecting two named faults checks the slash escape and timeout
classification. The sampled source sweep runs four changes per fragment
with seed 147. A first sweep of nine files missed a growth rule and three
message conditions. Added exact output and capacity checks caught all
four in a second probe. The probes use a 2 MiB Wasm test stack to fit
the fixed output arrays. This is sampled mutation coverage.

The ten-file sweep refused 37 of 40 in the primary probe. The additional
message tests caught all three remaining faults in separate Wasm builds.
See [first pass](oracle/mutations.json) and [boundary results](oracle/boundaries.json).
The four samples per file leave many untested changes.

## Baseline

Measured before the ownership changes below on a loaded Linux host. Report the median of seven pairs with
alternating order. Peak RSS is for the whole process in KiB. These
measurements have no acceptance threshold.

| Work per sample | Rust | K with host | Rust RSS | K RSS |
|---|---:|---:|---:|---:|
| 2,000 failed-log excerpts | 5.868 ms | 48.995 ms | 3,200 | 3,164 |
| Open and prune, 8 entries | 251 µs | 338 µs | 6,592 | 6,588 |
| Open and prune, 64 entries | 1,385 µs | 1,497 µs | 6,592 | 6,588 |

[Log samples](bench.json) time an unchanged excerpt routine before the last
capture and cancellation changes. The Rust body and the K binding run in
one optimized executable with output allocation and a byte comparison on
every iteration. The 7,884-byte ASCII log plus prefix fits the display
budget. This measures the short path. K validates and stages the bytes
in a 32,000-byte output buffer per call. The K sample range was 45.4 to
65.4 ms against 5.65 to 7.31 ms in Rust. No regex search runs here.

[Walk samples](walk-bench.json) use the original test's timer and check
work counts at both widths in one process. The test crate uses optimization
level 3 with 14 Rust and 13 adapter codegen units to separate the Cargo
artifacts. Dependencies keep their test profile. The adapter includes
projection, handle dispatch, buffer growth and result assembly. No
allocator breakdown was measured. The timer excludes fixture creation
and the excess-scan control. In two additional Rust against Rust pairs,
64 entries took 787 and 11,357 µs, then 4,519 and 338,968 µs.
The filesystem noise swamps the median difference. The log data shows
a slowdown. Retain Rust for production.

The first walk timing reader failed with `ValueError: invalid literal
for int() with base 10` because the pruning summary also uses stderr.
Parsing the final time output line let the same optimized executables
run the full measurement. The compiler link workaround in check.sh also
applies when refreshing the mutation record. Running the helper directly
without that environment failed at `posix_spawn` after collecting the
40 samples. The regular check completed the additional probes.

## Ownership changes on compiler 3214567e

The unchanged group passed its full check first with 124 tests per
arm and 764 approved and 653 residual sites per target. The first
coverage change concerned the 925-line integration suite. The published
K unit loader selects declaration files and validates unit names in
the two planning cases. The same loader handles the duplicate-target
fixture in the 275-line storage suite. Disabling the unit-name call
in the fixture fails before the expected dispatch panic. These cases
exercise shared K code. Dispatch itself remains in Rust. Linux did
not supply a case-insensitive volume. A supplemental stock and adapter
test gives the conditional alias fixture a symlink to the stale tree.

In storage.rs the old host assembled the Git command, protection rows,
lock filename, report paths, work totals and debug strings. K now does
that work. An imported LoSpan array holds the parsed fields. The K
report appends tagged bytes before descent frames disappear. The public
Rust shape still requires vectors of C strings and paths. Regenerating
the Unicode table from the pinned Rust renderer catches table drift.
The storage checkpoint passed 129 tests per arm and all 40 originals
in both configurations with 839 approved and 726 residual sites per
target. The three new functions also passed a 20,000-set smoke run
and the full million-set comparison.

In logs.rs the adapter no longer caches a directory in a Rust map.
K requests the next entry and the host holds one iterator and current
DirEntry. K orders valid records by current status, epoch time and raw
name. Mode 2 reuses the byte loan on every entry. Mode 3 keeps path
bytes and grows its sorted rows by request. OS metadata and timestamp
retrieval remain host effects. K constructs record basenames, selects
the lock and marker names and supplies the incomplete-read diagnostic.

The spool path used to copy the entire UTF-8 output into a job input.
K now asks for two windows of four and 64 bytes at u64 offsets. With
valid UTF-8 the first cut can move back by at most three bytes. The
second window covers the notice including a 20-digit count and the
three-byte maximum adjustment to a character boundary. Once the notice
length stabilizes the adapter copies at most 16 MiB into the existing
write job. This preserves the stored byte sequence. The syscall split
can differ from the original three writes. A fault at the second or
third write has no blanket parity claim.

## Evidence and its limits

The million-set check compares the original Rust name, failure predicate
and excerpt bodies. It also checks Unix debug strings with raw bytes,
lock paths and the projection of left names against Rust standard types.
Additional checks cover JSON basenames, durations before and after the
epoch, extension filtering and virtual file cuts across 4 GiB. These
last comparisons use Rust standard operations and a reference calculation
on small windows. They do not allocate a 4 GiB file or compare a million
real filesystems. The stock large-output test reads back persisted bytes.
There are no floating-point parameters in these storage operations.

The mutation records retain the original four samples each on nine
unchanged files. The original retention result is superseded. The
four changed fragments have 40 samples each. Primary probes missed
seven routing, four retention and two segment changes. The earlier
message probe missed three. Focused replays now reject all 16. They
cover capacity equalities, malformed input and timestamps tied through
the last nanosecond. One rendering mutation changed binary search
termination and required stopping the stuck process. The full check
requires a successful control and a timeout on the faulty search with
a six-second bound. The 196 samples and two named mutations leave
many unsampled alternatives.

The storage contract instruments entries discovered from the modules,
the hourly caller and the contract. A substituted Rust answer has to
pass the ordinary assertions and then fail the return witness. For
internal projections the substitution is the expected first effect
or byte sequence. [The supplemental probe](discard.json) also executes
K before discarding its answer, then changes just the scalar return in
a separate run. Each of the 14 entries rejected both. These are tests
of the binding contract on specific inputs. They cannot detect every
possible substitution inside an arbitrary future adapter. The default
floor and destination table have direct contract coverage. The other
12 entries have a negative control on an original unit case.

The parent inventory failed with
`AssertionError: ('storage', 'rows in both ledgers')`. A separate join
probe found a duplicate base_Decimal declaration. Redirecting the one
BaseJsonStep import in scratch let the 11-module check pass with the
latest storage code. [NOTES.md](NOTES.md) records both requests for the
lead. Cargo metadata has no dependent of exact-loop at this pin. The
two source files still need host-sized aggregate storage or a shared
capture owner. The three test files are replayed. There is no claim of
a whole-crate or dependent pass.

## Final run

[The full group check](evidence.json) passed on Linux with compiler
3214567e and the pinned Rust 1.100.1. Native and Wasm Lean each approved
872 sites and retained 748 checks. The separate native units loader
approved 78 and retained 45. All 137 tests passed on each of native O3,
ASan/UBSan and Pilot, including 77 regenerated Rust vectors, 36 scripted
traces and 24 private tests. The native generator passed 1,000,000 sets.
No parameter in this group requires floating-point comparisons.

Stock and adapter suites passed the same 14 unit and 26 integration
tests plus the separate alias fixture. Both the four loader deactivations
and the two stock loader substitutions failed as required. Disabling
the unit-name operation failed the two planning cases and the dispatch
fixture. The aggregate repository check exceeded its 60-second budget.
All four component checks passed separately, including 22 caps tests
and verification of 2,373 references.
