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

The production join in [build.py](oracle/build.py) places the two base
004 prerequisites before the shared declarations and the six local
modules. The private registry stores a live count followed by sorted
triples of session ID, target span and one-based callback slot. The
target span puts length above the one-based offset. An empty target
uses span 1 even if the pool is full. Span 0 means no target. Host code can lend
zeroed initial storage or call ce_windows_reserve after a capacity
refusal. Keep rows and the byte pool private to one app and exclusively
borrow both when editing. A replacement returns the slot whose prior
lease must be closed before unlock. The closure flags are atomic host
samples indexed by slot minus one. Retain the returned slots before
unlocking. Scheme stores and epoch stores use release ordering.

Snapshot words are ordered like the wire fields. A string word carries
length above a zero-based offset into a separate UTF-8 slice. For decode
the original wire buffer is that slice. Keep it alive through transfer.
A successful high word of zero publishes the low word count of bytes
(encode) or fields (decode). Status 1 asks for more space, 2 indicates
an invalid descriptor and 3 through 6 denote a magic, truncation, text
or suffix failure. The plan digest borrows trusted typed plan rows with
the four table lengths first. K owns the order, separators and hashing.
Use u32-addressable buffers and validated plan handles. Never pass raw
wire bytes as private descriptor storage. Discard unpublished scratch
on error or trap. The adapter materializes typed Rust values at the
boundary. Its JSON conversions serve the exact-route request ABI.

## Evidence and limitations

Run with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
KPORT and RUST_TREE set as in the port environment. KPORT supplies
the compiler-pin and exact3-pin files. The script reads the inputs
from RUST_TREE and writes the overlay only in scratch. CE_STOCK_TARGET
optionally separates the stock Cargo cache. CE_WINDOWS_TMP can
select a private build directory under CARGO_TARGET_DIR. The default check records
a failed full-crate gate in evidence.json and exits nonzero if the stock
contract fixture failure recurs. An independent oracle run also
reproduces the stock failure when Lake is unavailable. Every failed
gate exits nonzero. The shared engine build uses [join.list](join.list)
and reuses the lead's copy of the text primitives.

The Rust oracle has 355 lines across wake.rs, reference.rs and fixtures.rs.
It also reads the original host helper and app literals from the assigned
test file. The Rust adapter has 816 lines across four files including
76 lines of field conversion shared with the oracle. Generated bindings
are build output. No scaffolding counts as ported lines.

The host still executes synchronization and callback operations, retains
Arc resources, lends physical storage, converts typed records and drives
engine requests. Session, link, guard, layout, input, publication and
commit owners outside this group stay in the reference engine. A separate
vendored K exact-route archive supplies restored-router validation and
active split projection. The Linux integration exercises the default
engine configuration. The AppKit name path and native back-guard flags
have portable decision tests only.

The default command also runs the sampled mutation campaign. Run
`./oracle/mutate.sh wake registry digest snapshot bounds window`
to repeat just that sample. The per-file TSVs in scratch distinguish
build rejections from successful commands only by their exit codes.
The independent 24 directed changes in [faults.py](oracle/faults.py)
must each fail a value test. See [mutation-survivors.tsv](mutation-survivors.tsv)
for the two equivalent changes and [oracle/mutations.tsv](oracle/mutations.tsv)
for every sampled site. The trace omits elapsed time.

Run `./check.sh bench` to alternate optimized Rust and K on 500,000
acquire loads of live and closed wakers per sample. Each arm must observe
250,000 closed samples. It prints paired nanoseconds and peak resident
memory for the shared process.
