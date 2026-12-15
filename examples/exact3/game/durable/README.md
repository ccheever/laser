# Whole-blob fault store in K

A Store trait object becomes a direct call to the chosen K store functions.
The implementation here is the hostless fault model. The native K owner allocates
packed sorted rows. The portable code also accepts an exclusive byte loan. K owns
stop scheduling, commit, reads and recovery. Hosts implementing real
persistence still own their devices.

| Rust | K | Owner |
|---|---|---|
| MAX_NAME, valid_name | GD_MAX_NAME, gd_valid_name | K checks bytes before storage access |
| Refusal Name, Unavailable, Quota { size }, Fault, code, Display, Error | status 1..4 with u64 quota size, gd_code, gd_display | K formats into caller output |
| refusal::TABLE | gd_table | ROM code and template per status |
| Store put, get, drop, names | gd_put, gd_get, gd_drop, gd_names | K store owns replacements and deletions, caller owns copies |
| Step ParentDirectoryFlush, TemporaryWrite, FileFlush, Rename, DirectoryFlush, TransactionComplete, Drop | GD_ step constants in declaration order | fault schedule |
| FaultStore default / clone, stopping, stopping_on_call, reopen, put_page | gd_store, gd_clone, gd_stopping, gd_stopping_on_call, gd_reopen, gd_put_page | store owns bytes and controls, reopen copies durable image and clears schedule |
| debug Seeded WriteInPlace, DoneAtWrite, CommitButError, seeded | GD_ seed constants and gd_seeded | explicit fault model, preserved across reopen |

## Calling convention

Use gd_store with a private byte loan. K owns row allocation and
returns Quota if a replacement cannot fit. Read into a separate buffer.
gd_get distinguishes absence and an empty value, and gd_names returns
a one-byte length before each ASCII name. A short read destination
reports the required size. Supply 128 bytes to gd_display and gd_table.
The table representation joins the two Rust fields with a colon and space.
A stop on ParentDirectoryFlush is inert in this hostless model, matching
Rust. Calls with invalid names consume no index. The fault model includes
the three deliberate debug defects to replay debug inputs on both targets.

The adapter extracts declarations and builds the static Rust table by
executing gd_table through the generated C ABI. The dependent is
exact-game-hosted, including its mounted restoration test. The scratch
workspace excludes unrelated dev dependencies and the Greybox optional
native-window binary. The hosted sources and tests remain unchanged.

## Using the K interface

Join **types.lsrk**, **bytes.lsrk**, **name.lsrk**, **store.lsrk**,
**refusal.lsrk** and **storage.lsrk**. This Store is the game blob
interface. It has no dependency on the byte-store contract in
**../../store/api/store.lsrk**. gd_plan checks the native reservation
before narrowing. One store has at most 4,294,967,295 packed bytes
including six bytes per row plus name and data. A conservative native
reservation can refuse earlier. A short portable loan returns Quota,
preserves the previous normal image and consumes a call index. Native
reservation failure precedes that call. Debug fault seeds remain
available to K in release. The Rust release oracle omits them.

The native implementation also builds **store/api/native/backing.lsrk**
from the Exact3 examples root with --owner SaBacking. K owns the arenas,
growth and cleanup. The C shim allocates the generated owner slot and
reborrows its arena buffers because the compiler cannot turn an Arena
into a Slice. This relies on the pinned compiler's generated field order.
Rust marshals inputs and copies public results. Wasm uses disjoint loans.

## Reproduce

Run `./check.sh` here or invoke it by path. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE. Use the compiler and
Exact3 pins in [evidence.json](evidence.json). K_PIN and EXACT3_PIN
override the recorded pin labels when supplied. Use Bash, Python 3.9+,
Node, Clang, ar, lld and an offline Cargo cache. A Linux host without
wasm-ld records the skipped link and replay explicitly. Set SDKROOT on
macOS if the default SDK is incompatible with lld.

`./check.sh k` tests and builds the committed K with no Rust tree.
The full check also reharvests Rust, compares both frozen vectors and
their K encoding, rejects mutations, compares native and Wasm outputs
and runs Cargo integration. Results go to
`$CARGO_TARGET_DIR/exact3-gd/evidence.json`. The checked-in copy
records the last measured run. `./check.sh bench` adds three alternating
pairs after a warmup. A trap invalidates unpublished work. Keep all
editable storage disjoint.

The differential harness has 256 local lines and 394 shared lines
in store/api/oracle. The adapter has 327 local lines and 150
shared lines. Counts exclude the entry script, mutation data, generated
vectors and bindings, and original Rust declarations and tests copied
during the run. None count as ported source.
