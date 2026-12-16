# Loop policy

The interface follows PLAN.md. This table maps the pin's surface to the
implemented entries. See coverage.csv for what is implemented and exercised.

| Rust surface | K | State and publication |
|---|---|---|
| Owners, owner, shared, Row and Rows | LoOwners | K builds both ordered lists over caller loans and publishes together after validation |
| Owner, path, owner, prose | LoOwner | Text IDs reference UTF-8 pool spans, prose is a flag |
| Shared, file, array, key | LoShared | Same pool, array_name projects array |
| Owners::parse | lo_policy_parse and lo_policy_freeze | K owns decoding, path checks, duplicate detection and first error |
| Owners::row | lo_policy_row, lo_policy_view and lo_policy_page | Read-only longest prefix scan returns a row index or all ones |
| Owners::coverage | lo_policy_coverage and lo_policy_page | K processes each loan in iterator order and emits each miss in full |
| Owners::shared_file | lo_policy_shared | K selects a shared spec or unit file |
| Owners::authorize, permission | lo_policy_join, lo_policy_resume and lo_policy_authorize | K compares revisions and publishes ordered decisions. Submission and package data come from queue |
| Shared::matches, rows, changes | lo_policy_match, lo_policy_rows, lo_policy_changes | K owns chunk boundaries, matching and changed paths through authorization |
| pieces::validate, ceilings, transition | pt_run operations 1 and 3, lo_policy_ceilings | Vendored K owns both parses and the returned prefix |
| check_transition, check_transition_with_changed | lo_policy_transition, lo_policy_batch, lo_policy_read and lo_policy_borrowed_error | K owns retirement, revision, file selection, links, counts and failure order. Inventory supplies source bytes |
| REPLAY, REPLAY_PATHS, REPLAY_SECTIONS | lo_policy_replay_name | Static UTF-8 literals, caller owns destination |
| replay_bounds | lo_policy_bounds | K decodes and publishes the three totals or first error |

Run `bash check.sh` with RUST_TREE or EXACT3_BASE set to the
pinned Exact3 source. The pure calls borrow storage synchronously. Discard
scratch and unpublished output on failure. Release a projection only after
the last lookup. No K call retains a host pointer.

## Reproduction

Use the environment in PORTING.md, including the pinned Rust toolchain.
RUST_TREE is the root containing loop and Cargo.lock. For an archive
set EXACT3_PIN. Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable
scratch directories outside the source trees to reuse builds. The
launcher supplies disposable directories for either omitted setting. The driver needs Cargo,
rustc, Python 3.9+, Git, Node, LASER and LASER_LEAN_CHECK. The checks use
Cargo offline with the lockfile. Run from this directory.

| Command | Scope |
|---|---|
| `bash check.sh` | Build both production targets, verify committed captures, run original group tests with and without the adapter, probe disabled entries, replay all vectors, compare generated inputs, verify recorded mutation hashes and results and write evidence.json |
| `bash check.sh build` | Production release builds and Lean without Exact3 sources |
| `bash check.sh fault` | Lean Wasm build and Node replay of the committed group vectors |
| `bash check.sh generate` | Native release differential generator |
| `bash check.sh bench` | Alternate the two lookup implementations and print paired CSV |
| `bash check.sh full` | Separate unfiltered comparison, preserving failures in oracle/full.json and oracle/full-failures.log |
| `bash oracle/sweep.sh authorize bounds bridge changes ledger lookup owners transition unit wide` | Reproduce the independent kmutate samples with seed 41. Pass only changed files during development |

The `capture` argument refreshes vectors from the pin. The default
command checks equality without refreshing them. Scratch contains a
disposable Rust overlay and index. No build step derives the K
implementation from the Rust tree. The generated ABI and staged
joined modules live only in scratch. For the lead's integration
protocol and span layouts see NOTES.md.

## Ownership boundary

K publishes the owner columns and UTF-8 pool. The adapter retains
those two buffers and borrows just the selected fields for a Rust
row view. It copies no owner or shared list into a Rust collection.
Queue still supplies the submission and package callbacks. K requests
each one, commits each answer and resumes across growth. Inventory
supplies original file reads. The host still owns queue, Git, receipt
and timing services. No dependent exists in the pinned workspace.

Use `bash check.sh quick` for the reduced differential run and
`bash check.sh controls` for the Rust substitution tests. Each entry
is exercised with its usual binding and then with a single changed
argument inside the generated binding. The changed answer must match
stock Rust for the changed input. Each separate substitution build
still executes the K call and returns the stock result for the original
input. Only the expected mismatch counts as refusal. Independent
disable controls run against the original crate cases as well.

The cached samples under oracle/sweep include SHA-256 manifests.
The baseline is the complete group run on 3214567e before this round.
The exact line edits in stamp.py recover the earlier owner and transition sources for checking
the retained samples. Separate mandatory manifests cover the changed sources and replacement samples. A change to a checked input
invalidates its result. For a changed file use the file-specific sweep
above, inspect any survivors and rerun affected named faults with
`python3 -B oracle/seed.py owners` for owners or the equivalent command for transition. Stamp a reviewed sample
with `python3 -B oracle/stamp.py owners`. Never refresh hashes alone.

See AUDIT-RESPONSE.md for the portability and edge-case reruns.
Run `python3 -B oracle/review_faults.py` to reproduce the eight
reviewer edits, `python3 -B oracle/review_loop.py` for the
nonterminating loop diagnostic and
`bash oracle/review_sweep.sh unit owners changes transition` for the
seed 73 samples. The mutation tool returns nonzero for a survivor,
including the explained ones. Keep its timeouts separate from
refusals. Verify the review manifest with the normal check.
`bash check.sh k` runs the K stages with an indexed workspace
created on demand. Only the default invocation also runs the
stock, capture, adapter and disabled-entry suites.

The `retry` and `census` arguments recheck the failing library cases
and the defects census with a synthetic local main commit for the
source archive. They keep separate results and return a nonzero
status if a case fails. This isolates errors from the missing refs.

Use `bash check.sh direct` for the extra resource-limit control.
It selects the same pinned toolchain by putting the directory of
`rustup which cargo` first on PATH. Neither the limit nor the
assertion changes.

The Rust compatibility surface is narrower than at the pin. The
adapter exposes Owner views by value borrowing path and owner from
the K pool. Direct mutable Vec fields, reference identity and generic
serde traits are unavailable. Unit and shared authorization consume the policy
projection in NOTES.md. Shared row comparison uses the K TOML
renderer as a proxy for the Rust Debug key. The inventory driver
still owns prefetch and lending results. Source files can span windows, while a TOML document and each
metadata pool must still fit a single u32 loan. The tests do not
establish parity outside these boundaries.

Use `bash check.sh extra` to run the hourly timeout and daily
publication cases on both builds without the rest of the suite.
See oracle/extra.json for their separate results.

## Wide loans

Short coverage inputs pass directly to K one at a time. This removes
the aggregate length bound on the iterator and its results. For a
path of at least 65536 bytes, K gets a head and a page on the first
call. The head spans the lesser of the path length and the frozen text
size. Every valid owner path is shorter than that text size because
its nonempty owner label also occupies the pool. K can therefore test
every candidate and the byte following it. On a hit K returns the
borrowed row immediately. On a miss K streams the prefix, exact input
bytes and suffix across pages. Only the complete error is decoded as
UTF-8. A single scalar may straddle pages.

The inventory read loop retains one error string by ID until the K
cursor publishes it. A read error ends the walk, so only one ID is
live. No error bytes need to fit the packed inventory. A normal blob
can span multiple windows. Packed names and links, TOML documents,
combined authorization input and associated scratch buffers still
have u32 extents. Exceeding those remaining limits can panic.

The paired executable compares owner lookup and coverage on a real
path longer than 4 GiB using demand-zero pages. This tests a hit.
It also compares paged hits and misses around two page boundaries,
nested owners, a multibyte character crossing a boundary, and empty
and long inventory errors. Additional binding substitutions check
that both new K answers control the Rust result.
