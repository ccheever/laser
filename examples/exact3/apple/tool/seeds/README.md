# Apple Swift fault seeds

Scope is apple/tool/src/build/seed_patches.rs and its three test rows.
The two wave suites also inject their own Swift mutations. The simulator,
Swift compiler and UIKit remain external. The Rust tests remain the oracle.

| Rust item | K interface | State owner |
| --- | --- | --- |
| SeedRegistry, schema_version, retired_seeds, patches | AtSeedRegistry, at_registry | K owns immutable table data and ordered string and patch spans. Caller retains a published registry snapshot. |
| SeedPatch, file, seeds, infrastructure, find, replace | AtSeedPatch | Registry owns all five columns in declaration order. |
| SeedSelection, All, Only | AtSeedSelection | Caller lends one optional seed until the job returns. |
| SeedRegistry::contains_seed, files | at_seed_registry_contains_seed, at_seed_registry_files, at_seed_paged_names | K scans names and publishes sorted distinct file indices. |
| SeedRegistry::apply_to_source, apply_to_source | at_seed_registry_apply_to_source, at_apply_to_source, at_seed_wide_apply | K selects hunks and owns evolving text and first diagnostic. Caller adopts the final bytes. |
| stage_file, stage_file_with | at_stage_file | K validates path, chooses I/O, patches and publishes a changed path only after write success. |
| stage_sources, stage_development_sources | at_stage_sources, at_stage_development_sources | Build retains the list. Each completed entry commits in order. K owns filtering, directory names, cursor and stop decisions. |
| Invalid UTF-8 and write-zero errors from stage_file_with | at_seed_failure_text | K owns protocol diagnostics. The operating system supplies errors from primitive calls. |
| emit_release_session_stubs, emit_release_image_stub | at_emit_release_session_stubs, at_emit_release_image_stub | K owns Swift literals and checks room before writing into the build's append window. |

The benchmark rotates matched batches of Rust and K, checks the returned
bytes and reports elapsed time and process memory.

The benchmark uses Head.swift with All, 40 full owned results per
sample, two warmups and eleven rotated pairs. Compare median paired
K/Rust ratios and bootstrap intervals with repeated Rust as a noise
control. Compare both a prepared Rust registry and the original free
function including JSON loading. The interval must lie below one on
every primary workload before claiming a win. Retain shipping Rust.

The integrated workload uses ten development builds per sample with the
same Head.swift and two bypassed paths. Check every returned path and
read the staged bytes back. Both arms reuse a directory and overwrite the
same scratch file. Rotate K, Rust and the Rust noise control with the
section benchmark's warmup, sample count and timing rule. The host page
cache, process RSS and shared-machine load limit interpretation.

## Calling K

Use `./check.sh build` to create the standalone static library and Rust
bindings without an Exact3 source tree. Run `./check.sh` with LASER,
LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE and the pinned Rust toolchain. The check uses Cargo offline and
locked in a disposable copy. On macOS it requires Xcode and the simulator
runtime in the crate's pin. The portable Swift recording also runs on Linux.
Use './check.sh replay' to stop after the portable rung 2 gates. It writes
replay-evidence.json under CARGO_TARGET_DIR/at_seeds. Set SEEDS_WORK_NAME
to choose a different work directory under the same Cargo target.
The reference and adapter use a private Cargo output directory inside it
because some Rust libraries embed the source checkout path. The default also runs
the original Rust control, linked libraries and platform tests. It records
a missing simulator by name. Use './check.sh bench' for the section, staging
and long-anchor timings. All outputs except evidence.json,
bench.json and large.json go to scratch.

`at_registry(edit dst)` publishes a copy of the fixed table. The first
three little-endian u32 values are schema version, retired count and
patch count. Each retired name is a u32 byte length and UTF-8. Each patch
has a name, a counted list of seed names, a u32 infrastructure bit, find
and replacement strings. The two registry handles name the first retired
string and the first patch in this frame. File lookup returns distinct
sorted offsets into the original frame. Supply one index slot per patch.
Only uses tag 1 and offset 0 in a separate seed loan. All uses tag 0 and
the absent handle. A returned string owns its bytes even for no change.

Apply takes file, source, seed, only and a scratch byte window. The
registry method also takes the frame first. A nonnegative i64 is the
published length. Bit 32 indicates a diagnostic in the same window.
A negative return requests its magnitude in bytes for a fresh replay.
An intermediate can exceed the final length. The reserved value
−4294967296 indicates invalid text, a bad frame or a size outside u32.
Discard the candidate on a negative result or trap.

## Staging jobs

Use a private 24-word u64 job initialized to zero except generation at
0 and number of paths at 7. AtJob occupies words 0–8, AtRequest 9–16.
Use job[6] to select the next path. Retain the path, directory, selection,
read bytes, output and target across requests. An eight-word AtCompletion
echoes identity in the first four words, then raw result, errno, data slot
and byte count. Lend disjoint initialized storage. Do not edit private
words. Set job[5] to cancel. A stale completion returns −4 without spending
credit. Submit the correct completion for the same request.

| Return | Host action |
| --- | --- |
| 1 | Grow the named initialized window to job[15] bytes, preserving its prefix |
| 2, 3 | Open for reading or create and truncate for writing according to flags, or release the one handle |
| 4, 6 | Test whether the target prefix is a directory, or create that one directory |
| 8, 12 | Read or write once at the requested window offset and count |
| 13 | Supply the file name at the requested offset and length to K's paged validator and patcher. Return unchanged (0), changed (1), diagnostic (2) or invalid text (3) with the full byte count in completion word 7. |
| 0 | Publish the changed target prefix of job[20] bytes if job[8] is set and progress advanced. Continue until remaining is zero or no progress was requested |
| −1, −2 | Return the original I/O failure or the diagnostic of job[18] bytes |
| −3, −5, −6, −7 | Cancelled, invalid frame, invalid file UTF-8 or zero write |

Call `at_seed_failure_text` with −3 through −7 or the invalid-frame
sentinel. It returns the required capacity as a negative value without
changing a short window. On success it writes the UTF-8 message and
returns its byte length. Other codes return zero. Status −1 carries
the saved OS error and −2 already has its diagnostic in the patch window.

Request arguments 0–3 mean input path, read window, patch window and
target path. For read argument 4 supply a separate window at the requested
64-bit file offset. Keep every byte read, including the one-byte EOF probe.
The adapter adds an optional word at index 24 for the contiguous read limit.
A zero limit requests paging from the first read. Terminal failure discards private state. A file already
written remains visible, including a partial write on error, as in Rust.
After a trap release any live handle and discard unpublished state. The
charge is unknown. Never retry a committed effect. The OS owns each
primitive and its error text. The Rust shim converts Rust fields, lends
storage and adopts published values. The mutable Swift source list stays
with the caller.

## Data larger than one loan

One contiguous frame, source or edit still has a u32 limit. The native
adapter switches to [paged name queries](paged.lsrk) and [paged
edits](wide.lsrk) when a field, registry, output or intermediate does
not fit. Five zeroed u64 words hold a name query. A nine-word edit job
starts at zero and K requests file or seed comparisons, source and needle
loans, overlapping range moves and diagnostic fragments. Use the loan
sizes and fragment rules in [the shim](oracle/adapter/wide.rs). The
registry, source, selection and private candidate must outlive the job.

K selects the next unexamined start after each search window. It skips
through the last complete match to exclude overlap. A needle larger
than a single search loan uses several comparisons per candidate. That
exceptional path has a worst case proportional to source times needle.
K counts empty-anchor matches at scalar boundaries. It retains unfinished
UTF-8 bytes between reads and quotes each diagnostic field across windows.
The host executes K's moves and adopts returned data only after success.
The input and output paths themselves are still bounded by the shared
portable path interface. Large-file tests simulate offsets at and beyond
2^32 and force small transfers. Run `./check.sh large` separately on
a 64-bit host with enough free memory for a 12 GiB working set to
[exercise real 4 GiB values](large.json).

## Limits and evidence

The K data table represents the only embedded JSON input. Every registry
field is compared against the original crate. Registry cloning is ordinary
value copying. The bridge reconstructs the Rust public field types and
accepts edited values on later calls. For files(), it checks that the
K offsets already name strictly increasing file names before inserting
the borrowed references into the Rust return type. It does not expose general-purpose
Serde Deserialize implementations for arbitrary third-party formats.
There is no Rust registry parser in the adapter. The Apple command, build
and prebuilt callers remain the responsibility of their groups.

The wave tests implement their own patching. Their unmodified Rust
binaries pass Swift inputs through the checker's xcrun proxy to K, then
compile the resulting bytes with the real Swift compiler. Each test
retains its original assertions. The proxy verifies every observed compiler input, in order,
against a fixed recording and refuses unrecognized inputs. The test
oracle separately checks every recorded edit against the two Rust
suites' literal operands. The committed Swift recording deduplicates
identical before-and-after pairs for portable replay. See
[research](research.md) for the boundaries of this evidence.


## Scope of the counts

The seven production K files total 740 lines, including a four-line
table of byte literals. The oracle has 2,211 top-level lines of Python,
Rust, K and JavaScript. The Rust adapter adds 609 lines. These counts
exclude fixtures, manifests, generated bindings and unchanged base 007
text. Only the original Rust rows count toward coverage.

The portable check returns zero on success. The full check returns zero
only when integration passes. Exit 3 identifies a verified upstream Swift
ceiling failure or an unavailable simulator after a successful replay.
Exit 4 identifies other reported integration failures. A compiler or
assertion error stops the current stage. Consult [evidence](evidence.json)
for the run and [the audit response](AUDIT-RESPONSE.md) for its scope.
