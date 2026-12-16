# Whole-blob fault store in K

[Store v1](EXPORTS.md) publishes the K session used for archive roots
and blobs. Its [manifest](shared/join) lists the files to vendor.
A Store trait object becomes a K provider slot with one request in flight.
The implementation here is the hostless fault model. The native K owner allocates
packed sorted rows. The portable code also accepts an exclusive byte loan. K owns
stop scheduling, commit, reads and recovery. Hosts implementing real
persistence still own their devices.

| Rust | K | Owner |
|---|---|---|
| MAX_NAME, valid_name | GDUR_MAX_NAME, gdur_valid_name | K checks bytes before storage access |
| Refusal Name, Unavailable, Quota { size }, Fault, code, Display, Error | status 1..4 with u64 quota size, gdur_code, gdur_display | K formats into caller output |
| refusal::TABLE | gdur_table | ROM code and template per status |
| Store put, get, drop, names | gdur_put, gdur_get, gdur_drop, gdur_names | K store owns replacements and deletions, caller owns copies |
| Step ParentDirectoryFlush, TemporaryWrite, FileFlush, Rename, DirectoryFlush, TransactionComplete, Drop | GDUR_ step constants in declaration order | fault schedule |
| FaultStore default / clone, stopping, stopping_on_call, reopen, put_page | gdur_store, gdur_clone, gdur_stopping, gdur_stopping_on_call, gdur_reopen, gdur_put_page | store owns bytes and controls, reopen copies durable image and clears schedule |
| debug Seeded WriteInPlace, DoneAtWrite, CommitButError, seeded | GDUR_ seed constants and gdur_seeded | explicit fault model, preserved across reopen |

## Calling convention

Use gdur_store with a private byte loan. K owns row allocation and
returns Quota if a replacement cannot fit. Read into a separate buffer.
gdur_get distinguishes absence and an empty value, and gdur_names returns
a one-byte length before each ASCII name. A short read destination
reports the required size. Supply 128 bytes to gdur_display and gdur_table.
The table representation joins the two Rust fields with a colon and space.
A stop on ParentDirectoryFlush is inert in this hostless model, matching
Rust. Calls with invalid names consume no index. The fault model includes
the three deliberate debug defects to replay debug inputs on both targets.

The adapter extracts declarations and builds the static Rust table by
executing gdur_table through the generated C ABI. The dependent is
exact-game-hosted, including its mounted restoration test. The scratch
workspace excludes unrelated dev dependencies and the Greybox optional
native-window binary. The hosted sources and tests remain unchanged.

## Using the K interface

Join **types.lsrk**, **bytes.lsrk**, **name.lsrk**, **store.lsrk**,
**refusal.lsrk**, **shared/session.lsrk** and **storage.lsrk**. This Store is the game blob
interface. It has no dependency on the byte-store contract in
**../../store/api/store.lsrk**. gdur_plan checks the native reservation
before narrowing. One store has at most 4,294,967,295 packed bytes
including six bytes per row plus name and data. A conservative native
reservation can refuse earlier. A short portable loan returns Quota,
preserves the previous normal image and consumes a call index. Native
reservation failure precedes that call. Debug fault seeds remain
available to K in release. The Rust release oracle omits them.

The native implementation also builds **store/api/native/backing.lsrk**
from the Exact3 examples root with --owner SapiBacking. K owns the arenas,
growth and cleanup. The C shim allocates the generated owner slot and
reborrows its arena buffers because the compiler cannot turn an Arena
into a Slice. This relies on the pinned compiler's generated field order.
Rust marshals inputs and copies public results. Wasm uses disjoint loans.

The native cursor test reserves a zero-filled virtual buffer of
UINT32_MAX bytes and writes only the row header and name. It checks
the maximum terminal offset without filling the payload.

## Reproduce

Run `./check.sh` here or invoke it by path. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE. Export K_PIN and
EXACT3_PIN for the compiler and source tree in use. The check records
both values and the output of `rustc --version` in [evidence.json](evidence.json).
Use Bash, Python 3.9+, Node, Clang, ar, lld and an offline Cargo cache. A Linux host without
wasm-ld records the skipped link and replay explicitly. Set SDKROOT on
macOS if the default SDK is incompatible with lld.

`./check.sh k` tests and builds the committed K with no Rust tree.
Each seeded mutation command has a 60-second deadline. A timeout fails
the check. The full run verifies the recorded seeds against the compiler
pin and hashes of joined tests, vectors, mutation table, owner where used
and scripts. On a miss it runs the fixed-vector comparison first and
requires a failing three-arm test for each remaining edit.
Direct Laser calls have 180 seconds and each reference or integration
stage has 600 seconds, including its child processes.
When game/core is present the full check joins its archive cursors and
fixtures with the Store v1 manifest. The archive test or its explicit
skip is recorded under `rungs.2.archive_session`.
The full check also reharvests Rust, compares both frozen vectors and
their K encoding, rejects mutations, compares native and Wasm outputs
and runs Cargo integration. Results go to
`$CARGO_TARGET_DIR/exact3-gdur/evidence.json`. The checked-in copy
records the last measured run. `./check.sh bench` adds three alternating
pairs after a warmup. A trap invalidates unpublished work. Keep all
editable storage disjoint.

FaultStore Debug borrows row offsets from gdur_inspect and projects
the K schedule into Rust's formatter. A get or names call first lends
an empty buffer, then retries with the exact byte count K requested.

The full check also compiles the staged adapter beside the original
crate. Each probe requires the expected K entry counter to advance
and the answer to match Rust. In a second pass the audit archive changes
one K reply per process. The public answer must change without a trap.
The generated comparisons and negative controls use this separate binary.
The join uses C locale ordering.
After all stages run, a stale compiler or Rust pin, source hash, Lean
total or required comparison count fails the check. Inspect the new
report in the build directory before updating the committed copy.

The differential harness has 473 local lines and 749 shared lines
in store/api/oracle. These include the generated-input tests and call
counter harness. The adapter has 402 local lines and 192
shared lines. Counts exclude the entry script, mutation data, generated
vectors and bindings, and original Rust declarations and tests copied
during the run. None count as ported source.
