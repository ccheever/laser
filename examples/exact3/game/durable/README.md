# Whole-blob fault store in K

A Store trait object becomes a direct call to the chosen K store functions.
The implementation here is the hostless fault model. K allocates and
reclaims packed sorted rows in a caller's exclusive byte loan. K owns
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

## Reproduce

Run from the lane root in Bash on the pinned macOS host.

```bash
source "$PWD/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/game/durable"
./check.sh
./check.sh bench
```

The check builds isolated scratch copies using Cargo offline and locked,
checks the Rust vectors against the compressed input and output in
`oracle/`, embeds them in a generated K test, runs mutations, verifies
and builds both targets, compares the full native and Wasm traces and
runs the adapter tests. See [evidence.json](evidence.json) for counts.
The bench command reuses the release build. Run the check first after
any source or pin change. A trap discards unpublished work with unknown
charge. All editable storage loans must be disjoint.

The differential harness here has 256 source lines plus 360
shared lines in store/api/oracle. The adapter has 310 local
lines plus 10 shared lines. Counts exclude the entry script,
mutation data, vectors, generated bindings and original Rust declarations
and tests copied at build time. No scaffolding counts as a port.
