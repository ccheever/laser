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
  when compression is skipped.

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

## Optional-part installation

Start `xtc_parts_install` with action 0, a zeroed twelve-word u64
job, the API usage and requested count and 80 bytes for a reason.
Keep the request, core and launch inputs fixed until the job ends.
Resume with action 1 and four u64 reply words holding the ticket,
success bit and up to two observations. Use 2 to cancel between
operations. Unknown operations, changed usage or count and stale
or duplicate replies return 255. A zero operation ends the job.

| Op | Requested observation |
|---|---|
| 1 | Requested name at index job[4] |
| 2 | Manifest validation result and component |
| 3 | Whether this name is pinned and its declared archive size |
| 4 | App and airgap variable presence, plus airgap and origin bytes |
| 5 | Install the part with the selected app, shared deadline and pinned size |
| 6 | Read its manifest and return component and both commit strings |
| 7 | Read the installed archive size from its marker |
| 8 | Log the completed transfer and retain the result for publication |

Job words 0 and 1 give the next request and ticket. Word 2 is the
terminal tag. Words 3 through 5 hold count, index and usage. Words 6
through 9 hold the two accepted component IDs then the two sizes.
Word 10 selects the named app and airgap in bits 0 and 1. Word 11
gives the reason length. Tags 1 through 4 select unused part, wrong
manifest, unpinned part and mismatch. Tags 5 and 6 preserve a child
error or request its cache-entry context. Tag 99 cancels. Only tag
0 publishes the returned collection. A previously installed cache
entry can survive a later failure. The driver drops its private
result and retained deadline at the end.

The oracle runs the original install_parts body with deterministic
install, manifest read and marker results and compares the ordered
calls and final result with the same operations driven from K. The
full crate gate uses the real operations. Cases that finish without
installing anything also compare the exported Rust entry directly.
The generated comparisons cover preflight decisions only. The log
comparison checks name, count and the presence of elapsed time.
Elapsed time itself stays out of the saved vectors.

## Bootstrap dispatch

Pass raw argument bytes, exclusive u32 ends, host support, Windows,
OS and architecture to `xtc_bootstrap`. Supply four plan words and
space for a diagnostic. K validates each argument as UTF-8 before
checking the host and then deciding which command to run.

| Result | Dispatch |
|---|---|
| 1, 2, 3 | target, verify-payload, pack |
| 4, 5, 6 | releases, trust-root, launch |
| 7, 8, 9 | update, check, core-only |
| 10 | Resolve origin and app first, then report incorrect update usage |
| 11, 12, 13 | Encoding, unsupported host, usage |
| 255 | Invalid storage or offsets |

Plan word 0 gives the message length. Word 1 packs airgap, verification,
JSON and all pages in bits 0 through 3. Word 2 gives the pack base,
first release operand or launch separator. Word 3 gives the second
release operand. K does not retain either loan. The selectors in the
Rust oracle stop just before command execution. In the integrated
run the command bodies keep their original effects and argument bytes.

## Application pins

`xtc_archive_pin` borrows decoded top-level keys and their string
values. Pass two exclusive byte ends per key and one string-type
byte per value. Use no rows for a non-object. K chooses the exact
toolchain key and checks the prefix, hash length and lowercase digits.
Zero writes 64 hash bytes. A short positive length gives the refusal
message, and 255 signals an invalid loan. The host still decodes JSON
and handles duplicate keys before this interface.

## Reading a compressed archive

Start `xtc_unpack_step` with the compressed bytes, expected hex
digest, action 0, nine zeroed job words and a 64-byte reason loan.
Reply with action 1, the ticket, success bit and four observation
words. Use action 2 to discard a pending request. Each terminal
response transfers the result or refusal and releases the reader,
temporary bytes and map. The driver must discard unpublished work
on a trap. Operation 255 reports a protocol error.

| Op | Requested operation |
|---|---|
| 1 | Read gzip to the bounded length in job word 8 |
| 2 | Read the next tar header and UTF-8 path, or report end |
| 3 | Decode the mode |
| 4 | Read the current member |
| 5 | Store its bytes and the K-selected executable bit, reporting replacement |
| 6 | Remove the manifest and report its presence |
| 7 | Decode and validate the manifest and return the listed count |
| 8 | Return the exact manifest bytes to the map with the executable bit clear |
| 9 | Supply the next listed name, pin, size and mode and the corresponding map entry |

Job words 0 and 1 give operation and ticket, 2 and 3 give refusal and
message length. Word 4 is the executable bit. Words 5 through 7 are
the entry count, declared count and number of verified members.
K decides whether to continue at each step. Only completion with
tag zero publishes the manifest and files. The adapter passes
through a child error on tag 9. Tags 3 and 8 use the original
member name. Cancellation returns 99.

The native oracle compares the original unpack function with this
driver, including every output byte, mode and exact error. The K
replay checks the complete request and completion sequence. Input
tar header decoding, the physical map and JSON decoding remain in
Rust. The 4,095 through 4,097 entry archives run in the native
comparison. The replay has a separate boundary check on the counter.

## Writing tar records

Call `xtc_archive_tar` on a validated relative path, member bytes and
executable bit. Supply an empty destination to measure, then a loan of
the returned size. A short loan for a valid record stays unchanged.
Set finish to write the two zero blocks at the end of the archive.
A zero length rejects an invalid name. Bit 63 marks a path error
from GNU long-name handling. The low word then gives the byte count
of the diagnostic. Individual loans must fit a u32 length.

K sets the UStar prefix and name, selects and fills a GNU long-name
record when necessary, formats the octal fields and computes the
checksum. The Rust adapter appends to a growable byte vector. It
still compresses the complete archive. The oracle compares complete
outputs from the pinned append function, including alignment, the
two final blocks and the error when truncation creates a parent
component. The sampled equivalent edit is in mutation-survivors.tsv.

## Manifest bytes

Pass version and component ordinals, commit, target, then a byte loan
and a u64 row loan for each map to `xtc_archive_json`. The file map
comes first. The caller supplies sorted keys from the existing Rust
BTreeMaps. A row contains the exclusive end of the key, the exclusive
end of the hash, the size and the executable bit. Part rows have a
zero final word. Empty output requests a conservative reservation
including worst-case JSON escapes. A nonempty destination returns
the exact length or zero on a malformed or short loan. Release any
partial writes on zero. This interface assumes a validated manifest
for packing and requires all byte and row loans to fit u32 lengths.

K uses base_quote, base_digits and the toolchain API's component
writer. It emits fields in declaration order, preserves the two map
orders and commits no additional whitespace. Rust still decodes
manifest bytes during extraction. The oracle compares typed values
serialized by the pinned serde_json crate with the exact output
bytes, including integer limits, separators and control characters.

## Local pack retention

The Rust archive test starts the unchanged Python test suite. Its
scratch copy of pack.py retains the original record loader and sorting.
The driver asks K to reject invalid limits before loading records.
After validation K selects the prefix to retain. For each archive name
K compares all retained core and part digests before the driver unlinks
an unreferenced file. The driver removes records before listing blobs.
The 64-byte digest loan preserves duplicates, so a shared part is kept
if any retained record references it. A malformed loan stops deletion.

The native helper links the same instrumented K archive and bindings as
the Rust tests. The audit checks for eight limit and seven membership
calls from the hourly test. The original pack.py is also the standalone
reference on freshly populated directories. Its observations include
noninteger and nonpositive limits, a shared runtime, orphaned cores,
a limit above the record count, empty origins and malformed filenames.

## Reading gzip members

The extraction driver passes the compressed bytes and the K-selected
raw limit plus one to `xtc_archive_gzip`. Start with an empty destination
and three zeroed u64 words. They hold the next member offset, the
verified output prefix and the requested capacity. Tag 8 requests
storage. Grow the loan without losing its prefix and resubmit the same
source and job. Tag 0 publishes the prefix. Discard all output on
tags 1 through 7, including a failure after a good member. Tag 255
rejects an invalid job or bound.

K checks the fixed header, optional extra bytes, filename, comment
and header checksum. It counts the output of each DEFLATE stream
before reserving memory, then writes into a distinct suffix, checks
CRC32 and the uncompressed length and starts a fresh history for the
next member. The bit reader, Huffman tables, lengths, distances and
stored blocks come from asset-bake. The streaming copy loop starts
with zero history to match the pinned Rust decoder. K decides which
failure occurred. The adapter renders the message and manages
the physical allocation. The writer still uses Rust compression.
