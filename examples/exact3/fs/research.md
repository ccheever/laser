# exact-fs port notes

## Operation selection

[observed] The reference suite has six Unix functional tests and one
source contract. The first differential extracts every FsOp occurrence
from seeded.rs and adds the declared set and seeded samples. All 72 agree
on both permission bits and destination arity across three arms and
Wasm32. Both mutant predicates failed. Lean had no runtime sites here.

[inferred] Time 50,000 full passes over the 19 operations in declaration
order, returning the same checksum on each side. Alternate order after
one warmup and keep all nine pairs. The Rust method can inline and the
K binding crosses an ABI. Both kernels use scalar state and no heap.
VmHWM measures the shared Linux process, so cannot attribute RSS to either.
No integrated timing, statistical parity or replacement claim.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
456404 1566069 2228
452729 1580551 2228
457557 1618377 2228
452820 1741823 2228
460410 1559769 2228
459890 1587141 2228
459369 1564066 2228
456445 2042183 2228
464146 2033721 2228
```

## Windows path semantics

[observed] Vendored the used exact-grants files unchanged (text, paths
and sha256). Base snapshot 001 lacks the corresponding path policy and
streaming hash. Standalone name validation allows DEL and C1 while drive
parsing refuses them. K uses the borrowed spelling as its component
stack. The oracle imports the pinned private windows_path.rs by path on
Linux. Initial drive mutation survived with "passed":134,"failed":0.
Adding /unix and app:/data/f exposed it. Eight mutations now fail.
Reopen is a request with the callback result forwarded by the host.
Windows syscalls are untested. The initial Rust harness failed E0514
(toolchain mismatch), then E0463 (missing transitive proc macros).
Run rustc from Exact3 with Cargo's rlibs and shared objects in scope.

## Admission and documents

[observed] At compiler dc92ac9b the same ordered join retains access to
private grant helpers. Shared record imports alone do not remove that
dependency. The 232 cases include 94 new comparisons for namespace
selection, operation admission, normalized paths, guest errors and
lease constructors. All 18 mutants failed. Context presence and validated
grant rows are input facts. The host still needs to perform the requested
I/O. The serialization cost of an entire borrowed grant set is unmeasured.
The path stack and guest text require output loans. The generic Rust
admit function also takes non-filesystem operations outside this subset.

## Digest and lock state

[observed] SHA-256 uses vendored exact-grants. SHA-384/512 use the
unchanged data/crypto/sha512.lsrk compression function, with local
streaming, wide length padding and hex in fs_more.lsrk. The build
normalizes indentation in scratch. The 277 tests include 37 digest
comparisons using two input pieces, 7 actual chmod outcomes and a
two-session contention and release trace. All 24 mutations failed.
Lock storage uses two header words plus one per descriptor and linear
lookup. This has different scaling from the stock HashMap.

## Completion traces

[observed] The 302 three-arm and Wasm tests cover 301 Rust vectors and
one private state test. The additional observations are physical target
and leftover state, success or refusal, elapsed cancellation polls and
read length. Internal sync ordering and post-rename sync failure use
synthetic completions. No OS fault injector ran. The first runner stopped
with "AssertionError: private" because it selected a private test as an
oracle vector. Repaired selection retains the private test and includes
the atomic vectors. All 31 mutations are now refused.

## Linux adapter

[observed] The adapter extracts 96 lines of declarations, rejecting any
function. It links generated K bindings, libc, getrandom, exact-grants
value types and tempfile. The original seeded.rs compiles against this
library as exact_fs. Six runtime cases pass. The seventh opens text
under the pinned CARGO_MANIFEST_DIR and checks literal Rust statements.
That assertion is unchanged and supplies no K evidence. The separate
private Windows path tests run unchanged against a K bridge on Linux.
The adapter regenerates the same 301 vectors byte for byte, including
the private Windows path module through its own bridge. Rung 3 remains
unavailable with no consumer at the pin. The bridge still has host
policy and allocation (see coverage), so these results do not establish
replacement. Compiler dc92ac9b approved 610 sites and left 241 checked.

## General grant operations

[observed] The adapter now passes a row per grant into K (finite
native-module lists expand into one row per operation). Vendored the
remaining exact-grants dependencies for gr_permits. Rust's GrantSet
is still the input API. The caller marshals family and scheme IDs.
The joined test had 319 vectors plus private cleanup. All four builds
passed after linking the installed wasm32 compiler builtins for
__multi3, with no fs Rust in Wasm. The full failing linker message
is in the lane BLOCKERS.md. An early mutation selection printed
"redefinition of 'laser_test_efs_private_cleanup'". The harness now
excludes test functions from its helper closure. Compiler errors do
not count as refused mutations.

## Observing seeded operations

[observed] Compiled the pinned seeded.rs again against a recording
facade over the reference. Its serial run emits 27 actual calls, including
the loop over four escape attempts. Each captures the operation, source,
destination, flags, permission answers, envelope, input, result category
and byte, text or mode payload in oracle/seeded.txt. K replays admission
and initial requests. This does not model effects on a real disk in
Pilot. The Linux adapter run checks the physical fixtures. The remaining
static Rust source case still exercises no filesystem API. After extending
the private helper file a mutation compile failed with "redefinition of
'laser_efs_seeded_case'". Selecting exactly the private test body fixed
the runner. 347 checks passed with 39 mutations rejected.

## Unix traversal and publication

[observed] The 368 checks include 340 comparisons with the reference,
27 observed calls and one private cleanup test. All 45 seeded mutations
failed. 36 additional Linux observations agree across two executions of
the same Rust script. K selects the native grant and path components,
checks link ownership, decides recursive removal progress by batches,
splits the publication source, orders syncs and retains guard refusals.
The host owns the File loans, call stack, dynamic byte and identity
buffers, metadata queries and resolver closure. Neither link races nor
all host fault sequences have differential evidence. The unsupported
platform branch of app_fs.rs does not compile into the Unix oracle.

## Direct paths and document actions

[observed] All 19 unconfined perform variants now have K requests and
a separate real-disk differential script. K formats lock handles and
unlock errors, rejects unsupported document operations before filesystem
effects, checks location identity and renders DocumentError. The direct
suite passed 409 tests, 51 mutation refusals, 55 paired Linux observations
and the unchanged Rust tests. The first handle build reported
"K line 1408: invalid assignment target" for rest /= 10. Assigning the
quotient explicitly works. The handle parser and decimal conversion are
local until a numbered base snapshot includes number.lsrk.

## Private entry points

[observed] The grant parser at grants/src/lib.rs accepts app, doc,
home and bundle virtual roots. A desktop or music grant cannot be
constructed through the same parser. The reference executable imports
the pinned lib.rs as a module to call create_below directly, leaving
all functions unchanged. Nine paired cases cover mkdir, exclusive writes,
copy, non-regular input and atomic no-replace. Both binaries check for
temp leakage. The adapter executable has no module from the reference.
The 18 other private comparisons execute the exact text of the inactive
app_fs.rs implementation module in scratch. They check the common
fallback error and that callbacks do not run. This says nothing about
the Rust cfg selection or NT. The first 436-check pass rejected 54
changes. It compared lengths and existence for the private create paths.

## First handoff differential and boundaries

[observed] At fa6a2bcc with compiler dc92ac9b, 448 vectors and one
private cleanup case passed on optimized native, forced ASan/UBSan,
Pilot and Wasm32. Both Lean targets approved 1,172 sites and retained
563 residual checks. All 59 focused changes produced failing tests.
The 448 vectors consist of 394 public and lexical comparisons, 27
serially observed dispatches, 18 inactive platform calls and nine
create-only cases. Private creation transcripts now compare published
bytes too. A separate Linux script matched 55 observations. The
original seven tests pass with each library. The adapter also passed
three unchanged portable path tests. No dependent exists in the pinned
workspace. There is no rung 3 result.

[observed] The test file is marked replayed because all six functional
cases use the K-backed library and the seventh case's ten reads of
seven distinct source files also went through the K bounded reader.
The original test still runs against the original manifest directory.
A second invocation of that assertion runs against a byte-checked mirror
populated with those reads. Its text assertion has no bearing on the
correctness of a Windows implementation. Pilot checks read transitions,
admission and selected results. Only the Linux runs exercise actual I/O,
file lifetime and directory contents.

[observed] Copied text.lsrk from base snapshot 001 unchanged for
base_compare and base_ascii. K sorts a permutation of directory entries
with heapsort and no second byte arena. Hashing, JSON envelope sizes,
lock text and the operation state machines use the K files named in
order. Grant and SHA-512 sources remain unchanged. The numbered snapshot
has no decimal, SHA-2 or JSON module. The local unsigned parser, lock ID
formatter, byte accounting and path traversal functions remain candidates
for sharing. A scan of the joined program found no duplicate top-level
names, nonliteral eq_at calls, f32 uses or signed i64 slice arguments.

[observed] The diagnostic for an attempted bounded mutable digest
suffix was "[LSR0105] argument `s` of `base_ascii`: expected
`MutSlice[u8]`, found `Slice[u8]`". The implementation now uppercases
the scratch result before writing the diagnostic prefix. A minimal
Arena export and both incompatible generated signatures are recorded
in the lane BLOCKERS.md. Per WORKAROUNDS.md 05 and 09 the portable
boundary uses scalar slices. Only the caller can grow these across
requests.

[inferred at the first handoff] Host allocations, recursive frames, some link and resolver
checks and early error paths prevent an ownership claim for eight source
files. The bridge may differ in diagnostics, non-UTF-8 inputs, reentrant
provider calls, races and failures after partial writes. There is no
evidence of parity on those paths. The four NT interfaces stay untouched.
The fallback module and Windows lexical checks are the two complete
source rows. The first handoff understated the total by 100 lines. The
15 supplied rows sum to 5,650 source and 450 test lines, 6,100 total.
Counts in coverage.csv follow the rows.

[observed] The required repository check passed. The first npm invocation
also triggered an automatic metadata lookup outside the lane network
fence. The scratch npm log contains "http fetch GET 200
https://registry.npmjs.org/npm 91ms". No package was installed.
The follow-up check uses offline mode and disables the update notifier.

## First handoff paired samples

[observed] Same workload and limitations as the first baseline. The
median for 950,000 operations was 494,332 ns for Rust and 1,763,848 ns
for K, including the ABI call. Both share a process and peak RSS.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
491058 2329277 2360
505158 1748656 2360
490816 1826202 2360
477898 1763848 2360
482684 1805321 2360
498468 1758300 2360
494513 1753392 2360
494332 1763037 2360
498829 1791370 2360
```

## Handoff audit

[observed] The first row audit using Python splitlines reported
"AssertionError: (PosixPath('/home/ccheever/k-port/lanes/fs/rust/fs/src/app_fs.rs'), 179)".
The brief counts newline bytes plus one, including a final empty line.
All 15 rows match that convention and the itemized brief exactly.
The disposable Rust tree has no .git directory. An attempted status
check printed "fatal: not a git repository (or any of the parent
directories): .git". The pin comes from the lane metadata. The
ordered source SHA-256 matches evidence.json and each vendor file
matches its source byte for byte.

## Steering audit

Merged 4c2a6677. Compiler dc92ac9b permits an imported public record
of integer fields but no cross-file record parameters. The target builds
need a join and use private helpers in grants. The initial scan found 207
symbols, zero duplicates, zero unresolved calls and at most 1,024 bytes
of local array declarations per function. No eq_at, f32 arithmetic, i64
slice or Arena exports were present. The checker now scans every join.
It sets the Wasm stack explicitly. The K-only command succeeded with
a missing Rust tree, KPORT and LANE_ROOT unset. The adapter layout file
is checked in and compared to declarations in the oracle at test time.

## Completion loops

[observed] The publication loop now distinguishes failure to open a
missing source from failure of metadata on an open descriptor. Faults
after rename retain commitment. The first fault probe failed with
"invalid lowered Beam [LSR0002] expected loop index variable; found
`fail`". The index is now named fault. Create-only traversal uses K
offsets across requests. The guard set and lease payloads use sorted
rows or byte spans. The provider, entropy, digest, lock and resolver
requests leave native handles or closures with the host. An unchanged
number.lsrk from base snapshot 002 supplies base_integer and base_digits.
The join selects only those integral functions. A one-shot digest or a
JSON encoder needing an output buffer would not replace streaming hashes
or allocation-free quota arithmetic. The same source order works for
Wasm and native, whereas imported record parameters still cannot.

[observed] The public known-folder grant remains unconstructible at the
pin. The resolver, guard and private exclusive operation are tested
independently. The Linux route connects these parts after authorization.
The original parser is left intact.

## Unix and native walk

[observed] The removal stack stores depth, pending action, progress
and one four-word frame per directory. The host retains open descriptors
and the current batch of names. A no-progress batch triggers a fresh
comparison. A real disk case removed 72 levels with 300 leaves. The
first batch alone could not contain all names. K also inserts names
into indexed byte storage before sorting and handles the cancellation,
growth and error boundaries of a bounded read. The unmodified adapter
suite passed after removal of the recursive Rust driver.

[observed] Native traversal uses K to select the grant, recognize stops,
inspect link completions and count the 40-hop boundary. The last link
matters for the distinction between naming a file and reaching one.
Vectors include a file with a space in its name and compare the quoted
grant diagnostic. Namespace failure messages include errors for either
operand. A provider reenters the dispatcher at limit 17 under a limit
of 16. A direct three-byte read fails on each side of the nested call,
succeeds inside it and succeeds again after the outer scope exits.
The K index is in a thread-local loan released by a Rust Drop guard.

[observed] The mutation runner previously used the first occurrence of
a snippet. Adding the digest state made the publication assignment
ambiguous. The runner now checks for unique targets or locates a named
function first. It requires a failed test in structured compiler output.
It rejects a build error as evidence of test sensitivity. The new
private probes cover read failure after progress, a directory collision
followed by a failed open and a document atomic-write refusal.

## Vendor and platform audit

[observed] A comparison after the merge stopped at
`AssertionError: ../grants/origin.lsrk`. Six grant modules differed
from the new upstream revision. I recopied those files and the extracted
types module unchanged. My initial base lookup printed
`FileNotFoundError: [Errno 2] No such file or directory: '../base/002/number.lsrk'`.
The published path is ../base/snapshot/002. All 13 vendored files then
matched byte for byte. The largest joined local array is now the
4,096-byte host decoder scratch in grants/origin.lsrk. The linker
reserves a 1 MiB Wasm stack. The library scan found 258 symbols, no
duplicate definitions and no unresolved calls. No eq_at, f32 or
Slice[i64] hazard was present. A build with RUST_TREE pointing to an
absent directory passed with KPORT and LANE_ROOT unset.

[observed] The Windows status request in repro/windows_host.lsrk
checks successfully. The cross-target build returned exit 2 with
`expected --target=wasm32, native32 or native64`. A status request
alone cannot qualify NT handle operations on Linux. All four Windows
host rows stay untouched under the platform rule. The upstream
workspace still has zero real dependents of exact-fs.

[inferred] Coverage records K ownership for the supported Linux paths
and the portable algorithms. It cannot certify identical behavior for
all races, allocator failures, OS-specific error strings, very large
loans, or inactive platform branches. The adapter still materializes
public values and performs native path and descriptor operations. The
differential checks observe selected transitions and resulting files.
The mutation set samples boundaries and does not establish exhaustive
branch equivalence.


## Steering verification

[observed] The full check rebuilt 529 oracle vectors and seven private
tests. Optimized native, forced ASan/UBSan, Pilot and Node Wasm32 each
passed 536/536. All 93 mutations produced a failed test. Lean approved
1,463 sites per target and retained 694 runtime checks on each. There
were 475 general comparisons, 27 observed seeded invocations, 18
inactive platform cases and nine private creates. The seven unchanged
crate tests passed on both libraries. The adapter matched 475 vectors,
58 extra Linux observations, nine private creates and three portable
Windows path tests. The seventh crate test also passed separately with
ten K-directed reads of seven byte-checked Rust fixtures. None of
these is a dependent test. Cargo's reverse tree remains a single node.

[observed] The median over nine alternating pairs of 950,000 operation masks was
731,158 ns for Rust and 7,960,633 ns for K (10.89 times the Rust time).
The shared process peaked at 2,368 KiB. K was slower than at the
first handoff. This workload includes one ABI crossing per K mask.
It measures neither filesystem throughput nor per-library memory.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
749576 7960633 2368
707482 7946221 2368
697507 7876636 2368
806751 7892781 2368
780362 7883797 2368
737989 8118350 2368
731158 8265561 2368
636836 8134263 2368
632730 8211339 2368
```

## Compiler update 2

[observed] After fast-forwarding to e1c90be60 the silent findings file
contained no exact-fs entries. The environment's K_PIN still named
dc92ac9b. The executable's Git checkout reported 378c10b8. The driver
now reads that checkout's HEAD and the actual rustc version. The command
`laser --version` printed `error: unknown subcommand \`--version\``.
The joined no-Rust build passed with a nonexistent RUST_TREE. The
static scan found no suspect calls, duplicated definitions, eq_at,
f32 arithmetic or signed i64 slices. The 4,096-byte maximum for
local arrays remains well below the configured 1 MiB Wasm stack.

[observed] The 13 vendored files match the source snapshot at e1ddc7ec
byte for byte. The later upstream international-host changes in grants
are outside this toolchain and mutation rerun. The adapter receives
typed grants from the Rust API. Base snapshot 003 still offers one-shot
hashing and integer-key sorting. The local streaming digest and the
permutation of variable-length directory entries still need separate
algorithms.

[observed] The first Pilot preparation attempted git archive relative
to target/release and printed `fatal: pathspec 'Cargo.toml' did not
match any files`. Using the compiler repository root fixed that.
Pointing rustc at a presumed release/deps directory then gave
`error[E0463]: can't find crate for laser_pilot`. Changing LTO made
no difference. Cargo supplied the three named rlibs directly under
release. Linking against that output with the original profile ran
all 536 original cases. No compiler file was changed.

[observed] The first sweep at seed 1 tried 40 changes in each of the
ten implementation files. It returned 145 survivors, 253 failed tests
and two syntactically invalid mutants. The latter changed the exclusive
range token in windows_path.lsrk at lines 9 and 55. The compiler printed
`expected exclusive upper bound '..<'`. The sweep preserves the distinction
between a failing test and an invalid mutant. The original cases took
the old paths correctly but left many other outcomes unobserved.

[observed] Added Rust-derived comparisons for 255 non-ASCII UTF-16
units, normalized dot components and precedence when controls occur
after valid or invalid names. Added private probes for malformed loans,
invalid state tags, parent traversal boundaries, quota restoration,
signed numeric limits, callback order and short buffers. In particular,
a changed digest flag could publish intermediate hex yet still pass
the final digest equality. An assertion now checks the output loan
immediately after the non-final chunk. Checking the removal return
code alone also missed a change to the depth after a malformed pop.
The regression checks both the status and the retained header.

[observed] The second sweep left eight survivors. Three still changed
behavior. Added regressions for a completion on a terminal transfer,
a removal frame exactly one past capacity and early digest publication.
The remaining five conditional changes are explained per site in
mutation-survivors.tsv. The cursor argument for efs_parts applies to
supported paths whose length leaves a representable one-past offset.

[observed] After the fast-forward to 57ddbe47c, K_PIN and LASER_PIN both
reported 378c10b8 and matched the compiler checkout. The first full run
stopped after `Three arms 562` while the build directory was relocated.
The clean rebuild reached oracle/policy.rs line 286 and failed with

```
called `Result::unwrap()` on an `Err` value: StripPrefixError(())
```

The lease path used the physical directory while tempfile used a
symlink spelling. Resolve TMPDIR before handing it to the subprocesses.
The original comparison now runs unchanged. All four regenerated
vector files match their checked-in contents byte for byte.

[observed] The final sweep tested the same multiset of 400
(file, line, old text, new text, source) entries as the first.
Of the 145 initial survivors, 140 now fail a test. No new fault
survived. The Pilot driver classified 393 test failures, two
ill-formed ranges and five survivors. Each rejected change produced
a matching test or parser diagnostic. All 93 focused mutations
separately produced a failing test under the three-arm runner.
The main replay contains 536 harvested vectors and 26 private
K tests. None of the added probes changes an implementation.

[observed] Both the original library and the K adapter passed all seven tests
with rustc 1.100.1. Six are functional. The source contract also
passed a separate replay after ten K-directed reads populated seven
byte-checked fixtures. The Linux adapter matched 482 vectors, 58
additional observations and nine private creates. The three portable
Windows path tests passed. Cargo's reverse tree contained only
exact-fs. No dependent test ran.

All 562 cases passed on native O3, ASan/UBSan, Pilot and Node Wasm32.
They include 482 general vectors, 27 observed calls, 18 fallback
cases, nine private create cases and 26 private K tests. On both
native64 and Wasm32 Lean approved 1,463 sites and retained 694 runtime
checks. The host was Linux x86-64. macOS and NT I/O were untested.

[observed] The median time for 950,000 operation masks over nine alternating
pairs was 611,258 ns for Rust and 8,268,442 ns for K. K took 13.53
times as long. The shared process peaked at 2,328 KiB. Each K call
crosses the ABI. These results do not measure file throughput or
isolate each library's memory use.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
598648 8115442 2328
597907 8327541 2328
611258 9080471 2328
616506 8181973 2328
559089 8278928 2328
622595 8165198 2328
612619 8169083 2328
589054 8323044 2328
612970 8268442 2328
```

## Compiler update 3 and the additional audit checks

[observed] The first attempt to build the generated-input driver
during rollout stopped with `AssertionError: compiler checkout and
advertised pin differ`. The executable checkout had moved to 2f0700f0
while the environment still named 378c10b8. The check stayed in place.
A separate first pass used the already built 378c10b8 library and
completed a million iterations with seed 11400714819323198485.
The new environment then selected 2f0700f0. After merging 9a723f226,
the compiler sources in this checkout match that commit's sources
at the new compiler pin. The K-only build still passed. The compiler
accepted the NT request probe but rejected the Windows target with
`expected --target=wasm32, native32 or native64` and exit 2.

[observed] The Rust test printer uses names like
`tests::windows_leaf_names_cannot_address_devices_or_alternate_streams`.
An initial counter accepted only unqualified names. I stopped that
run during the first replay and restarted with support for qualified
test names. The driver now compares the passing Rust names on both
libraries, checks the complete fixture set against the original
source and counts Windows cases from test output. The 1 MiB Wasm
stack is passed with one aligned linker argument.

[observed] The new negative control builds a separate adapter with
early returns in every generated K wrapper and no K archive. With
those substitutions the unmodified session isolation test failed.
The negative control covers a complete disconnect. It cannot detect
an isolated unused binding. The adapter has no serde derives. Rust
still supplies the OS calls, receives the callbacks and holds the
synchronization primitives and typed values described in coverage.csv.

[inferred] The million-case comparison checks the text and byte
interfaces listed in the README on optimized native K. Repeated
boundary strings are intentional. The finite grammar cannot establish
correctness for all possible paths, input lengths or operating-system
interleavings. Only the smaller vector replay runs under every backend.

[observed] At 2f0700f0 the pinned Rust library and the K adapter passed
the same seven unchanged tests. The adapter matched 482 vectors,
58 extra observations and nine private creates. The three portable
Windows tests passed, as did the fixture replay with ten reads of
seven files. The session isolation test failed as required with all
125 bindings bypassed. The generated differential completed 1,000,000
iterations with seed 11400714819323198485 and no mismatch.

Native O3, ASan/UBSan, Pilot and Node Wasm32 each passed all 562
cases. Lean approved 1,465 sites on each target, up two, leaving
692 runtime checks. The 93 focused mutations again produced test
failures. The additional 400-fault TSV matched the 378c10b8 run byte
for byte, with 393 failed tests, two syntax errors and five explained
survivors. The reverse dependency tree remains a single node. The
coverage and platform limits remain unchanged.

[observed] The median time over nine alternating pairs of 950,000 operation masks
was 831,669 ns for Rust and 10,038,168 ns for K. K took 12.07 times as
long. The shared process peaked at 2,360 KiB. This includes an ABI
crossing per K mask on a shared machine and measures neither file
throughput nor separate library memory.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
988394 17628462 2360
712670 14189029 2360
831669 13405283 2360
945419 9936766 2360
995935 9776296 2360
823726 9853351 2360
747782 9567943 2360
1201243 10206430 2360
811138 10038168 2360
```

## Independent audit repairs at 2f0700f0

[observed] The audit refuted the earlier counts as evidence of parity.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) traces each finding to its input,
repair and check. I started by recording partial coverage. I reproduced
the first four component comparisons, four parent splits, six direct
copy cases, three lossy arguments and the no-native and Windows-prefix
cases as failures before changing the corresponding implementations.
The first failures in each group included the following Pilot outcomes.

```
test_efs_components_0 Return(Bool(false))
test_efs_parent_0 Return(Bool(false))
test_efs_directcopy_0 Return(Bool(false))
test_efs_lossy_0 Return(Bool(false))
test_efs_private_no_native Return(Bool(false))
test_efs_private_winpath Return(Bool(false))
```

[observed] Refreshing the mutation sample exposed unguarded branches
even after the auditor's inputs passed. A first full run ended with
`AssertionError` on extra survivors at fs.lsrk line 264 and
fs_roots.lsrk line 184, both `>=` to `>`. The missing cases had a
home destination and a guard link equal to the node count. The later
diagnostic change resampled fs.lsrk. Of 12 survivors, 11 required
new tests. The last of those was the no-native condition at line 392.
Its second operand needed a two-path realpath refusal with bit 64 set.
The remaining comparison reassigns the same best prefix length.
An early trial of individual K defaults left 19 substitutes alive.
The extra boundary cases now reject every default independently.

[observed] Adding real host tests to reach six more native bindings
caused `AssertionError: extra IO transcript mismatch`. A protected
link yielded `Err(PermissionDenied)` from Rust and `Err(Other)` from
the adapter. The bridge now keeps io::Error intact for the resolver.
K supplies the regular-file diagnostic for that caller. A first
conversion missed an ELOOP arm in native.rs, producing rustc E0308
(expected io::Error, found FsError). The repaired arm and the newly
added resolver comparisons pass. A separate manual probe using the
symlink spelling of scratch failed with PermissionDenied on a grant
line through that link. Using the physical temporary directory as the
runner does resolved it without removing the link check.

[observed] The focused mutation selector initially found a second
copy of the diagnostic in a new assertion (`AssertionError: doc pair`).
Restricting that replacement to efs_dispatch_error leaves the check
unchanged. A similar restriction selects efs_app_error for the unknown
app message. Earlier test edits generated LSR0107 (unsupported call
target), LSR0002 (reserved binding `out`) and LSR0010 (mixed operator
precedence). Binding a literal to a local, naming the output decoded
and grouping the shift resolved those diagnostics.

[observed] I exported the committed crate and base snapshots into a
clean directory and ran the check with the reference tree supplied
separately. K-only compilation also ran with a nonexistent Rust path,
including a repeat with default cache and target settings. An extra
newline in a scratch copy caused the intended refusal
`vendor/base/006/number.lsrk differs from every published base snapshot`.
The actual files match 006. The other eleven vendor files are byte
identical to their sources at e1ddc7ecc. The production join has 284
symbols, no unresolved calls or duplicates, and at most 4,096 bytes
of local fixed arrays in a function.

[observed] The regenerated 599 vectors and 41 helper tests passed
on native O3, ASan/UBSan, Pilot and Node Wasm32. Both Lean targets
approved 1,608 of 2,398 sites. The remaining 790 retain runtime checks.
All 104 focused mutations failed tests. The 400 kmutate cases yielded
393 test failures, three invalid ranges and four equivalent changes.
All 131 individual K default returns failed. The five traced programs
rejected independent failed completions for every direct Rust binding,
52 in the seeded suite, 42 in the vector suite, ten in the additional
host script, two in the Windows tests and two in the private script.
Removing the archive also failed session isolation and all three
Windows path tests.

[observed] Both Rust builds passed the same seven unmodified tests.
The adapter matched 545 vectors, 67 further observations and nine
private creates. The fixture mirror matched ten reads of seven files.
The native differential ran 1,000,000 iterations at seed
11400714819323198485 without a mismatch. The direct-copy cases
distinguish absent directories from a configured provider. The
reverse dependency tree still contains only exact-fs.

| Entries | Lock insert ns | Take ns | Drain ns | Guard insert ns | AVL height |
|---:|---:|---:|---:|---:|---:|
| 2,000 | 32,869 | 112,889 | 26,029 | 745,489 | 11 |
| 4,000 | 49,765 | 228,152 | 50,937 | 1,645,481 | 12 |
| 8,000 | 218,108 | 458,919 | 103,395 | 3,254,526 | 13 |
| 16,000 | 295,574 | 574,733 | 112,309 | 7,011,818 | 14 |

[inferred] Sorted guard insertion and sequential lock allocation no
longer scan every earlier entry. Timings include host scheduling.
The generator preallocates the tables to isolate K costs. Other tests
exercise geometric growth, rehash and collisions. Deliberately clustered
IDs still make chain traversal linear in the bucket length. The guard
tree indexes nodes in a u32 slice. Its 48-level path exceeds the
maximum AVL height representable by that storage. Total text and
table offsets still have the K ABI's u32 limit.

[observed] Launching the benchmark from the Python runner initially
reported 42,240 KiB peak RSS. A direct launch showed 2,304 KiB.
The shell now starts the executable after Python returns. The new
median over nine alternating pairs is 727,271 ns for Rust and 8,755,075
ns for K, a ratio of 12.04. Each K mask crosses the ABI. These are
microbenchmark times. Peak RSS of 3,072 KiB covers the shared process.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
840912 11177140 3072
706571 8406872 3072
701503 9719702 3072
777848 8670347 3072
1009405 8318989 3072
707352 8606832 3072
649786 9260713 3072
809986 8755075 3072
727271 8870717 3072
```

## Second independent audit and compiler update 4

[observed] The second reviewer confirmed the delivered rows and
reported four gaps. The input, expected answers, new checks and
remaining interface limits are in AUDIT-RESPONSE.md. The integrated
branch was at 49a000de2. I used the compiler from the environment,
9d7587d8, with Rust 1.100.1 and Exact3 fa6a2bcc. The existing base
files both matched the newest published snapshot, 006.

[observed] Running the new large input against the old bridge first
gave the following result at oracle/adapter/lib.rs line 184.

```
called `Result::unwrap()` on an `Err` value: OverflowTrap
```

The reference returned / for all three sizes. Supplying the whole
input as a single native slice had failed the binding's length check
before it could execute K. I tested the new K loop against the real
reference with contiguous inputs containing 4,294,967,295,
4,294,967,296 and 4,294,967,297 slash bytes. A repeated mapping of
one read-only block kept physical memory bounded. Each result had
one byte. A second comparison at seed 2786918821 exercised one
million short paths with tiny windows and compared both the raw
result spelling and the complete error variant and message.

[inferred] Right-to-left scanning counts the number of unpaired
parent components to the right of each name. A pending parent consumes
the next ordinary name. Otherwise K emits the slash and name into the
next available suffix of the destination. The input cursor decreases
across each request. Component length and whether a non-dot byte
occurred survive a loan boundary. Output ranges are disjoint and no
longer than their input. This costs linear byte work and constant
parser state plus a caller output loan. The adapter reserves output
space up to the input length. This experiment does not show that an
arbitrary allocation succeeds or that every other filesystem interface
can accept a single slice beyond the ABI length limit.

[observed] The first 40 wide.lsrk mutations had six survivors. Three
changed disjunctions in the state validation. One skipped window
length validation, one skipped the parent-count check and one
refused an exact-fit copy. Adding invalid loans and checking the
exact-fit output caught all six. I also checked the previously
surviving AVL threshold against the actual root after a third
ascending insertion. The path anchor, timeout and chmod mutants now
fail in the fixed replay independently of the generated stage.

[observed] The new alias tests exposed an additional diagnostic mismatch.

```
Rust   Err(Io("filesystem: copy requires distinct regular files"))
bridge Err(Io("copy requires distinct regular files"))
```

Both the same name and a second hard link reproduced it. K now
writes this diagnostic through efs_from_io. The real adapter preserved
the original bytes on both refusals, then copied to a distinct file.
The wrong-value probes exercise normal successful FFI returns, a
separate test from the binding reachability controls.

[observed] The grants refresh initially reported unresolved calls
`gr_after_separator` and `gr_normalize_host`. I added the unmodified
process.lsrk file for the separator helper and limited the origin
join to the single scheme predicate used for typed origins. The
newer path file also spells the Windows component prefix. The
preflight mutation selector reported `AssertionError('grant spelling')`.
Scoping the edit to efs_grant_components held the mutation fixed.
The eleven grants files match the source port byte for byte.
Typed grant admission matched for 1,000,000 operations at seed
2058743489, including 462,529 admissions. The comparison covers
denied capabilities too.

[observed] The scratch Pilot build first failed with
`couldn't read .../std/fmt_bytes.lsr: No such file or directory`.
Compiler update 4 needs that file to compile laser-ir. The scratch
archive now includes std from the same commit. A separate Wasm link
using the Rust host toolchain's bundled wasm-ld (LLD 23.1.5) passed
all 659 replay cases under Node. This covers the missing system linker
reported by the reviewer.

[observed] I reran native Lean verification on the previous join
with the new compiler. The previous source hash d1e01121 matched
the prior evidence. Update 4 approved 1,607 of its 2,398 sites
compared with 1,608 on update 3. The new source has 2,225 sites.
The ten new local residual checks in efs_normalize_window guard
indexing, offset arithmetic and parent counts. I compared residuals
by function, kind and source span text. All other additions were
in the refreshed grants files. Dropping unused URL parsing from
the join accounts for much of the decrease in sites. Runtime checks
remain enabled. No change was required in the compiler.

[observed] The clean export passed 614 vectors and 45 hand-written
checks on all three laser test arms. The separate Node Wasm run
also passed 659. Both Lean targets approved 1,504 of 2,225 sites
and retained 721 runtime checks. All 111 focused changes failed
tests. The 440 kmutate changes over eleven implementation files
produced 433 test failures, three invalid range tokens and four
equivalent programs. Each equivalent change has its own row in
mutation-survivors.tsv. The K-only build also passed with an absent
Rust tree, 283 joined symbols, no duplicates or unresolved calls,
and at most 704 bytes of local fixed arrays per function.

[observed] Stock Rust and the adapter each passed 7 unchanged tests.
The adapter matched 560 public vectors, 79 extra host
observations and 9 private create cases. The three portable
Windows tests passed. The source contract matched ten reads of
seven fixtures. All 133 individual K default returns and
110 individual failed FFI completions were detected.
The four wrong-value substitutions were detected separately.
The original native grammar, the windowed normalization generator
and the typed grant comparison each completed 1,000,000 iterations.

The median times for 950,000 operation masks over nine alternating
pairs were 678,278 ns for Rust and 18,171,592 ns for K (26.79 times
as long). The combined process peaked at 3,072 KiB. Each K call
includes one ABI crossing. The mask benchmark measures neither
file throughput nor peak memory of the path-size experiment.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
692169 18669689 3072
678278 19662669 3072
703075 17497670 3072
691007 18171592 3072
676405 19313575 3072
628914 17501185 3072
682515 26132132 3072
642845 14764065 3072
638278 17543618 3072
```

## Compiler update 6 and the Windows decision tests

[observed] I merged b6a8643bd7. The fs tree still matched 9adb3664c8.
The compiler checkout and environment agreed at
`335a4d4504eec71fe52b2eec6c4cfcbad0c7b039`. Rust was 1.100.1
at Exact3 fa6a2bcc. Before editing the port I ran the full command
on an export with only the sweep exception in the scratch runner.
It rebuilt Pilot and replayed the existing cases while retaining
the original sweep results. The four regenerated vector files
matched byte for byte. The baseline passed all 659 cases per build.
Lean approved one additional site per target, 1,505 of 2,225.

### Decisions extracted from the Windows files

Previously the four modules were treated as platform interfaces.
Reading them again revealed distinct control flow that can run with
opaque handle slots and scripted completions. All four gained a partial
counterpart. The NT interfaces themselves remain in the Rust source.
The order below follows the number of source lines in the brief.

| Rust file | K state and decisions | Cases per build | Lean approved / residual per target |
|---|---|---:|---:|
| windows_directory.rs | Open disposition and access for all 32 flag combinations. Token validity, target recheck, callback order and unconditional close and unlink after creation. | 64 | 2 / 1 |
| app_fs_windows.rs | Stage, write, abandon or publish. Only a successful rename disarms cleanup. | 28 | 0 / 1 |
| windows_fs.rs | Timed retries on sharing and nonempty-directory failures. Capacity selection for GetFinalPathNameByHandleW. | 71 | 2 / 0 |
| fs_known_windows.rs | The retained child slots, reverse rollback and per-slot cleanup failures. Delete by handle after failed exclusive publication. | 27 | 4 / 1 |

[observed] A single public EfsWinStep declaration passes between each
module and the generated callers. The stage entry constrains the
caller's next action with a requires clause. The mkdir operation uses
a caller loan of u64 slots and K chooses each slot's lifetime. Tests
use values above 2³². A deleted slot becomes a cleanup result. The
root stays outside the rollback set. The earlier portable join and
the Linux adapter needed no new storage or fallback implementations.

The original Rust method text comes from the pinned files on each run.
The Windows harness substitutes effect providers around the methods,
including the clock, handle queries and callbacks. It records the
operations and their outcomes. Of the 190 cases, 176 come from those
Rust executions and 14 exercise K misuse or the DWORD limit. Each of
the seven exported K operations failed at least one test when replaced
by a default result. The check compares selected behavior, including
cleanup order and errors, without claiming native Windows equivalence.
The Windows caller does not reconstruct the full public error text.
No new row reached rung 2.

### Mutation findings and reproducibility

[observed] The first directory sweep reported two survivors,
`s.request>0` changed to `>=` and `op==8` changed to false.
The K entry now handles a terminal request explicitly. Tests cover
it, an unknown request and a failing close. The first mkdir sweep
reported three survivors, `i>=slots.len` changed to `>`, `op==2`
changed to true, and a false return changed to true. Four stale
completion tests now check state, result and slot contents.

The first version of the sweep digest included transient fields that
were absent from the archived TSV. This caused redundant runs for
new Windows files. A scratch assertion that all results were test
failures also missed an invalid range token. The digest now covers
the six stored columns, and the runner classifies syntax separately.
A second run retained all 15 matching files. The 440 earlier faults
on the eleven unchanged K files remain under
`9d7587d8ff26367b49c573e7b913cfbdd79e2d64`.
The four new files have 160 faults at the current pin. The original
TSV prefix is unchanged. The new faults produced 159 test failures,
one invalid range and no survivors. Together the 600 rows give 592
test failures, four invalid ranges and four explained equivalents.
The shared fields file contains only a record declaration.

### Measurement

[observed] The medians for 950,000 operation masks were 646,611 ns
in Rust and 7,261,189 ns in K over nine pairs. The process peaked at 3,072 KiB.
The K median includes one ABI crossing per operation and was 11.23 times
the Rust median. The measurement does not establish file throughput
or memory use of the Windows operations.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
631508 7141189 3072
620101 7104133 3072
648543 7159737 3072
634092 7343572 3072
646611 7261189 3072
628654 7181340 3072
650216 7711855 3072
666670 7793399 3072
669005 7972797 3072
```

### Final clean export on Linux

[observed] The four file commits through 64eddff30a passed
`./check.sh k` with the Rust tree absent, then the full unedited
`./check.sh` against the pinned tree. The 659 main cases and 190
Windows decision cases all passed on native O3, ASan/UBSan, Pilot
and Node Wasm32. Across the separate modules and the main join,
Lean approved 1,513 sites and kept 723 runtime checks per target.
The eight case files, mutation TSV and pin manifest regenerated
byte for byte. The main join had 283 symbols, zero duplicates,
zero unresolved calls and a 704-byte maximum local fixed array total.

Stock Rust and the adapter each passed the same seven unchanged tests.
The adapter matched 560 vectors, 79 extra observations and nine private
creates. Three portable Windows path tests passed. The source contract
matched ten reads of seven fixtures. The 111 focused K faults, 133
main K entry bypasses, seven Windows entry bypasses, 110 individual
native binding errors and four wrong-value substitutions were detected.
The native grammar, typed admission and windowed normalization checks
each ran a million inputs. Admission granted 462,529. Public normalization
also agreed on slash strings of lengths 2³²−1, 2³² and 2³²+1.

The remaining Windows host calls and missing real Cargo dependent
still prevent full-crate integration. The four partial rows cover
1,680 source lines in the brief. The verified decisions are a subset
of those rows. Individual slice lengths outside the normalization
protocol remain u32. The public known-folder grant limitation at
this Exact3 pin remains. Neither Darwin nor Windows ran here.

## Compiler update 7 and review of 335a4d45

I merged origin/port/exact3 through 03cc742837. The pins for this
run are Laser 3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The harness verifies the
compiler checkout and reads the Rust toolchain from the reference tree.
The version 2 test report must identify the single requested path as
complete. A rejected mutation must report a failed test. The tests
are compiled in the normal checked mode.

### Reproducing the public failures

The table in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) names the calls,
expected messages, guards and mutation checks. I committed the failing
script before changing the implementation. I also ran a later version
of that script with the same inputs against both revisions. On Linux
the original implementation at 0d2c4f4c3c differed in 32 of 214 lines.
Three were destination refusals or cumulative callback counts for D1,
two were D2, three were D3 and 22 were D4 across native and app paths.
Staging a directory and resolving SQLite without app directories each
differed once. The replacement and the instrumented control each
matched all 214 lines. This comparison uses the unchanged Rust library
as the oracle for each input. It does not import any reviewer binary.

Copy dispatch checks the destination after the relevant grants. The
root error must precede both opening the source and asking for the
lease. ReadDir exposes two independent failure paths. A failed
directory open on the lease must reach the guest mapping with the
original io::ErrorKind. Exhausting the encoded name budget on a native
path must go through the same contextual formatting as the reference.
The 147-byte leaf places the transition at 151 bytes. A quote in a
link target separates JSON charge from raw length. Stat uses a range
of limits to avoid baking filesystem metadata into a transcript.
The timeout case holds the lock on a different open file description.
The deterministic K tests check the transition before and at expiry.

### Ownership and length representation

The adapter previously made path and display decisions while moving
host values. K now spells typed grants, selects component spans, tests
the app SQLite prefix, builds the suffix after canonicalization and
decodes directory names. The OS supplies canonicalization, errno,
handles and timestamps. The host supplies storage and runs each
requested syscall. No new Rust dependency is involved.

The old walk encoding spent bit 63 on the leaf flag. The final
component now reverses the order of the two offsets, with an empty
span reserved for an empty root. The maximum all-ones value remains
the error sentinel. A scratch native probe mapped repeated copies of
an 8 MiB block with two leading letters and trailing slashes. Starting
at 2³¹−1 on a slice ending at 2³¹+2 returned [2147483648, 2147483650).
That one-off probe is separate from the checked normalization mappings.

The large argument path keeps at most one MiB plus three bytes of
input in one decode window. K keeps total and last non-space output
positions as u64. Numeric input retains a sign and up to twenty
significant decimal digits. The digest case conversion is bytewise
ASCII and can split multibyte scalars. K tests and the generated
comparison exercise split inputs. The stock transcript checks a long
decimal, padded SHA256 and an invalid digest name that crosses the
window. Table growth saturates at u32::MAX. These changes do not
provide arbitrary-size contiguous grant, lease or dispatch storage.

### Mutation provenance

The audit and the initial sweep exposed gaps including malformed UTF-8, same-device
inode replacement, exact-fit buffers, invalid frame lengths, empty
names, interrupted hash reads, staged initialization, readdir drain,
routing and lock table cursors. The six changed implementations were
swept on the new pin. When tests changed again I reran the affected
sweeps. The 240 outcomes from that pin include 233 test refusals,
two invalid range tokens and five equivalent substitutions. The 200
outcomes retained from 9d7587d8 and 160 from 335a4d45 remain separate
in the manifest. Each original pin now participates in its digest,
as do all vendor bytes. Every unexplained survivor fails the script.
A plain full check prints the retained files and the Pilot build pin.
It also tests the entire joined replay on Pilot without mutation.

### Failed attempts and corrections

* The old adapter failed with `AssertionError: extra IO transcript mismatch`.
  D1 through D4 reproduced before the repairs. The standalone staging
  and SQLite comparison exposed two more missing prefixes.
* A scratch probe for each binding shadowed a generated parameter. I
  renamed the local. An isolated driver initially missed the preceding
  archive-free phase and stopped with `KeyError: 'bypass'`. The integrated
  check initializes the phase in order.
* A generated run continued into an adapter build with bindings from
  before the new decimal and digest helpers. It failed with E0425.
  A clean run then found a separate E0425 in the extra script. The Rust
  crate exports `exact_fs::fs_more::digest`. I qualified the call.
* One standalone adapter run compiled its first transcript with a
  146-byte filename and its instrumented control with 147. Only the two
  budget-150 lines differed. I reran the same 147-byte fixture against
  each implementation from isolated builds. The first manual replay
  used a symlink in TMPDIR and the grant correctly refused that path.
  Resolving TMPDIR matched the runner's existing behavior.
* The interruption test included the same 262144 assignment as the
  chunk-size mutant. The mutation runner stopped at `AssertionError:
  stream chunk`. I scoped the edit to efs_stream and restarted from a
  clean export. No mutation or test was dropped.

### Additional Pilot replay of the reviewer's N series

I applied each described N1–N12 edit independently to the joined
687-test program in scratch at 3214567e. The unmodified control passed.
This extra pass used only Pilot. It is separate from the per-file
sweep and the three-arm tests in the evidence.

| Edit | First failure |
|---|---|
| N1, N2 | test_efs_private_walk_edges |
| N3 | test_efs_private_utf16_edges |
| N4 | test_efs_rows |
| N5 | test_efs_private_swapped_document |
| N6 | test_efs_private_route_limits |
| N7 | test_efs_limit_16 |
| N8 | test_efs_leaf_33 |
| N9 | test_efs_transfer_0 |
| N10 | test_efs_private_more_limits |
| N11 | All 687 passed. The length guard already rules out overflow. |
| N12 | test_efs_private_signed_zero trapped on 4294967296 in u32 |

### Update 7 clean export

A clean export of fce3d743ae on Linux passed `./check.sh k` with
RUST_TREE absent and `./check.sh` against the pinned tree. The main
join has SHA-256 `a21b079bd99287207a5a27e4180ece9e4ed4b4f9ceb49700bb557fcff66d83c8`.
It has 293 symbols, no duplicates or unresolved calls and a maximum
of 704 bytes of fixed arrays per function. All eight vector files,
the sweep rows and the pin manifest reproduced byte for byte.

The main replay passed 687 cases (614 generated vectors and
73 K tests). The four portable Windows suites passed 190 more.
All ran on native O3, native ASan/UBSan, Pilot and Node Wasm32.
Lean approved 1,602 sites in the main join with 741 residual checks
per target. Including the separate Windows decision modules gives
1,610 approved and 744 residual per target. The runner refused all
120 focused mutations, 142 main entry substitutions and 7 Windows
entry substitutions. Direct calls rejected 119 individual FFI errors
and 119 replayed scalar bypasses. The 8 selected wrong answers
also changed the required observations or failed a test.

Stock Rust and the adapter each passed 7 unchanged tests. The
adapter matched 560 public vectors, 214 extra observations and
9 private create cases. It passed 3 portable Windows path tests.
The separate source assertion replay made 10 K-directed reads of
7 files. The grammar, grant and normalization comparisons ran
1,000,000, 1,000,000 and 1,000,000 cases respectively with no differences.
They included 462,529 admitted operations. The public normalize calls
also matched at 2³²−1, 2³² and 2³²+1 slashes.

The nine paired samples of 950,000 operation masks gave medians of
657,116 ns for Rust and 12,072,071 ns for K (18.37 times the Rust time).
The shared process peaked at 3,072 KiB. Each K call crosses the ABI.
This measures one mask lookup workload on a busy machine.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
1361163 12151561 3072
678107 10844519 3072
678368 12072071 3072
648464 11277940 3072
640501 9624898 3072
6660077 11412151 3072
645168 17792689 3072
633190 18045819 3072
657116 19226642 3072
```

The lock and guard growth samples used the same generated harness.
Times are nanoseconds. The last column is AVL height.

| Entries | Insert | Take | Drain | Guard | Height |
|---:|---:|---:|---:|---:|---:|
| 2000 | 36214 | 138067 | 26870 | 789686 | 11 |
| 4000 | 43154 | 229745 | 7066437 | 2226913 | 12 |
| 8000 | 231257 | 564086 | 89864 | 10174743 | 13 |
| 16000 | 6506887 | 1532721 | 186000 | 26335752 | 14 |

### Round 2 audit repairs (compiler 3214567e)

[observed] Before this round, the bypass control took the set of
bindings it had to refuse from the adapter under test. A deleted call
therefore shrank the expected set and the refused set together. The
expected sets are now the committed files `oracle/adapter-bindings`
(119) and `oracle/k-only-bindings` (23). The auditor's
`is_known_folder` fault now fails before any build.

[observed] The sweep cache took its pin from the stored record and
not from the running compiler. With the fix and a wider fingerprint,
all 15 files were swept again on 3214567e: 600 faults and 8 recorded
equivalents. One is new, in the Target pinning request
(`windows_fs.lsrk:34`), where a guard that prevents underflow is
shadowed by the next disjunct.

[observed] Insertion in descending order now covers the left rotation
cases. With the auditor's relaxed balance (X5), the descending tree
of 2,000 guards is height 12 where the ascending tree is 11. The
generated stage asserts that the two heights are equal and that every
node is balanced.

[observed] The Windows modules gained five request machines:
`win_sqlite`, `win_sidecar`, `win_create`, `win_document` and
`win_pin`. Their scripted suites replay 352 cases on all four arms.
They still run without an NT host, so the rows stay at rung 1.

[observed] Separate fresh fixtures for each library found a wrong
answer that the vectors had missed. An operand that normalizes to the
granted root was refused as "below the app root". Rust says "below the
granted root". The 315-case root transcript in `oracle/extra.rs`
showed 67 differing lines before the repair and none after. The
vectors had always written below the root, and the one root case in
the replay was an app root, where the two texts agree.

[observed] `./check.sh oversize` at 2³² bytes: 6 entries agree and
30 differ. Only `normalize`, which already streams through
`wide.lsrk`, and `digest`, which never lends the algorithm name past
its first bytes, survive the u32 loan. The rest panic in the generated
conversion. Rust answers with an error or a value, and it builds error
strings of several GiB to do so. Peak memory was about 30 GB. Passing
the path in parts would need every binding on the dispatch path to
take a window and a u64 total, and every verbatim diagnostic to be
a K prefix followed by a host append.
