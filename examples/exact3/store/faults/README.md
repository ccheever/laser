# Crash exploration

Experimental interface for exact-store-faults. Coverage tracks implementation separately.
K owns the disk, pending operations, enumeration and progress. Borrowed inputs live
through the call. Published results belong to the caller. Unpublished scratch is
released on return. The Rust oracle is test scaffolding.

| Rust | K interface and owner |
|---|---|
| UNIT, Image | 4096-byte units, sfFile records and byte storage owned by the disk |
| Call Write, Truncate, Flush, InsideFlush | sf_point call codes, recorded before publication |
| Files default, clone, from_image, create, remove, fail_at, crash | sf_driver replays the shared request stream into one sfDisk and freezes snapshots |
| FileInventory present, kept and FileLayer len, read, write, truncate, flush | sf_step and sf_inventory, kept inherits false from FileInventory. Disk owns live and durable extents, fault and call counters |
| Crash states, resolve, flipped | sf_enumerate, sf_resolve, sf_snapshot mode 2, snapshot owns base and operations |
| States exhaustive, images, histories | sfImage and sf_enumerate, search owns distinct images, first paths and attempted count |
| Rows, Edit Put, Delete, Durability Strict, Relaxed | sfRow spans and edit stream owned by script |
| Step Commit, Refuse, Takeover, Stale, Corrupt, CorruptAfterFlush | sf_generated and sf_after for commit and refusal, sf_prefix for takeover, sf_snapshot for corruption. Rust owns the visitor cursor and witness selection |
| OpenError CannotRecover, File, Repair | sf_accept takes the open status, Rust supplies Subject errors |
| Subject open, commit, entries | Rust callback boundary, each writer owns epoch and rows |
| Rule Strict, WholePrefix, Refusal, Fence, Input | sf_accept, sf_prefix, sf_after, sf_valid and sf_refused choose verdicts for observed transitions |
| Limits exhaustive, samples | sf search parameters supplied by caller |
| Coverage exhaustive, sampled | Rust visitor counts points and distinct states using the K search results |
| Report exhaustive_points, sampled_points, exhaustive_states, sampled_states, script, recovery | sf_report totals, split by phase |
| Finding line, rule, report and Display | sf_finding renders the line. Rust forwards it to the formatter |
| generated, explore, replay | sf_generated, sf_seed, sf_include, sf_replay, sf_resolve. Rust still schedules nested visits and invokes Subject |
| NativeOp Create, Write, Truncate, Sync, Rename, Unlink, Mkdir, Rmdir, Directory, Read, Exists, Claim and changes | sf_native_step operation stream and sf_changes |
| NativeCut default, existing, folder, previous_owner, lose_directory, step, lose | sf_cut, owns inode mapping, names, pending and stuck changes |
| NativeCut images, masked, sampled | sf_images projections and cumulative counters |
| masks | sf_masks, K owns sorted unique sector subsets |

## Running

Run `./check.sh` in this directory with the lane workspace present. It creates
disposable Cargo workspaces under scratch, collects traces and answer bytes,
runs native, sanitizer, Pilot, Lean, allocation-free Wasm and integrated checks
and writes evidence.json. `./check.sh bench` runs just the optimized sector
mask workload. All generated bindings and large binary vectors live in scratch.

## Interfaces

Each disk request in sf_session is a byte tag, u32 file number, u64 offset or
seed, u32 length or sample count and optional bytes, all little endian.
Tags 1 through 13 are len, read, write, truncate, flush, create, remove,
fault, initial image file, inventory, flip, resolve and states. Tags 3, 9 and
12 carry bytes. Each answer begins with status. Status 0 is success, 1 is
absent or invalid path, 2 is short read, 3 is no space, 4 is number reuse
and 5 passes back an opaque host error. States include exhaustive status,
history count, sorted images and the first path for each image. sf_snapshot
takes a frozen crash directly. An invalid resolution has length zero.

sf_driver accepts the same file commands and additional requests for the
next refusal, trace, crash, counters and live range. It answers the last
request. A cloned host handle shares a command buffer. K owns the replayed
state, chooses refusals and cuts and emits the trace. Each invocation drops
the working arenas. The host retains immutable snapshot bytes and returns the
error payload it supplied at fault injection. A trace records the state at
entry to each eligible operation and inside each flush.

sf_cut takes a canonical UTF-8 root, encoded native operations and caller
counters. K assigns file numbers, orders durable and pending changes,
generates and deduplicates images, projects each to names, and returns both
counter deltas in place. A short buffer reports the required byte count and
leaves counters alone. This stream needs offsets and result lengths below
u32::MAX. It does not accept arbitrary non-UTF-8 OS paths.

The oracle records responses from the original Rust crate. Its modified test
imports, extra collectors and adapter exist only in scratch builds. Oracle
and adapter line counts exclude generated bindings. None counts as ported
source. The explorer still requires a Rust Subject and visitor. See research.md.

The oracle excluding adapter has 815 lines. The adapter has 474 lines.
