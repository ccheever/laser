# exact-fs independent audit response

## Round 2 · Verified with gaps

The second reviewer confirmed ten source rows and the replayed test
row at rung 2. Four Windows host rows remain untouched. This update
uses compiler 9d7587d8, Rust 1.100.1 and Exact3 fa6a2bcc. The audit
rounds are closed. Run `./check.sh` for the checks below. See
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

### Reproduction on the current tools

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
