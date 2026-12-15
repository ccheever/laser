# exact-fs independent audit response

The first audit refuted the port. I marked the affected rows partial
in d386f06bd and started with the unsafe acceptance in F3. Run
`./check.sh` for the differential, mutations and integration, then
`./check.sh bench` for the mask microbenchmark. The reference is
Exact3 fa6a2bcc. The Linux run uses Laser 2f0700f0 and Rust 1.100.1.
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
oracle/regress.rs runs 14 prefix pairs and checks EACCES through the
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
The additional kmutate sweep uses each of the ten implementation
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
