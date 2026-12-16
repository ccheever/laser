# exact-fs independent audit response

## Round 2 review at 31a620780c (compiler 3214567e)

The verdict was VERIFIED WITH GAPS. Two findings (G1, G2) and two
observations (X3, X5) follow, then a wrong answer I found myself (R1).
The counts for G1 to X5 come from one unedited `./check.sh` on Linux
at c5c46d0dab, compiler 3214567e, which passed in 6 min 12 s. A clean
`git archive` export also passed `./check.sh k` with RUST_TREE unset.
The R1 repair at 9d88fb3ada changed some counts. Its section gives
the final ones, from an unedited `./check.sh` that passed in 10 min
37 s.

### G1 · The adapter's bindings were not pinned

Change. `oracle/adapter-bindings` lists the 119 bindings the adapter
must call. `oracle/k-only-bindings` lists the 23 exported bindings
that only K calls. Both files are committed, sorted and disjoint.
`binding_contract()` in `oracle/run.py` checks the call sites in
`oracle/adapter/*.rs` against the first list. It runs at the start of
every mode except `k`, so `./check.sh adapter` and the whole check
fail before any build. `individual()` also checks three sets against
the committed lists, not against each other: the traced bindings, the
replayed bindings and the bindings with no direct caller.

Check. I applied the auditor's fault to a copy of `oracle/`:
`is_known_folder` answers through Rust `strip_prefix` and never calls
`efs_known`. `binding_contract()` refuses it with `adapter call sites:
missing ['efs_known'], unexpected []`. The unedited check records
`required_direct` (119) and `no_direct_adapter_call` (23) in
evidence.json and refuses all 119 bindings one at a time.

### G2 · The sweep reused results from older compilers

Change. `oracle/sweep.py` now reuses a file's result only when the
stored pin equals the running compiler (`LASER_PIN` or `K_PIN`) *and*
the hash, recomputed with that pin, matches. `prepare()` asserts that
the Pilot checkout it builds is the running compiler. The hash now also
covers the full Pilot program for the file (shared declarations,
regressions and committed vectors), `pilot.rs`, `sweep.py`, `audit.py`
and `order`. The sweep follows the fleet rule: `--fast` first runs only
the tests that reach the mutated file, the whole Pilot replay runs only
on faults the fast stage accepts, and each file gets `--max 40` and
`--jobs 2`.

Check. The hash changed, so this run reswept all 15 files on
3214567e. It seeded 600 faults, retained none, and every entry in
`oracle/sweep-pins.json` names 3214567e. The 440 rows for the 11
unchanged main files are byte-identical to the committed rows, which
the auditor's fresh sweep also reproduced. They contain the same
7 survivors, each recorded as equivalent. The four Windows files
gained K since round 2, so their faults are new. They gave one
survivor, `windows_fs.lsrk:34` (`s.index>=count` became `>`). It is
equivalent: when the index equals the count, the next disjunct
`count-s.index<=1` refuses. It is recorded in `mutation-survivors.tsv`.
Totals: 600 seeded, 587 refused by tests, 5 invalid range syntax,
8 recorded equivalents.

### X3 · An exhausted path prefix survived the replay

Change. `oracle/regressions/fs_roots.lsrk`,
`test_efs_private_exhausted_prefix`, adds the auditor's pair to the K
replay, with a case on each side of the guard. Prefix `/a/` against
the exhausted path `//.///` is false. Against `//.///a` it is true.
The reverse order is true, and `efs_protect` accepts the exhausted
spelling. Mutation row `private_exhausted_prefix` (the X3 edit) is in
`oracle/mutations.tsv`.

Check. The replay now refuses X3 (the focused stage refused 122 of
122 rows). `generated.rs` still refuses it too.

### X5 · Only ascending insertion tested AVL balance

Change. `test_efs_private_descending_guard` inserts `c`, `b`, `a`. The
third key forces a right rotation, and the test asserts the new root,
child links and heights. `oracle/grammar.rs` `growth()` also rebuilds
the 2,000 to 16,000 entry trees in descending order. It asserts that
every node is balanced within one and has height `1+max(children)`,
and it records `descending_heights` in evidence.json (11, 12, 13, 14,
the same as ascending). Mutation row `private_descending_guard`
(the X5 edit) is in `oracle/mutations.tsv`.

Check. The focused replay refuses X5. With X5 applied to a clean
export, `./check.sh generated` fails at `grammar.rs:276`: the
descending tree of 2,000 entries reaches height 12 where the
ascending one has 11.

### Other items in "What 31 reviews found most often"

1. Controls for each entry: 119 bindings refused one at a time, and
   142 main entry substitutions plus 12 Windows entry substitutions
   refused.
2. Vendored base: both files equal snapshot 007, the newest, and
   `STALE-BASE.tsv` lists nothing for this directory.
3. Limits: lock and guard growth saturates at u32::MAX. A single
   ABI loan larger than u32 is still open for dispatch paths, lease
   fields, grant tables and diagnostics. Only `normalize` is passed in
   parts. See BLOCKERS.md. This is untested and is not claimed.
5. No floating point in the K or in adapter decisions.
6. and 7. G2 above. The stock suite passes 7 of 7.

### R1 · The granted root was called the app root (found in this round)

How I found it. I probed the 4 GiB limit (below) and then mid-size
paths. Separate fresh fixtures for each library showed a wrong answer
with no length involved. Every operation whose operand normalizes to
the granted root itself (`ROOT`, `ROOT/`, `ROOT/.`, `ROOT/d/..`)
answered `operation needs a path below the app root`. Rust answers
`below the granted root` (`fs.rs:603`, `Below.name`). An `app:/data`
flock without a lock table also answered `flock requires a session
LockTable`, where Rust first refuses the missing leaf
(`app_fs_unix.rs:649-651`).

Vector first. `oracle/extra.rs` `granted_roots()` runs 17 operations
on five spellings of the root, and rename and copy in both directions,
under a native grant, `home:/g` and `app:/data`. That is 315 cases on
each library. Before the fix the two transcripts differed in 67 lines.

Change. K chooses the root's name from the namespace
(`efs_below_reason`, `app_fs_unix.lsrk`). The adapter's `Parent`
stores that reason and passes it back to `efs_unix_detail`, which has
the new reason 33. In `efs_dispatch`, `efs_app_flock` refuses an app
root with no leaf before the lock table, and `efs_dispatch_error`
gives it the app-root text. The new binding is the 120th entry in
`oracle/adapter-bindings`.

Check. The extra transcript (530 lines) equals Rust's. The K tests
`test_efs_private_root_reason` and `test_efs_private_app_flock_root`
cover both sides of each new branch, and focused rows R1 to R3 are
refused.

Sweep after the repair. Editing `fs.lsrk` and `app_fs_unix.lsrk`
changed the 40 faults kmutate samples in them. Ten survived. Nine
now have tests on both sides of the guard, in
`oracle/regressions/fs.lsrk` and `app_fs_unix.lsrk`:

- an absent destination is not inspected
- protected-tail bounds
- reach stop by device and inode
- perform copy and realpath requests
- Rust's four missing-leaf and missing-parent texts
- the line-error buffer bound
- removal progress
- `invalid entries`

I applied each fault by hand, and the file's Pilot replay refused it.
The tenth, `fs.lsrk:199` (`<` became `<=`), is equivalent: the empty
tail breaks the loop. It is recorded in `mutation-survivors.tsv`.

Final counts at 9d88fb3ada:

| Check | Result |
|---|---|
| Three-arm replay | 698 cases (614 vectors, 84 K tests) |
| Focused mutations | 125 of 125 refused |
| Lean, native64 and wasm32 | 1,605 approved, 744 residual each |
| Wasm under Node | 698 |
| kmutate | 600 faults: 587 refused by tests, 4 invalid syntax, 9 recorded equivalents, all under 3214567e |
| Bindings | 120 refused one at a time |
| Whole-library bypass | 143 entries rejected |
| Extra observations | 530 |
| Seven Rust tests | pass through the adapter |

The four Windows files kept their recorded results (same pin and
hashes).

### Open · Public inputs of 2³² bytes or more (R12)

The auditor listed this as untested. I tested it. `./check.sh
oversize` (`oracle/oversize.rs`) maps 2³²-byte strings and calls
12 public entries on both libraries. It **fails**. The result is in
BLOCKERS.md and REPORT.md. `normalize` and `digest` agree with Rust.
The others panic in the generated u32 conversion of a single loan,
while Rust answers:

- `is_known_folder`
- `open_read`
- `run`
- `resolve_sqlite`
- `resolve_known_folder`
- `LockTable::take` and `unlock`

Passing these fields in parts needs a windowed protocol through
namespace, dispatch, grant selection, the reach walk and each verbatim
diagnostic, as `wide.lsrk` already does for normalize. That work is
not done. At 9d88fb3ada the mode reports `oversize same 6 differ 30`
over three input shapes (all slashes, a long `/tmp/` name, a long
`app:/` name). It is not part of the default check: one run took
18 min 47 s with the build and peaked near 30 GB, mostly in Rust
building multi-GiB answers.

### Not done in this round

No Windows host was available, so the four Windows rows stay partial
at rung 1, with the new scripted suites noted in coverage.csv. The
bench was not rerun. There is no dependent for rung 3.

## Refuted review of the 335a4d45 build

The reference is Exact3 fa6a2bcc. This response covers D1–D4, N3,
N5, N12, A1 and K1 from the review of the 659-case main replay.
The replacement compiler is 3214567e. Run `./check.sh` from this
directory with the environment in [README.md](README.md).
The results below are from Linux. The reviewer used Darwin with an
explicit SDKROOT after the default SDK failed to link.

### Public calls and results

I committed the original failing calls in 0d2c4f4c3c and lowered the five
affected source rows pending verification. The comparison failed at
`extra IO transcript mismatch`. The current oracle/audit_calls.rs runs
through oracle/extra.rs unchanged against each library. I also compiled
the final script against the pre-fix implementation from that commit.
It differed on 32 of 214 observations. The replacement agrees on all
214. The script includes the reviewer's named cases and neighboring
inputs. The reviewer's full 9,466-line harness was unavailable here.

| Finding | Change | Regression |
|---|---|---|
| D1 | K checks the app destination after validating grants and before calling the source provider. It formats the refusal in efs_unix_detail. | Copy doc:/dir/f.txt to app:/data/ with both providers and all grants. The result is Io with `filesystem: operation needs a path below the app root`. The provider count stays zero. A valid destination calls it once. |
| D2 | The document branch opens the directory and propagates the original io::Error into the guest mapping. The old conversion through FsError lost NotADirectory. | ReadDir on doc:/dir/f.txt through a directory lease naming a regular file returns `document ENOTDIR: doc:/dir/f.txt` with both grant sets. This reproduced on Linux. |
| D3 | Ordinary app CopyFile uses the same destination check before source open. | Copy app:/cache onto itself. Expect the same Io as D1. A distinct file destination still gives IsDirectory for a directory source. Also test a missing source and root destination together. |
| D4 | K computes name charges and supplies the limit diagnostic. Native and app IO keep their filesystem context through the error conversion. | A 147-byte leaf costs 151 bytes including quotes and array delimiters. ReadDir returns `filesystem: storage result exceeds its byte limit` at 16, 17, 20, 21, 24, 25, 140, 147, 148, 149 and 150. It succeeds at 151. Both spellings run on disk. |

Two related calls failed before 9d55f598c5. Staging a directory
and resolving a granted app SQLite path without directories both
dropped the filesystem prefix. These cases and a directory in place
of a database now use the same Rust comparison. K supplies their
diagnostics and the directory-source error context. OS detail still
comes from the host.

### Guards and charges

The named substitutions run on the three laser test arms through
oracle/mutations.tsv. Tests are in oracle/regressions/ beside the
module-specific cases found by the sweep.

* **N3** decodes DBFF DFFF as U+10FFFF, checks D800 DC00 and rejects
  adjacent invalid low units. Lowering the maximum to 57342 fails.
* **N5** changes only the inode while keeping the device. Refusal
  must leave the output untouched. Separate calls change only the
  device and match both fields.
* **N12** checks `-0`, padded negative zero, `-1`, bare minus and
  `+0`. A checked addition in place of wrapping negation traps on zero.
* **N11** was equivalent. Before adding a slice length to the digest
  count K checks the remaining u64 range. The six previously fixed
  mutations M4, M5, m2, m8, m9 and m10 remain in the focused suite.

**A1** has two independent checks. The K replay tests exact and
one-byte-short limits. In the native bridge the following successful
substitutions must each change a specific line of the stock transcript
while the process exits normally.

| Fault | Binding result | Observation |
|---|---|---|
| A | efs_quote_size returns length plus two | A link target ending in a quote needs 18 bytes. Compare limits 16 through 19. |
| C | efs_timeout returns zero | A second open contends with an existing lock. Observe the busy error and whether at least 40 ms elapsed. K also checks the 39 and 40 ms decisions without a clock. |
| G | efs_stat_size returns 64 | Stat on a four-byte file at every budget from 60 through 150. The fixed K case with mode 420 and timestamp zero costs 93. |
| Final charge | efs_finish returns success | The escaped link target must be refused below its encoded size. |

The other wrong answers target guard, identity, admission and publication.
For every directly invoked binding the runner also injects an FFI error
and separately returns a recorded successful scalar before the call.
A marker set after the FFI call must be visible before the wrapper
publishes the answer. The replay control must fail on the missing call
by name even if the scalar is correct. The controls run in fresh
processes with generated scratch bindings. A separate Pilot check
substitutes a default body for each public K function. These controls
check reachability and selected observable outcomes. They cannot rule
out every possible substitution after a real call.

### K1 and the compiler change

The steering instruction requires preserving unchanged sweeps. The
final check prints each retained row and records its original compiler
and retention status. I verified the old digests before extending the
fingerprint to cover the recorded pin and every vendor file. The
fingerprint also covers the source, applicable cases, Pilot driver,
seed, sample size and stored outcomes. The full replay includes all
new regression files. Each per-file sweep includes its own regressions
alongside the common tests and vectors.

| Original compiler | Implementations | Seeded | Test failures | Invalid syntax | Equivalent |
|---|---:|---:|---:|---:|---:|
| 3214567e | 6 | 240 | 233 | 2 | 5 |
| 9d7587d8 | 5 | 200 | 196 | 2 | 2 |
| 335a4d45 | 4 | 160 | 159 | 1 | 0 |

Only the first row was seeded during this repair. It covers app_fs_create,
app_fs_unix, documents, fs, fs_more and lib. The final clean run reused
these results too. See mutation-survivors.tsv for all seven equivalences.
The old fs maximum assignment is no longer sampled. Syntax rejections
are reported separately. Focused mutations and bypass checks run afresh.

### Ownership, limits and host differences

K now selects component spans for grant paths and parent and leaf
lookups, joins the canonicalized prefix and unresolved suffix, checks
SQLite namespaces, formats grant spelling, decodes directory names
and handles the public errors above. The host calls canonicalize, lends
bytes, invokes providers and retains handles, mutexes and callbacks.
K directs the transitions around those calls. No serde derives or
floating-point operations enter the adapter decisions.

Large argument decoding uses bounded windows with up to three bytes
of lookahead. Numeric flags preserve the sign and compact leading
zeroes. Long digest errors uppercase in pieces. Directory walk offsets
use both full u32 words. Lock and guard growth saturates at u32::MAX.
The checks cover the ABI boundaries of normalize, small windows,
positions above 2³² and the additional large arguments. The attached
evidence does not establish parity for arbitrary 4 GiB dispatch paths,
lease fields, grant tables or diagnostic payloads. These still require
a contiguous u32 loan and can fail in the generated binding.

Both vendored base files match the newest snapshot 007. The directory
name records their original source. All eleven grants files match
the merged tree. The older SHA-512 compression helper remains pinned
separately and is covered by the digest comparisons. The four Windows
effect rows stay partial. There is no real dependent for rung 3.

## Earlier review at 9d7587d8

The second reviewer confirmed ten source rows and the replayed test
row at rung 2. Four Windows host rows were untouched at that time. That run
used compiler 9d7587d8, Rust 1.100.1 and Exact3 fa6a2bcc. Run `./check.sh` for the checks below. See
[README.md](README.md) for the environment and host requirements.

### F1 · Path length at the ABI boundary

I ran oracle/wide.rs against the previous bridge before changing it.
At 4,294,967,296 slashes the bridge panicked with OverflowTrap.
The reference returned the single slash at that length, one byte
shorter and one longer. All three now agree. The test maps the same
8 MiB read-only block repeatedly into a contiguous address range.

wide.lsrk keeps u64 input and output positions. K scans windows in
reverse, counts unresolved parent components and selects the exact
byte ranges to retain. The host moves those ranges and supplies the
next loan. K also determines the error, and the complete original
spelling follows its diagnostic prefix. Error detail lengths use u64.
The public Unix normalize entry switches at one MiB. Other APIs with
individual u32 slice parameters retain that boundary.

* oracle/wide.rs compares a million generated inputs with the original
  Rust normalize function, including refusals and complete diagnostics.
  Windows of 1 through 19 bytes split dots, names and multibyte scalars.
* oracle/extra.rs compares the public entry on both sides of the
  switch and for surviving names, parent cancellation and errors.
* oracle/edges.lsrk exercises absolute offsets crossing 2³², exact-fit
  output, insufficient space, incomplete components, parent overflow
  and invalid loans. Both the K tests and the real Rust calls run in
  the full check.

### F2 · Four surviving replay mutations

The replay now checks each of the reviewer's surviving edits directly.
oracle/mutations.tsv seeds the following four edits in the three-arm
mutation stage. oracle/regress.rs generates the path and numeric rows.

| Mutation | New observation |
|---|---|
| m2, right-heavy threshold 1 to 2 | After two ascending keys the AVL root stays at the first key. After three it must be the second key with the expected two child offsets and height two. |
| m8, slash to dot in the initial anchor | `././` against the exact eight bytes 00 2f 00 2e 61 2f 2f 00 and against `./x`, plus `./` against `x` and `..` against `../x`. |
| m9, timeout cap 600000 to 599999 | 599999, 600000, 600001 and the reported plus-prefixed i32 maximum followed by newline. |
| m10, mode mask 4095 to 2047 | 2047, 2048, 4095, 4096 and the reported signed spelling. |

m2 affects structure even when membership agrees. The private
right-heavy test checks the rotation itself. The other cases compare
with Rust path components, integer parsing, masking and clamping.

### F3 · Plausible incorrect binding results

The extra host script now attempts a copy to the same spelling, a hard
link to that file and a distinct target. It observes both the result
and the original bytes. Before the fix, the two refusals omitted the
`filesystem: ` prefix in the adapter. K now produces the full diagnostic
in efs_copy_detail. The same script compares the guarded resolver's
raw error for a protected role and an unrelated role.

oracle/run.py substitutes successful but incorrect binding results.
The copy and guard substitutions must change their specific host
observations with the program still exiting successfully. It also
forces admission and substitutes a whole-path publication span.
Evidence records each affected suite in integration.wrong_answers.
The separate first-call FFI errors demonstrate reachability. They
are distinct from the wrong-value comparisons. The two helpers
efs_protect and efs_native_prefix run inside K and are exercised
through K replay and the generated differential.

### F4 · Grants dependency

I copied the current grants files at 49a000de2, including the seven
changed files and process.lsrk for gr_after_separator. All eleven
match the source bytes. The join uses only scheme matching from
origin.lsrk. The typed grant interface already receives parsed origins.
Native module operations remain one entry per name to preserve commas,
empty names and NUL. oracle/admission.rs compares a million admission
decisions and denial messages through the real adapter, including
long and non-ASCII hosts, local networks and subdomains. Both shared
base files remain byte-identical to snapshot 006.

### Reproduction at that revision

The compiler's Pilot build now includes the pinned std directory
needed by laser-ir. The Wasm runner looks for wasm-ld on PATH and
then in the Rust host toolchain. If both are missing it records the
link and execution gap and continues with the integration tests.
Both Lean checks remain mandatory.

## Round 1 · Original findings and repairs

The first audit refuted the port. I marked the affected rows partial
in d386f06bd and started with the unsafe acceptance in F3. Run
`./check.sh` for the differential, mutations and integration, then
`./check.sh bench` for the mask microbenchmark. The reference is
Exact3 fa6a2bcc. That Linux run used Laser 2f0700f0 and Rust 1.100.1.
[The README](README.md) lists the required environment and toolchain.

## F3 · Known-folder protection and link identity

Before the repair the first four `test_efs_components_*` cases returned
false. They cover `/a/` against `/a`, `/a//b` and `/a/./b` against
`/a/b`, and the nonexistent `/nonexistent_audit_a/` against the same
name without the slash. The stock resolver returned OS error 13.

`efs_native_prefix` in fs_roots.lsrk checks the initial root or current
directory and compares whole components, skipping extra separators
and internal dots. It retains parent components. Both spelling and
resolved path use it. The replaceable-link check also compares identity.
oracle/regress.rs now runs 18 prefix pairs and checks EACCES through the
guarded resolver on the first four. oracle/grammar.rs compares both
guard inputs and the replaceable path with Rust Path::starts_with.

A separate real-directory probe exposed a lost I/O error kind.
oracle/adapter/native.rs now preserves the I/O result until the caller
chooses the public error type. oracle/extra.rs compares a safe relative
link, a refused alias, a regular file and a missing path. It checks
error kind, raw errno and text with temporary directory names normalized.

## F1 · Direct document copy

The first six `test_efs_directcopy_*` cases returned false before the
fix. The adapter now passes a direct copy to K. In fs.lsrk the direct
route checks the read grant, document syntax, configured directories,
provider availability, destination syntax and write grant in order.
The indirect two-path operation keeps its own routing rules.

The ten rows in oracle/regress.rs cover the reported native-to-app,
document-to-native and document-to-desktop calls, missing grants,
missing service state, invalid app roots and provider failure. They
check the status and public detail or denied capability. One detail
in the report depends on configuration. With read and write grants
for `doc:/a/b` and `/tmp/out`, the pinned Rust returns Unavailable
when directories are absent and OutsideRoot with both directories
and a provider. Cases 3 and 4 retain the two observed answers.

## F2 · Publication parent

`test_efs_parent_0` through `_3` failed on `/./a`, `/.//a`, `/././a`
and a byte FF after `/./`. The two-byte parent `/.` now participates
in the dot removal loop in app_fs_publish.lsrk. Eleven fixed inputs
check parent bytes and leaf status. The native grammar also compares
parent and leaf spans with Rust on raw Unix bytes including invalid
UTF-8, repeated separators and trailing dots.

## F4 · Lossy arguments

The first three `test_efs_lossy_*` cases failed on byte FF alone, with
spaces, and after `sha256`. `efs_argument` now writes the replacement
scalars into the caller's loan and returns the trimmed byte span.
`efs_trim_span` handles already validated text. The adapter supplies
raw bytes and converts the finished valid output to its API type.
Thirteen fixed rows and the generated comparison exercise truncation,
invalid continuations, surrogate encodings, a BOM and whitespace.
The short-output test checks refusal. No adapter serde derive or
Rust lossy argument conversion is involved.

## F5 · Platform branches in document realpath

The no-native and Windows-prefix cases failed against the earlier
dispatch and location code. Context bit 64 selects the no-native
refusal before provider lookup. The private no-native test checks the
full guest message. K handles the Windows buffer size, strict UTF-16
decoding, extended UNC and drive prefix removal, identity comparison
and relative path assembly. The private Windows tests exercise resize,
short storage, malformed and paired surrogates, both prefixes and
identity mismatch. The generator compares decoding with String::from_utf16.
The Windows handle calls remain outside the tested host boundary.

## F6 · Lock and guard growth

fs_more.lsrk uses bucket chains, recycled slots and a drain cursor.
Growth reindexes live IDs without moving their descriptor slots.
fs_roots.lsrk stores an AVL index over append-only role and path
records. Rotations preserve the row offsets used by the host. Both
tables grow geometrically. Guard insertion is logarithmic in the
number of keys for a fixed key length. Lock lookup depends on the
chain length. A single bucket can still have collisions.

The private tests cover collisions, growth, free-list reuse, drain,
rotations, duplicate keys and invalid rows. oracle/grammar.rs checks
sequential IDs and chain links, removes a permutation, refills and
drains, inserts sorted keys and looks them up in reverse. The four
populations from 2,000 to 16,000 record timings and tree heights in
`integration.growth`. The assertions use structure and results.
Shared-host timing is descriptive.

## F7 · Both surviving mutations

The replay now includes a dirty destination with byte 5 set to 77.
It requires the grant separator to overwrite that byte. Fifteen byte
examples check JSON costs against serde_json in the Rust oracle,
including 0, 1, 7 and 31. oracle/mutations.tsv seeds the exact M4
loop-start and M5 six-to-five faults and requires test failures.
The additional kmutate sweep uses each of the eleven implementation
files as a target. See oracle/kmutate.tsv for all outcomes and
mutation-survivors.tsv for the equivalent changes.

## F8 · Checkout, platform and bypass checks

check.sh takes paths from the environment, checks shared base inputs
against the published snapshots and disables Cargo release LTO for
the archive link. The runner consumes Cargo JSON artifact paths.
The adapter uses F_GETPATH and exclusive renameatx_np on Darwin.
The benchmark uses getrusage and converts Darwin bytes to KiB.
Integration and bypass checks run on both Unix hosts. A missing
wasm-ld on Darwin skips only Wasm linking and Node execution and
records the reason. Linux was the available host. Darwin execution
remains for the coordinator's cross-host audit.

* The archive-free adapter returns defaults for every binding. The
  unchanged isolation test and three portable Windows tests must fail.
* A traced adapter first reproduces the normal suites. Each binding
  called directly by the Rust adapter must then fail a separate run
  with its first invocation replaced by a specific FFI error. The
  runner verifies the error and checks the reached names against the
  adapter source. The private mkdir probe exercises known-folder
  dispatch after admission, which public grant syntax cannot express.
* oracle/entry.py replaces one public K function body at a time by
  zero or false. Pilot must name a failing replay case each time.
  This also covers K helpers without direct Rust calls.

The coverage ceiling is rung 2. At this pin there is no real dependent
to establish rung 3. Four Windows host files remain untouched. Only
the coordinator can award independent confirmation.
