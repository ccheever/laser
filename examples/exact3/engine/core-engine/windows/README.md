# Core engine windows

This group implements the app module. The tables map app.rs to the joined K build.
[Coverage](coverage.csv) records the verified subset. Use the environment
in PORTING.md and run `./check.sh` here. Use `./check.sh bench` for the
paired workload. Keep the original Exact3 source tree read-only.

| Rust item | K counterpart | State owner |
| --- | --- | --- |
| NAV_SNAPSHOT_SCHEMA | CE_NAV_SNAPSHOT_SCHEMA | wire codec |
| WindowWaker | CeWindowWaker | host callback lease, K closed flag |
| ExactApp | CeExactApp | instance registry, scheme and fence |
| NavSnapshot and its four fields | CeNavSnapshot with schema_version, plan_route_digest, auth_epoch, router | decoded snapshot |

| Rust owner | Methods | K entry points | Group |
| --- | --- | --- | --- |
| `WindowWaker` | `new`, `close`, `is_closed`, `wake` | `ce_window_waker_new`, `ce_window_waker_close`, `ce_window_waker_is_closed`, `ce_window_waker_wake` | windows |
| `ExactApp` | `new`, `app_scheme`, `set_app_scheme`, `plan` | `ce_exact_app_new`, `ce_exact_app_app_scheme`, `ce_exact_app_set_app_scheme`, `ce_exact_app_plan` | windows |
| `ExactApp` | `auth_epoch`, `fence_snapshot`, `register_window`, `update_window_target` | `ce_exact_app_auth_epoch`, `ce_exact_app_fence_snapshot`, `ce_exact_app_register_window`, `ce_exact_app_update_window_target` | windows |
| `ExactApp` | `unregister_window`, `find_window_by_target`, `window_count`, `broadcast_fence` | `ce_exact_app_unregister_window`, `ce_exact_app_find_window_by_target`, `ce_exact_app_window_count`, `ce_exact_app_broadcast_fence` | windows |
| `NavSnapshot` | `route_table_digest`, `encode`, `decode` | `ce_nav_snapshot_route_table_digest`, `ce_nav_snapshot_encode`, `ce_nav_snapshot_decode` | windows |
| `CoreEngine as Drop` | `drop` | `ce_drop` | windows |
| `CoreEngine` | `set_modal_container_bounds`, `set_dual_screen`, `set_fold_geometry`, `column_rects` | `ce_set_modal_container_bounds`, `ce_set_dual_screen`, `ce_set_fold_geometry`, `ce_column_rects` | windows |
| `CoreEngine` | `set_webpage_origin`, `set_window_name`, `attach_app`, `take_window_intents` | `ce_set_webpage_origin`, `ce_set_window_name`, `ce_attach_app`, `ce_take_window_intents` | windows |
| `CoreEngine` | `pop_window_intent`, `target_content_identifier`, `sync_auth_fence`, `seen_auth_epoch` | `ce_pop_window_intent`, `ce_target_content_identifier`, `ce_sync_auth_fence`, `ce_seen_auth_epoch` | windows |
| `CoreEngine` | `export_nav_snapshot`, `restore_nav_snapshot` | `ce_export_nav_snapshot`, `ce_restore_nav_snapshot` | windows |
| CoreEngine | sync_window_target | ce_sync_window_target | windows |
| CoreEngine | broadcast_auth_fence_if_attached | ce_broadcast_auth_fence_if_attached | windows |

The app holds a plan lease. The registry owns session order and optional
targets. Registration replaces and closes the old callback before unlocking.
Collection borrows the registry, retains live siblings in order and hands
the host a wake list. Recheck closure before each call outside the lock.
The host provides mutexes, atomics and callback lifetimes. Fence publication
pairs a saturating epoch with a URL before any collection. Window teardown
releases one registration. The session owns the router, guard evaluation
and projection. Windows owns the decision to request those operations,
intent order, the seen epoch and restore admission. A failed decode discards
scratch. Callers lend storage, publish only successful results and keep
the previous state on ordinary capacity refusal.

## Calling the group

[build.py](oracle/build.py) checks [join.list](join.list) and joins the
shared types, base 006 text and checksum, and eight local modules. The
route driver is a separate archive. Its sources must equal those in the
route port.

Each app has an ordered directory of registry pages. K gives the host
six radix digits derived from the upper 34 session bits. Walk children
in ascending order. Each page has at most 2^30 sessions. In rows[0] the
high half holds used pool bytes and the low half holds the count. Each
triple contains a session, a target span and an independent sorted index
word. The count's set bits select sorted runs, largest first. K merges
equal runs after append and combines runs into wake order on collection.
A span stores length above its one-based byte offset. One denotes the
empty string and zero an absent pooled target. Large targets use separate
loans selected by ce_windows_external.

Lend empty arrays initially. On capacity refusal, request new sizes from
ce_windows_reserve. A replacement closes the prior callback at the same
slot before unlock. Unregister moves the final dense slot to the returned
hole. Apply the same swap removal to leases and external targets. The
closure flags are atomic samples indexed by slot minus one. Retain the
selected slots before unlocking. K requests shrinkage at quarter usage.
The host drops empty pages and prunes their unused directory paths.

Snapshot words are ordered like the wire fields. A string word carries
length above a zero-based offset into a separate UTF-8 slice. For decode
the original wire buffer is that slice. Keep it alive through transfer.
A successful high word of zero publishes the low word count of bytes
(encode) or fields (decode). Status 1 asks for more space, 2 indicates
an invalid descriptor and 3 through 6 denote a magic, truncation, text
or suffix failure. The plan digest borrows trusted typed plan rows with
the four table lengths first. K owns the order, separators and hashing.
Each individual ABI slice has a u32 length. For larger native values
use wide.lsrk. It requests individual wire fields, controls merge order
and duplicate elimination, and chooses the next plan digest section.
Use validated plan handles. Never pass raw
wire bytes as private descriptor storage. Discard unpublished scratch
on error or trap. The adapter materializes typed Rust values at the
boundary. Its JSON conversions serve the exact-route request ABI.

## Host protocol

[effects.lsrk](effects.lsrk) owns the schedule behind the public API.
Call ce_windows_begin with a private 15-word frame, nonzero invocation
epoch, job and argument. Each nonzero result except 255 requests one
operation. Zero ends the job. Code 255 rejects an invalid start or a
stale reply. Only the owner may modify the frame. Words 0 through 5
follow CeRequest in types.lsrk. Return the same serial, epoch, operation
and handle to ce_windows_complete with the completion status and two
operation-specific data words. A mismatched reply leaves the request
outstanding. The answer and first failure are in words 8 and 12.
A synchronous nested call gets a new epoch and separate frame.

Job argument 1 enables 64-bit aggregate counts for paged registries.
Individual page collection retains its u32 error sentinel. Completion
handles and transfer payloads are u64. A registration request may issue one growth request and retry before
exchanging a lease. K closes the replaced lease before requesting unlock.
Publishing the fence precedes unlocking and collecting sibling slots.
The host retains those slots while locked. K orders unlock, closed-flag
sample, optional invocation and release separately for each retained
lease. Cancellation releases outstanding resources and keeps the first
failure. Host unwinding also drops guards and retained references.

K consumes session observations in order for modal commit, attachment,
queue invalidation, intent transfer and restore. A failed stage issues no
later requests. Single-effect methods use their K policy result directly.
The adapter's operation constants and NAV_SNAPSHOT_SCHEMA come from K.
The Rust interface still uses Rust values and platform synchronization.
This is completion of app.rs within its owner boundary. The shared
engine and the dependent crates are outside that claim.

## Evidence and limitations

Run with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN, LASER_PIN, EXACT3_PIN and RUST_TREE set as in the port
environment. With only the shared environment loaded the driver uses
EXACT3_BASE as the reference and creates private Cargo and Laser caches
when needed. The script reads the inputs
from RUST_TREE and writes the overlay only in scratch. CE_STOCK_TARGET
optionally separates the stock Cargo cache. CE_WINDOWS_TMP can
select a private build directory under CARGO_TARGET_DIR. The default check records
a failed full-crate gate in evidence.json and exits nonzero if the stock
contract fixture failure recurs. An independent oracle run also
reproduces the stock failure when Lake is unavailable. Every failed
gate exits nonzero. The shared engine build uses [join.list](join.list)
and reuses the lead's copy of the text primitives.

The Rust oracle and probes have 736 lines across nine files.
It also reads the original host helper and app literals from the assigned
test file. The Rust adapter has 1,289 lines across seven files including
85 lines of field conversion shared with the oracle. Generated bindings
are build output. No scaffolding counts as ported lines.

Rust executes the requested synchronization and callback operations,
retains Arc resources, lends physical storage, converts typed records and
invokes the requested engine dependencies. Session, link, guard, layout, input, publication and
commit owners outside this group stay in the reference engine. A separate
vendored K exact-route archive supplies restored-router validation and
active split projection. The Linux integration exercises the default
engine configuration. The AppKit name path and native back-guard flags
have portable decision tests only.

Floating point results compare by NaN class and otherwise by exact bits,
including signed zero. The default command samples up to 40 mutations
per implementation file. Run
`./oracle/mutate.sh wake registry digest snapshot bounds window effects wide`
to repeat just that sample. The per-file TSVs in scratch distinguish
build rejections from successful commands only by their exit codes.
The independent 38 directed changes in [faults.py](oracle/faults.py)
must each fail a value test. See [mutation-survivors.tsv](mutation-survivors.tsv)
for the four equivalent changes and [oracle/mutations.tsv](oracle/mutations.tsv)
for every sampled site. The trace omits elapsed time.

Run `./check.sh bench` to alternate optimized Rust and K on 500,000
acquire loads of live and closed wakers per sample. Each arm must observe
250,000 closed samples. It prints paired nanoseconds and peak resident
memory for the shared process.

## Audit regressions

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the seven findings and
[research.md](research.md) for growth measurements. The reference and
unmodified tests must emit the observed K return markers in
[reference_calls.txt](oracle/reference_calls.txt) and [calls.txt](oracle/calls.txt).
Substituting stock app.rs in scratch must match all records and fail
that gate. A 16-byte threshold forces segmented fields on the same
fixtures. The generated corpus compares two million decodes with the
stock Rust implementation and encodes every successful result through
both transfer formats.

After the integration phase, run `python3 -B oracle/probes/run.py`
with the same CE_WINDOWS_TMP or CARGO_TARGET_DIR to compare stock
and adapter registry churn. Linux x86-64 also checks sparse input
lengths on the 4 GiB boundary. These supplementary probes use the
two Cargo artifact lists saved by the check.
