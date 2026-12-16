# Loop policy

The interface follows PLAN.md. This table maps the pin's surface to the
implemented entries. See coverage.csv for what is implemented and exercised.

| Rust surface | K | State and publication |
|---|---|---|
| Owners, owner, shared, Row and Rows | LoOwners | K builds both ordered lists over caller loans and publishes together after validation |
| Owner, path, owner, prose | LoOwner | Text IDs reference UTF-8 pool spans, prose is a flag |
| Shared, file, array, key | LoShared | Same pool, array_name projects array |
| Owners::parse | lo_policy_parse | K owns decoding, path checks, duplicate detection and first error |
| Owners::row | lo_policy_row | Read-only longest prefix scan returns a row index or all ones |
| Owners::coverage | lo_policy_coverage | Caller retains paths, K publishes ordered misses |
| Owners::shared_file | lo_policy_shared | K selects a shared spec or unit file |
| Owners::authorize, permission | lo_policy_authorize | K compares revisions and publishes ordered decisions. Submission and package data come from queue |
| Shared::matches, rows, changes | lo_policy_match, lo_policy_rows, lo_policy_changes | K owns chunk boundaries, matching and changed paths through authorization |
| pieces::validate, ceilings, transition | pt_run operations 1, 2, 3 | Vendored K owns both parses and the returned prefix |
| check_transition, check_transition_with_changed | lo_policy_transition and lo_policy_observe | K owns retirement, revision, file selection, links, counts and failure order. Inventory supplies source bytes |
| REPLAY, REPLAY_PATHS, REPLAY_SECTIONS | lo_policy_replay_name | Static UTF-8 literals, caller owns destination |
| replay_bounds | lo_policy_bounds | K decodes and publishes the three totals or first error |

Run `bash check.sh` with the lane environment and RUST_TREE set to the
pinned Exact3 source. The pure calls borrow storage synchronously. Discard
scratch and unpublished output on failure. Release a projection only after
the last lookup. No K call retains a host pointer.

## Reproduction

Use the environment in PORTING.md, including the pinned Rust toolchain.
RUST_TREE is the root containing loop and Cargo.lock. For an archive
set EXACT3_PIN. CARGO_TARGET_DIR and LASER_CACHE_DIR must be writable
scratch directories outside the source trees. The driver needs Cargo,
rustc, Python 3, Git, Node, LASER and LASER_LEAN_CHECK. The checks use
Cargo offline with the lockfile. Run from this directory.

| Command | Scope |
|---|---|
| `bash check.sh` | Build both production targets, verify committed captures, run original group tests with and without the adapter, probe disabled entries, replay all vectors, compare generated inputs, reject named mutations and write evidence.json |
| `bash check.sh build` | Production release builds and Lean without Exact3 sources |
| `bash check.sh fault` | Lean Wasm build and Node replay of the committed group vectors |
| `bash check.sh generate` | Native release differential generator |
| `bash check.sh bench` | Alternate the two lookup implementations and print paired CSV |
| `bash check.sh full` | Separate unfiltered comparison, preserving failures in oracle/full.json and oracle/full-failures.log |
| `bash oracle/sweep.sh authorize bounds bridge changes lookup owners transition unit` | Reproduce the independent kmutate samples with seed 41. The default check verifies saved locations and results |

The `capture` argument refreshes vectors from the pin. The default
command checks equality without refreshing them. Scratch contains a
disposable Rust overlay and index. No build step derives the K
implementation from the Rust tree. The generated ABI and staged
joined modules live only in scratch. For the lead's integration
protocol and span layouts see NOTES.md.

## Ownership boundary

The adapters retain Rust public data mirrors and serde traits. They
lend initialized buffers, grow them on a capacity refusal, return
borrowed owner rows by index and copy published results into the
original return types. They forward requested submission and package
callbacks, inventory prefetch and file reads to their original owners.
K selects those operations and owns matching, order, decoding and
failure. On retry the caller keeps each completed reply. No callback
is repeated. The original host constants remain for Rust const users.
The corresponding K strings have independent checks. The host still
owns the queue, Git, receipt and timing services. No dependent exists
in the pinned workspace. The evidence covers this group only.

Scaffolding has 418 lines in the two Rust adapter files and 1,642
lines across the other Rust and Python sources in oracle, private.lsrk,
wasm.js and sweep.sh. Generated bindings, vectors and saved results are
excluded. These counts do not contribute to any coverage total.

The `retry` and `census` arguments recheck the failing library cases
and the defects census with a synthetic local main commit for the
source archive. They keep separate results and return a nonzero
status if a case fails. This isolates errors from the missing refs.

Use `bash check.sh direct` for the extra resource-limit control.
It selects the same pinned toolchain by putting the directory of
`rustup which cargo` first on PATH. Neither the limit nor the
assertion changes.

Both source rows are conservative partial claims. The public Rust
mirrors and derives are required for Rust callers that access the
fields directly. Unit and shared authorization consume the policy
projection in NOTES.md. Shared row comparison uses the K TOML
renderer as a proxy for the Rust Debug key. The inventory driver
still owns prefetch and lending results. Every buffer and each source
loan must fit in u32 even on a 64-bit machine. The tests do not
establish parity outside these boundaries.

Use `bash check.sh extra` to run the hourly timeout and daily
publication cases on both builds without the rest of the suite.
See oracle/extra.json for their separate results.
