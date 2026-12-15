# Archive and optional parts

From the [crate](../README.md) run `./archive/check.sh` for the
isolated gate or `./check.sh` for the whole graph. The group gate
compares the native library with pinned Rust, checks the committed
answers, replays them in three builds and Wasm and requires each
targeted change to fail an assertion. The independent sample uses
`./archive/oracle/sweep.sh`. For the current ownership boundary see
[coverage](coverage.csv).

## Callers

* `xtc_parts_for` writes up to two component ordinals. An invalid
  usage or a short loan gives 255. The original list of component
  labels backs the static Rust result. Transport calls the same
  membership predicate. WebBake receives managed Rust first.
* `xtc_parts_directory` takes a name, a step and a Boolean observation.
  Step zero starts selection. Reply to 1 with whether the directory
  was missing and to 2 with whether its marker is a file. Zero drops
  the entry, 3 keeps it and 255 rejects an unknown step. K can keep
  a missing directory without reading a marker. Motion and bake
  request neither filesystem operation.
* `xtc_archive_entry` selects the entry path from the component and
  target. It returns the byte length in the low 32 bits and a static
  storage slot in the high 32 bits. Zero refuses an unknown component.
  Supply at least the required length before using the output. The
  adapter retains one immutable string per slot.
* `xtc_archive_safe` validates a UTF-8 relative name already converted
  to slash separators. `xtc_archive_executable` borrows the leaf name,
  target and observed mode. The Unix overlay uses the native path
  library for the leaf and reads metadata. `xtc_archive_hex` checks
  lowercase hex and the requested length. `xtc_archive_digest`
  writes a lowercase SHA-256 digest into 64 bytes.
* `xtc_archive_compress` checks the raw tar first. A result of 1
  requests gzip. Return the gzip bytes on the second call. A result
  of 0 publishes them. A larger value is the required diagnostic
  length. The Rust adapter still compresses with the reference
  backend. The K replay checks both byte loans, refusal text and
  when compression is skipped. Gzip and tar algorithms remain open.

The fixed inputs include the tar and tiny raw file from
src/payload_tests.rs, the uses in tests/archive.rs, all components
on the four host targets, and directory, file and marker observations
from live temporary cache trees. The Rust oracle includes the pinned
private helpers and calls exported functions from exact-toolchain.
The overlay preserves the crate's original test files.

## Validating a decoded manifest

1. Pass the component, archive target and optional host to
   `xtc_archive_plan`. Supply the native Windows flag even for an
   archive targeting another platform. An unknown host wins over a
   malformed archive target. Results above 1 give a mismatch, with
   byte counts for reason and remedy in the low and high words.
   Retry a short destination at the combined size. All ones signals
   a bad component or invalid text.
2. On 1, call `xtc_archive_windows` with the UTF-8 BTreeMap keys in
   the order supplied and their exclusive byte ends. Lend four
   bytes of uppercase space per input byte, one u32 per name, four
   u64 table words per name and two u32 words for the error range.
   K validates components with the grants code and compares Unicode
   uppercase keys. Tag 1 selects the original name. Tag 2 selects
   the earliest uppercase name whose prefix is itself a file.
   The selected range is half open. Zero continues and 255 rejects
   invalid storage. No NT filesystem operations run in this test.
3. Call `xtc_archive_manifest` with the version, component, commit,
   target, same keys, name and hash pairs with exclusive ends and
   archive byte counts. Zero accepts. Otherwise K gives the reason
   length and writes it if space permits. The manifest itself still
   comes from Rust's JSON reader. The adapter releases scratch on
   return and never publishes the uppercase table.

The replay includes the Windows aliases from payload_tests.rs,
UTF-16 component bounds, collisions, error order, all component and
target combinations, wrong hosts and hash, size and file-set
boundaries. The mutation runner pins previously observed failures
to the input's SHA-256 and checks the assertion number after lookup.
The unmodified three-build and Wasm runs always replay every row.
