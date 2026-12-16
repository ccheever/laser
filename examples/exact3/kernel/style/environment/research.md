# Environment and cell lengths

[observed] A first round of 1,510 stock examples gave 19 passes and

```text
FAIL test_ks_environment_640: pilot=Ok(0) arm1=test_ks_environment_640 0 0 arm2=test_ks_environment_640 0 0
```

Four negative radius cases exposed a missing policy. A scratch adapter
run reused the old archive and repeated the four mismatches. Rebuilding
with the corrected policy cleared them. A subsequent overlay replay of
3,628 cases distinguished all 26 skipped environment calls.

[observed] The initial 40-change sweeps rejected 35 changes in env and
29 in cells. Additional inputs cover the 256 wire kinds with indices on
both sides of the upper bound and both link states, invalid safe area
edges, signed zero, calc and comparison values. The second sweeps
rejected 40 and 39. The remaining bare-unit case is equivalent as
explained in mutation-survivors.tsv.

[observed] The first standalone run unexpectedly accepted a lower clamp.

```text
RuntimeError: laser test .../fault_narrow.lsrk --json returned 0
{"ok":true,"passed":48,"failed":0,"arms":["native-o3","native-asan-ubsan","pilot"],"elapsed_ms":4215.562}
```

The extreme values had the same saturated result. New cases include
both signs of 65,536, 65,537 and 33,554,430. The 3,804 stock vectors
now distinguish all 27 explicit changes. The standalone run passed
335 joined tests on all three native test arms and in Wasm. Stock
and integrated results matched for 153 style and 30 SVG tests. All
64 skipped bindings changed the result or failed their example.

[observed] Libm ceil and platform ceil agreed on the tested finite
operands. The separate generated-input test compares one million
combinations per entry. It runs with the optimized library. These
results leave the snapshot, publication, calculation and row ownership
gaps described in NOTES.md. The group remains partial.

## Comparison snapshot

[observed] The first 76 additional records checked spacing across
two cell sizes, enabled and disabled, before adding the constant
record and error text. The 3,881 stock records matched the overlay.
Skipping any of the eight cell bindings either changed the output
or stopped the example. All 53 focused tests passed on optimized
native, ASan with UBSan, Pilot and Node Wasm. The 40 sampled changes
to the comparison caller gave 31 refusals and nine equivalents
explained in mutation-survivors.tsv. All 23 unit changes failed.
The shared module has its own sweep table and sibling tests.

[scope] The call to Dimension::resolve belongs to style.rs. K
requests it for context-dependent variants. The adapter projects
the resolved enum, flattened nodes and numeric environment. No
Rust branch chooses sample bases, tests equality, rounds, decides
whether to retain a percentage or supplies the two sample values.
The global Arc interner still belongs to the calc work. Public
COLUMN, ROW and the three static error strings are projected from
the same K constants that the replay compares with stock Rust.

## Current-pin control

[observed] The inherited evidence used base 006, a different compiler
and a smaller set of modules. With the Linux lane environment, the
stock example reproduced all 3,881 records and the focused laser test
ran 53 tests on native O3, ASan/UBSan and Pilot. The standalone driver
uses the parent join and Cargo workspace, isolates the environment
overlay, and records the group workload on Linux as well as macOS.

[observed] The [initial nine pairs](oracle/initial-baseline.json)
matched on all seven answers and the checksum. The paired median
was +44.30% with a 3 MiB maximum process RSS for each binary. The
Rust control ranged from 41 to 99 ms, so the shared host does not
establish a performance ranking. This run predates snapshot copying.

[observed] On 4,732 examples the snapshot overlay matched Rust and
skipping any of 30 observed bindings changed the result or stopped the
example. The 851 new vectors include one nonfinite or signed boundary
in each position. The smaller replay ran 16 tests on all three builds.
K preflights the destination and copies values on replacement. Font
sizes are projected for validation. Rust still carries the family names,
external registration metadata and the public Vec across calls.

[observed] All 40 snapshot mutations were caught after adding probes
for dimensions above 255, invalid offsets and clear operations. The
first session sweep found a redundant initialization check. The
configuration read now has one guard. Name and diagnostic replay
compares the public bytes with the reference, including a strict
panic captured by an isolated process. The initial browser harness
ran other probes in that child. It failed the old vector comparison
until the subprocess branch ran first. All 4,796 existing vectors
are byte-identical after filtering only the added browser cases.

[observed] Browser substitution reuses the joined grid identifier
escape reader and calc number scanner. The K scanner preserves
strings, comments, hashes, at-keywords, dimensions, functions and
URLs. A byte stack closes implicit blocks at EOF. The 241 added
stock examples and a K short-storage check passed all three arms.

[observed] The reader scan uses the parent property table, the four
style mask words and the shared comparison dependency flags. It ran
80 additional oracle examples, including a grid carrying rem while a
percentage-only grid is present. The adapter matched 5,117 examples.
All 37 observed bindings changed the result or stopped the example
when skipped. GridTracks::reads_rem and comparison serialization
are calls to the external owners of those methods.

[observed] The 5,117-record run passed 97 three-arm and Wasm tests
and rejected 98 independent faults. Both Cargo overlays passed 153
style and 30 SVG tests. SVG did not invoke an environment binding.
Forma's vocabulary setup calls Env::default, so the additional Cargo
check requires a constructor trace and failing tests on bypass.

[observed] The new resolution and copy cases exercise all seven
font slots with absent entries, family bytes, registration IDs,
weights, styles and size words. The adapter now projects mutable
public fields on entry, including externally changed screen and
segment data. K selects the backing offset, checks input and output,
and publishes the complete copy. The offset is added before narrowing
to points. The all-ones binary32 payload is valid on admission. A
probe for that NaN exposed an untested equality boundary.

[observed] The first ten-file sweeps tried 383 changes in ten files.
369 failed, 14 were equivalent and none timed out. The [raw records](oracle/sweep-results.tsv) track the latest run per file
and are updated when a file changes.
[Reasons](mutation-survivors.tsv) include the EOF cursor in browser
comments and the second range check on font reads. Earlier browser
runs exposed missing cases at token ends and a non-advancing cursor
when a fault forced every delimiter to start an identifier. A progress
guard and direct tests cover those paths. The randomized sweeps are
samples, separate from the required deterministic negatives.

## Release baseline after snapshot integration

[observed] The [nine pairs](oracle/pre-shared-baseline.json) use 7,000 warm-up calls
and 140,000 measured calls per process. Each batch produces the same
seven answer words and checksum 108296929400000. Stock Rust took a
median 49.02 ms, the second Rust process 41.33 ms and the integrated
adapter 148.66 ms. The median of paired percentage changes was
+232.21%. Maximum process RSS was 3 MiB for each. The timing includes
allocation of Rust-facing buffers, snapshot packing and copying,
synchronization and crossing the ABI. It does not isolate those costs.
The Rust control ranged from 39.40 to 97.82 ms. The shared host and a
small process footprint limit the precision of both comparisons.

## Build and limits before the shared type update

[observed] Pointing RUST_TREE to a nonexistent directory and using
a new target directory, `./check.sh build` produced both a native
archive and a Wasm module. Its joined K source SHA-256 was
`43ae742d1d6be6cd24b1734afc2debcfe1016b25a47ce2cb2241a7c39d25c90c`,
identical to the build used by the integration checks. The group
adds no vendored fork. It uses the parent num and base 007 sources.
The browser scanner implements the part of cssparser used for
renaming region identifiers. It reuses the sibling grid escape
decoder and calc digit scanner. The tests sample CSS syntax and
do not establish equivalence for all malformed token streams.

[observed] On Linux x86-64, all 133 rounding records agreed with
the libm 0.2.16 reference. There were zero differing results
and a maximum finite error of zero ULP. Computed NaNs are compared
by class. Raw font sizes, inset samples and rectangle payloads are
compared as words. The 124 new records include 112 font projections
and 12 resolution cases.

[observed] Two earlier development failures were corrected before
the final run. The parser required an explicit unit return. The
first browser example accidentally ran work before the child-process
probe and changed the old output order. The diagnostics were

```text
K line 1519: expected a function name and return type
AssertionError
    assert data.endswith((g/'vectors.txt').read_text())
```

[scope] The adapter preserves the public Rust field layout and
converts between that layout and K-owned words on each call. The
host allocates and drops the visible vectors and strings. K owns
the capacity protocol, optional offsets, copy and publication
rules, link and warning state transitions and error bytes. The
caller owns the lock and sends diagnostics after releasing it.
There is no asynchronous work to cancel. A short buffer leaves
a snapshot uncommitted. A failed rendering may leave a prefix
in caller scratch which is discarded before retry. The ABI uses
u32 slice lengths. The overlay cannot provide Rust compile-time
construction of Rect and Env through the foreign runtime ABI.

## Group verification before the shared type update

[observed] With Rust 1.100.1, compiler 3214567e and base 007,
the pre-handoff check reproduced all 5,241 fixed records.
The three arms and Wasm passed 104 tests each. Both production
targets reported 7,152 approved sites and 3,067 residual checks.
All 109 named changes failed an actual test. The optimized generated
run compared 1,000,000 cases using seed ae11fad823763007. Each of
the 37 runtime binding bypasses changed output or stopped the example.
The original style suite exercised 17 distinct group bindings.
Stock and overlay passed all 153 style and 30 SVG tests. SVG had
zero calls to these bindings in this isolated overlay.

[observed] The first additional dependent run used Cargo's default
parallel test scheduling. Stock passed 279 tests. The adapter passed
278 and failed one elapsed-time assertion in Forma's import test.

```text
test export_dials::a_baseline_whose_references_multiply_is_refused_quickly ... FAILED
test result: FAILED. 224 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 20.59s
thread 'export_dials::a_baseline_whose_references_multiply_is_refused_quickly' (3620907) panicked at forma/tests/it/export_dials.rs:363:5:
assertion failed: started.elapsed().as_secs() < 5
```

The reproducible command now schedules both versions and the skipped
constructor run with one test thread. No cases, assertions or time
limits changed. The single parallel run cannot distinguish scheduling
delay from the additional work in the adapter.

## Shared environment handoff

The integration branch now supplies the Env constructor and grid
publisher. ks_env_new translates the absent arena into an empty tail
at word 43. The new typed grid path publishes complete rectangles
to a disjoint range, preserving every raw bit. It keeps inconsistent
user data detached until Rust asks for validation. The separate
projection is necessary because the original constructor accepts
inconsistent dimensions. K now decodes parser replies to KsEnvTerm,
checks their KsDimension payloads and distinguishes an optional miss
from a required unknown variable. The session uses KsInsetDiagnostic.

The grid bridge now lends ordered typed components, tracks and the
three possible expression references including minmax. It never
calls GridTracks::reads_rem. K walks each run including repeats,
computes dependency bits using the shared comparison reader and
projects KsRowValue into the temporary property snapshot. The
independent adapter example matched 5,241 records and rejected all
40 observed bypasses. The focused run passed 109 tests on three arms.
The additional masks cover an out-of-range dimension masquerading
as a track and high bits lost in a narrow cast. The diagnostic
and rectangle test development errors are in BLOCKERS.md.

## Shared cell handoff

The typed entry points now consume KsStyleValue and KsDimension
through the published stores and lookups and return KsError on
WrongKind. K decides whether an input is text, emits the number
or required byte length, and selects the refusal domain, row,
variant and message. The cell step precedes the whole declaration
validator. Calling the latter on a non-cell value would incorrectly
turn the optional miss into an unrelated style result. The bridge
passes the same KsEnv and screen storage in both resolution phases.
K constructs the comparison context and samples the retained tree.
The focused adapter example matched all 5,241 records with 40 of
40 individual binding skips caught. A scratch diagnostic script
initially shadowed Python's standard bisect module.

```text
ImportError: cannot import name 'bisect' from 'bisect'
[LSR0105] binary operands have different integer types: `u64` and `u32`
```

Renaming that scratch script and widening the expected cell word
to u64 in the focused test resolved the two development failures.

## Sweeps after the shared type update

Only the four changed environment files and new typed cell file
were sampled again. The first attempts exposed missing short
destination checks on detached grids, the single reset, a region
offset that could wrap around when a fault removed its check, and
two wide row fields whose truncated forms could appear valid.
The new cases pass on the original code and distinguish those
faults. The final environment runs rejected 160 of 160 changes.

The typed cell sweep returned the following four survivors.

```text
kmutate: environment/typed.lsrk: 40 seeded, 36 refused, 0 timed out, 4 SURVIVED
  SURVIVED environment/typed.lsrk:21  `tag==0` -> `false`
  SURVIVED environment/typed.lsrk:30  `>` -> `>=`
  SURVIVED environment/typed.lsrk:30  `tag==2 and as_u32(reply)>dst.len` -> `false`
  SURVIVED environment/typed.lsrk:60  `>` -> `>=`
```

[The equivalence analysis](mutation-survivors.tsv) shows that the
text fields are already equal on admission and that the second
range test handles equality. Including unchanged file results,
[the current ledger](oracle/sweeps.tsv) accounts for 423 samples,
407 refusals and 16 equivalent changes. All named seeded mutations
are checked separately in the full group run.

## Release baseline after the shared type update

The prior nine-pair run is preserved in
[pre-shared-baseline.json](oracle/pre-shared-baseline.json). The
[new measurement](baseline.json) uses the same workload and checksum.
Stock median time was 81.99 ms for 140,000 calls, integrated median
time 395.52 ms and control median time 89.81 ms. The median paired
change was +441.14%. Each process peaked at 3 MiB RSS. The second
stock process ranged from 46.05 to 168.38 ms. There is substantial
shared-machine variation. Each call now carries the typed snapshot
across the boundary and the adapter allocates scratch to project it.
These measurements include that transport. They cannot establish
the cost of each K operation in isolation.

The fleet's updated sweep guidance arrived after the samples were
taken. The manifest binds the assembled ledger to the current
replay and dependencies. It covers the actual focused K source,
compiler pin, vectors, tests, drivers and vendor bytes. The older
samples on six untouched files remain historical observations on
those files. No claim is made that the earlier sweeps used a later
driver. The full run always executes the named negative tests.

`./check.sh build` on a separate target with a nonexistent Rust
tree also produced the joined native archive and Wasm module.
The source SHA-256 was
`8540933c7e64eb86dfdb1af97c0688cb3f56549ca1889d4811db7bda701f3d1d`,
identical to the release benchmark and integrated check.

## Group evidence before moving the payload layout

The [joined library run](evidence.json) on Linux x86-64 used Rust
1.100.1, K 3214567e and base 007. Both targets approved 7,371 sites
and kept 3,142 runtime checks. The group passed 118 tests in each
of optimized native, ASan/UBSan, Pilot and Node Wasm. Stock and
integrated examples matched all 5,241 records. The generated run
compared 1,000,000 cases at seed ae11fad823763007, including the
new term projection and typed StyleValue and WrongKind conversions.

The new negative set rejected 127 of 127 edits. Test reports had
complete entries and at least one failing test per fault. The
instrumented example rejected all 40 binding skips. The unmodified
style suite passed 153 tests and exercised 18 group bindings.
The unmodified SVG suite passed 30 tests but exercised no group
bindings. Stock and adapter counts matched with zero failures,
ignored or filtered tests. All claims apply to these two files.

[The additional dependent](dependent.json) passed all 279 tests
both on the stock control and the integrated build with one test
thread. Forma called ks_env_new, ks_env_session, ks_env_term,
ks_style_env_parse and ks_style_env_reads_local_region. Replacing
ks_env_new alone with the zero binding result caused 207 failures.
This closes the dependent evidence gap left by the SVG suite.
The earlier timing failure under parallel execution remains recorded.

## Moving the payload layout into K

[observed] Before editing, the full run at a18e29cc88 reproduced
the preceding results, including the 207 failures with ks_env_new
disabled. The compiler was 3214567e49a7c269f30b969994aa3e2fde1541a2.
The pin matched the prior verification. The local base verifier now
compares vendor bytes with the newest published snapshot and keeps
the pinned digests for a standalone copy.

The Rust adapter previously chose offsets, built a mask from
optional button fonts and converted a published grid back into
four integer words per segment for a second K call. The new
ks_env_project operation accepts typed rows and a single update.
It uses a checked local word array, computes the offsets and mask,
performs the edit, and publishes typed rectangles with the shared
grid functions. The caller retains the original public fields and
lends separate backing for a replacement. Mutations of public
fields therefore remain visible. Rust releases Vec and String.
The adapter sends large copies of rectangles in u32-sized groups
and splits font bytes at UTF-8 boundaries. The test corpus does
not allocate a 4 GiB input. The text parsers still take one
binding-sized input slice. There is no doubling growth rule.

The Rust caller now passes the session word and gets a complete
KsEnvTerm. K also picks the diagnostic action and writes its
message in one operation. The host locks std::sync::Mutex, reads
EXACT_STRICT_LOCAL_INSETS with std::env::var_os and performs
eprintln! or panic! after unlocking. Typed access to other owners
still goes through the calc, grid and StyleProps interfaces.
The view contains seven KsEnvInsets rows and seven KsEnvFontSlot
rows. No new layout is required in shared/types.lsrk.

### Generated floating point observations

[observed] The first 512-case comparison caught payload loss.

```text
AssertionError: ('float mismatch', 872, '200000f87f000000000000f0', '000000f87f000000000000f0')
```

The K conversion gave 0x7ff8000000000000 when Rust produced
0x7ff8000020000000. Affected paths were the widened sides and
the two summed edges. ks_env_widen moves the sign and fraction
directly for NaNs. ks_env_edge_nan quiets the appropriate operand,
including signaling inputs. A second comparison added all 25
ordered pairs of positive and negative infinity, two quiet NaNs
and a signaling NaN. That comparison found

```text
AssertionError: ('float mismatch', 106719, '3000c0ff3000c0ff0100c07f', '0100c07f0100c07f0100c07f')
```

On this Linux x86-64 build the optimized stock expression
`v.of(&r)` returned the second NaN. Calling the same method
through `v.of(e.segment(1,0).unwrap())` on an identical copy
of r returned the first. With inputs 0x7fc00001 and 0xffc00030
the two stock answers were 0xffc00030 and 0x7fc00001. Taking
the callable Rust method through std::hint::black_box gave
0x7fc00001 for both. The widened Rust sum chose the second.
K follows the callable method. A separate target flag covers
arm64 edge selection. Only x86-64 had a local Rust oracle.

The strict method run compares the entire binary streams. The
original optimized call sites still run. The report lists each
bit difference at those sites. To be recorded as a call-site
difference, Rust must have returned both answers for the same
two input NaNs. The exact quieted input words must account for
both answers. All other differences fail the check. The reduced
1,024-case run had no method differences and 12 inline differences.
The three-arm fixed replay now compares cell float answers by
all 32 bits too. cells::space uses f64 ceil and a maximum with
zero. Either zero tie returns positive zero explicitly. There
is no f32 min or max tie to choose in these two modules.

### Entry and mutation controls

The isolated comparison matched all 5,241 records and 8,192
generated cases. The new entry control build takes public and
crate-visible operations from the overlay, including default
and clone. It uses the original Rust bodies, expands the derived
clone field by field and mirrors the two original setter effects
to subsequent readers. It selects a single method per process.
Poisoning only that entry's primary binding must change the result
or fail. The original implementation must still give the stock
answer with that same poison. This detects a restored Rust answer
even where another entry reaches the same export. The disposable
control binary is separate from the benchmark and Rust suites.

[observed] The first focused builds produced these errors.

```text
[LSR0002] expected binding name; found `out`
expected `KsVec2`, found `&KsVec2`
expected `KsRect`, found `&KsRect`
error[E0425]: cannot find function `refuse_call` in this scope
error[E0428]: the name `segment_term` is defined multiple times
```

The fixes were a local rename, passing the two small records
by value, qualifying the test hook at the crate root and naming
the adapter helper segment_projection. The rerun caught 57 of
57 original-body substitutions.

The two changed implementation files were sampled separately
with --fast, --max 40 and --jobs 2. The project stage replays
385 recorded Rust validity vectors alongside publication, bounds,
sample, term and notification tests. The env stage selects only
the environment cases from the core replay. A first project sample
preceded the target-specific NaN correction. Its two equivalent
survivors also appeared on the final source.

```text
env.lsrk: 40 seeded, 39 refused, 0 timed out, 1 SURVIVED
project.lsrk: 40 seeded, 38 refused, 0 timed out, 2 SURVIVED
```

The fast stages rejected 38 each. The complete replay rejected
one further env change. The three equivalences are in
[mutation-survivors.tsv](mutation-survivors.tsv). Each of the
other ten files retains its prior samples. The prior manifest
preserves the original pin and dependency hashes. The present
manifest also checks those ten file digests against the prior
ones. Overall the ledger holds 463 samples, 444 refusals and
19 equivalent changes with zero timeouts.

## Group evidence before the archive audit

The full run on a new Cargo target used Rust 1.100.1, K 3214567e
and base 007. The [evidence](evidence.json) records 7,431 approved
sites, 3,148 residual checks, 1,368 functions and 796 verified
functions on each of native64 and wasm32. The native archive and
Wasm build with a nonexistent Rust tree and the benchmark had the
same production source SHA-256 as the integrated run,
`43b17d888bd0a108000d0d38d5896fcfc87fbd89965d4f168c6b41e7893057ac`.

The two examples matched the 5,241 records byte for byte. All 139
tests passed in each of native O3, native ASan/UBSan, Pilot and
Node Wasm. The generated run compared 1,000,000 cases at seed
ae11fad823763007. The float generator compared 16,384 cases at
seed 5ba771813139278f. Each callable method stream held 16,681,644
bytes with SHA-256
`edad5eaf5da4866c123296136284e81b2b9a1e8b4c921b4cbd4490a540963b95`.
There were zero method differences and 13 optimized call-site
differences with two NaN inputs. See rung2.floats.inline_differences
for every affected case and pair of bit patterns.

The full run rejected all 147 named K faults, 38 binding skips
and 57 Rust body substitutions. Each build passed 153 unmodified
style tests and 30 unmodified SVG tests. Style exercised 17 group
bindings and SVG exercised none. The group evidence makes no
claim about the combined crate's coverage.

The release [benchmark](baseline.json) included 7,000 warmups and
nine paired samples of 140,000 calls. The stock median was 37.56 ms,
the adapter median 147.65 ms and the second stock median 38.11 ms.
The median paired change was +294.09%. Peak RSS was 3 MiB in every
group. Stock results ranged from 21.98 to 40.68 ms. These are
end-to-end numbers including projections on a shared machine.

[The dependent](dependent.json) passed all 279 unmodified Forma
tests on both builds with one test thread. The adapter reached
ks_env_new, ks_env_parse_term and ks_style_env_reads_local_region.
The smaller binding set reflects the fused parse and projection.
Skipping ks_env_new caused 207 failures. The offline repository
check passed all 22 validation tests and the LLP reference scan.

## Archive audit

The initial extraction at da91ff8bfb failed before the Rust build.

```text
RuntimeError: git rev-parse --verify '3214567e49a7c269f30b969994aa3e2fde1541a2^{commit}' returned 128
fatal: not a git repository (or any parent up to mount point /var/cache)
```

The check now verifies the commit printed by laser --version
against the environment pin. It writes the resulting identity,
rustc --version, proof counts and observations in the target
directory. The ordinary driver requires RUST_TREE for comparisons.
The K build explicitly unsets it. Both Cargo arms disable LTO.
The benchmark reads its workload size from the executed Rust
example. The first run used wait4 directly from Python. It gave
120,995,840 bytes for every child. In a separate probe, changing
the driver allocation from 0 to 20 to 100 MiB gave the same Rust
binary peaks of 12,288, 32,256 and 134,400 KiB. I discarded these
measurements. Running the same probe through the external time
program from PATH reported 2,359,296 bytes in each case. The new
benchmark reads GNU time in KiB or Darwin time in bytes.

SILENT-FINDINGS lists two false alarms for kernel/style and
zero real, void or unchecked hits. The only binary32 zero literals
in group code are now bound to typed locals. The cell calculation
uses a binary64 half. K tests cover both signs of zero, adjacent
subnormals, infinities, NaNs, cap boundaries and word offsets.
The new cell vectors exercise the adjacent binary32 values around
half a cell and one and a half cells. The 40 snapshot samples all
failed the fast stage. Of 40 cell samples the fast stage rejected
38 and the full replay rejected one more. The remaining change
is equivalent at a bare two-byte suffix. The other ten units
retain the samples and compiler pin from the previous manifest.

The float comparison now follows the audit rule for NaNs. It
requires NaNs on both sides, retains their raw bits in the report
and requires bit equality for every other value. The deterministic
K helper tests still pin intentional payload operations. The
generator checks both the callable method and the inlined sites.
The fixed cell example uses a single NaN representative per
input sign. Signed zero always retains its exact bits.

### Reproducing the archive run

I ran the following at the Laser repository root with the pinned
environment and a fresh directory outside the checkout for each
archive. The full run and standalone build used commit 9c580a4eb76a.
The benchmark used 120baec6c6bf, which changes only timing and its
report. I used separate target directories for all three invocations.

```bash
git archive HEAD | tar -x -C "$archive"
cd "$archive/examples/exact3/kernel/style/environment"
unset LANE_ROOT EXACT3_BASE
export KS_FAULT_JOBS=2
CARGO_TARGET_DIR="$full_target" ./check.sh
(unset RUST_TREE && CARGO_TARGET_DIR="$build_target" ./check.sh build)
CARGO_TARGET_DIR="$bench_target" ./check.sh bench
```

[Archive evidence](archive.json) covers the entire extraction. In
sorted relative path order, the tree digest includes the path,
a NUL byte, then either the file's binary SHA-256 or the bytes of
`link:` and the link target. A separate digest covers each file
or link's decimal lstat mtime in nanoseconds followed by NUL.
I compared both digests and the file count before and after each
archive's commands. Output reports stay in environment-run under
the selected target. The checked-in copies are published separately.

The second archive contained 68,783 files and links. Both digests
were unchanged after the [benchmark](baseline.json). Each measured
batch had 140,000 calls after 7,000 warmups. All seven individual
answers and the batch checksum matched across all 27 executions.
The stock, integrated and repeated stock medians were 41.76,
159.27 and 42.53 ms. The median of nine paired changes was
+284.25%. Each arm peaked at 3 MiB RSS. The repeated stock
range of 23.02 to 47.79 ms shows the variability on this host.
These measurements include the cost of projecting Rust fields
and copying the public vectors. They do not isolate K execution.

### Verified observations on Linux x86-64

The first archive retained the same 68,783 files and links and
unchanged digests after both commands. The tool identities were
`laser 0.1.0 git=3214567e49a7c269f30b969994aa3e2fde1541a2` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`. The live pin agreed with
the installed compiler. I followed the final pin instruction in
the audit instead of the earlier 378c10b8 reference. Cargo ran
offline and locked with release LTO disabled for both arms.

All three invocations used the same joined production source,
SHA-256 `df566a13a41393ed6b7dbc228201a674d0478eea9768707f7ff011c26bd35fe9`.
Native and Wasm verification each reported 7,431 approvals and
3,148 residual checks, 796 verified functions of 1,368. The
standalone build ran without a Rust tree. The 5,241 fixed records
matched on both arms. With seed ae11fad823763007 the generator
matched 1,000,000 cases, including direct comparisons of required,
optional and named terms in each iteration.

The 16,384 float cases per mode produced 16,681,644 bytes per
stream. All non-NaNs matched bitwise, including signed zeros.
The callable method agreed on all NaN bits too. The inlined
comparisons recorded 13 payload differences. All four ceil
comparisons of 65,536 values each recorded zero differences and
zero maximum ULP distance against libm 0.2.16. There is no
macOS arm64 measurement in this report.

The three native test arms and Node Wasm passed 142 tests each.
The check refused all 151 named faults and detected every one
of 38 binding skips and 57 original-body substitutions. The
sweep verifier reproduced 184 input hashes and checked the 463
sample records, including the 19 documented equivalents. No
sample timed out.

The unmodified Rust suites passed 153 style and 30 SVG tests
each on stock and integrated builds. Style reached 17 group
bindings and SVG reached none. The 279 Forma tests passed on
both builds. Forma reached ks_env_new, ks_env_parse_term and
ks_style_env_reads_local_region. The control that skipped
ks_env_new failed 207 tests. All claims apply only to the
environment group's overlay. The two rows match the assignment,
the newline counts in the Rust pin and the unique paths in the
archive's coverage files. Rect::new and Env::new still require
a Rust constant evaluation capability the binding lacks.

## Six published environment callbacks

The integration at 2eb275736a changed the parent source join and
the signature of calc::bridge::flattened. The lead reported E0061
at the two old calls. The new group projection only borrows
`flattened(n)`. It takes the node tags and flattening function
from the calc adapter. The fields, dependency selection, missing
leaf and sample now come from K. No host calculation helper or
precomputed answer is included. The parent adapter's rewrite
for the old two-argument calls is no longer needed here.

The first call to shared/vendor.py stopped in the parent loader.

```text
File "oracle/groups.py", line 25, in groups
    assert sorted(assigned)==sorted(r["rust_path"] for r in csv.DictReader(table)), name
AssertionError: storage
```

The storage ledger has a header only. Its NOTES.md identifies
the parent ledger as owner of those twelve rows. I selected exactly
the assigned paths in scratch and ran the unmodified lead join
there. The consumer command was
`python3 -B shared/vendor.py "$out/api.lsrk" projection insets calculation`.
The group driver now performs this same ledger check in scratch,
runs the lead source join, then uses the lead module selector to
verify every import. No declarations are copied into this group.
The parent aggregate lists the two group paths alongside their
owning ledger. The group check verifies the aggregate count, kind
and claim ceiling separately and rejects other owners of either path.
The aggregate needs the new K paths when the lead next refreshes it.

The preceding sweep verifier reported changed replay and vendor
inputs after the merge. The prior manifest is retained in
oracle/sweep-archive.json. The two changed K files have fresh
samples and all eleven unchanged sources match the previous
hashes. The verifier now removes zero-valued expected counts
before comparing counters for Python 3.9 compatibility.

### Runtime paths

| Published callback | Work performed on each call |
|---|---|
| ks_env_hooks | Link the current session while preserving strict and warning state. The same shared hook module decodes segments and writes segment and region CSS. |
| ks_style_props_row_projection | Read the typed entry from the K property table during the mask scan. |
| ks_env_root_font_readers | Consume the view carrying comparison dependencies and report the exact root-font mask. |
| ks_env_region_substitution | Return point bits from the authored region with safe-area fallback. Pass unrelated values through unchanged. |
| ks_calc_substitution | Resolve a plain safe-area term and its offset with the calculation owner's narrowing rule. |
| ks_calc_environment_lookup | Sample a borrowed comparison into a separate tree. Keep status 2 and its missing-leaf marker. |

The cell reader's field span has 36 words followed by the four
words of each supplied rectangle. K writes its own offsets and
flags, reads only requested local edges and reports diagnostics
to the adapter in edge order. The host still exposes the public
Rust fields, supplies mutable backing, lends the style and grid
projections and performs the mutex and requested host effects.
The strict publisher and separate incomplete-grid representation
are unchanged. Constant construction is still blocked. Recompiling
the scalar probe returned E0015 with Rust 1.100.1.

### Boundary and mutation findings

The first projection test exceeded the K local record limit and
tried to take a subspan of a record slice. See BLOCKERS.md for
the full diagnostics. The K tests now use separate arrays.
An additional native probe called ks_env_properties with the
last mask bit set, a rem comparison at row 255 and destination
words initialized to 19. It observed these lengths and statuses.

```text
255 rows 2
256 rows 1
257 rows 2
```

Both refusals preserved all four destination words. The successful
case returned only the last bit. The first hook test assumed that
100 bytes held the decimal spelling of the smallest subnormal
plus the segment CSS. All three builds returned false in
test_ks_env_imports. The corrected test requires the short reply
and an exact retry length in the larger buffer.

```text
environment/readers.lsrk: 40 seeded, 38 refused, 0 timed out, 2 SURVIVED
environment/callbacks.lsrk: 40 seeded, 37 refused, 0 timed out, 3 SURVIVED
```

The first reader sweep accepted treating every projected row as
a comparison and relaxing the offset check. I added a grid-only
request with an empty comparison pool, a reserved all-ones offset
and the following u64 value. K rejects the reserved offset before
narrowing. The existing tree reader checks the actual word range.
The final reader sweep refused all 40 in the fast stage.

Two callback survivors change an offset check at equality. Zero
remaining words always fails the immediately following span test.
The third accepted change confused an all-ones NaN returned with
a diagnostic and an invalid read. On the new local fallback case
the unmodified focused run passed all four tests. Replaying that
one change failed test_ks_env_local_nan_notice. The named faults
include the same edit. The resulting sample ledger contains 503
cases with 482 refusals, 21 documented equivalents and no timeout.
The first named-fault preparation found two nonunique patterns.
The selectors now identify single sites. A scratch probe reading
the TSV during an edit reported a short row. The subsequent
complete read checked every selector against its focused source.

### Archive results after callback integration

The archive came from 8f31c641a8ac. It ran the full command, the
standalone build with no Rust tree and the nine-pair benchmark on
Linux x86-64. The commands and digest method are the same as in
the previous archive run. The three joined source hashes agree
on `e4b726fb25883b359556f3fc87fdda372ab6516e8c288544a3bfc8423c76844e`.
The lead module generated for all three checks has SHA-256
`2e7231fdfeab12a22362649aa7ba244b653f01e404e2cb81673b320dd380ad1d`.
The installed compiler at 3214567e reported 9,300 Lean approvals
and 4,184 residual checks on both targets. The full joined library
has 1,748 functions, 1,006 verified. These totals include the
other groups that arrived in the integration merge.

The pin's Rust 1.100.1 and the overlay matched 5,241 records.
The generator compared a million cases using ae11fad823763007,
including both the original and shared decode and browser entries.
All 16,384 cases per float mode agreed by class on NaNs and by
bits otherwise. The 13 raw NaN differences were confined to the
inlined Rust comparison. All four ceil measurements had zero
ULP distance over 65,536 values each.

All 148 tests passed in the three native arms and Node Wasm.
All 164 named faults, 40 binding skips and 57 original-body
substitutions were detected. The unmodified style and SVG suites
passed 153 and 30 tests per build. Style reached 18 group bindings.
SVG reached none.

Across nine release pairs the 140,000 calls after 7,000 warmups
took median times of 62.17 ms for stock and 210.95 ms for the
adapter. Median paired change was +255.67%. Both peaked at
3 MiB. The repeated stock median was 97.98 ms and ranged from
43.92 to 123.79 ms. Timing on the shared machine was noisy.

Forma passed 279 tests in each build and exercised ks_env_new,
ks_env_parse_term and ks_style_env_reads_local_region. Disabling
ks_env_new caused 207 failures. The full command, build and
benchmark left the content and modification-time digests of
all 85,500 archived files and links unchanged.
