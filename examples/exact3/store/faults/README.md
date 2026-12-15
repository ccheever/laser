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
| Step Commit, Refuse, Takeover, Stale, Corrupt, CorruptAfterFlush | sfStep, sf_dispatch, sf_script_next and sf_after. K owns commit and refusal, prefix selection and corruption proof requests |
| OpenError CannotRecover, File, Repair | sf_accept takes the open status, Rust supplies Subject errors |
| Subject open, commit, entries | sf_advance issues requests with sf_subject_args. Caller owns writer objects and supplies observations |
| Rule Strict, WholePrefix, Refusal, Fence, Input | sf_accept, sf_prefix, sf_after, sf_valid and sf_refused choose verdicts for observed transitions |
| Limits exhaustive, samples | sf search parameters supplied by caller |
| Coverage exhaustive, sampled | sf_images_next charges points and images by branch and class |
| Report exhaustive_points, sampled_points, exhaustive_states, sampled_states, script, recovery | sf_report totals, split by phase |
| Finding line, rule, report and Display | sf_finding renders the line. Rust forwards it to the formatter |
| generated, explore, replay | sf_generated, sf_advance, sf_seed, sf_include, sf_replay, sf_resolve. K schedules all visits |
| NativeOp Create, Write, Truncate, Sync, Rename, Unlink, Mkdir, Rmdir, Directory, Read, Exists, Claim and changes | sf_native_step operation stream and sf_changes |
| NativeCut default, existing, folder, previous_owner, lose_directory, step, lose | sf_cut, owns inode mapping, names, pending and stuck changes |
| NativeCut images, masked, sampled | sf_images projections and cumulative counters |
| masks | sf_masks, K owns sorted unique sector subsets |

## Running

Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR to the
tool and output paths. Set RUST_TREE to the Exact3 source root for checks
and measurements. Supply K_PIN or LASER_PIN for a standalone compiler
outside its repository. The harness also recognizes the coordinator's
compiler pin file. Use absolute paths for tool and output locations.

Run `./check.sh build` for a standalone native build without the Rust
sources. Run `./check.sh` for the differential, Lean, Wasm and integration
checks and evidence.json. `./check.sh bench` runs one optimized workload.
Generated bindings and vectors live under CARGO_TARGET_DIR.
The faults suite includes the longer crash search. It takes substantially
longer than the active tests because each file operation replays requests.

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
K keeps the path of every attempted history, where Rust keeps one per
distinct image, and counts histories in u32. A search of tens of millions of
histories exhausts an arena where Rust still answers (BLOCKERS.md; the
crash.rs row of coverage.csv is partial).

sf_driver accepts the same file commands and additional requests for the
next refusal, trace, crash, counters and live range. It answers the last
request. A cloned host handle shares a command buffer. K owns the replayed
state, chooses refusals and cuts and emits the trace. Each invocation drops
the working arenas. The host retains immutable snapshot bytes and returns the
error payload it supplied at fault injection. A trace records the state at
entry to each eligible operation and inside each flush.

sf_cut takes a Unix path root, encoded native operations and caller
counters. K assigns file numbers, orders durable and pending changes,
generates and deduplicates images, projects each to names, and returns both
counter deltas in place. A short buffer reports the required byte count and
leaves counters alone. This stream needs offsets and result lengths below
u32::MAX. Only the projected suffix is validated as UTF-8.

The oracle records responses from the original Rust crate. Its modified test
imports, extra collectors and adapter exist only in scratch builds. Oracle
and adapter line counts exclude generated bindings. None counts as ported
source. The host supplies the open Subject implementation.

Counting .rs, .py, .sh, .js and .lsrk files, the oracle excluding the adapter
has 1,332 lines and the adapter (`oracle/adapter`) has 1,181.

## Subject requests

The caller loans a 55-word u64 frame initialized to zero. Set word 37 for
replay and word 54 to the step count. Each call to sf_advance consumes an
eight-word completion and returns the next request. The first completion
is zero. A zero return publishes word 46 (zero for success, otherwise
one plus the rule index), words 38 through 45 (coverage) and the finding
path selectors. SF_NONE rejects malformed storage. The frame layout and
continuation addresses are documented in traversal.lsrk.

| Request | Host operation |
|---|---|
| 1 through 4 | Open the first subject, read a tagged step, commit or take over |
| 5 and 6 | Pass edits to sf_include, or the encoded prefixes and writer rows to sf_prefix |
| 7 and 8 | Read the witness range or request a flipped crash |
| 9 and 10 | Take the trace or load one trace point |
| 12 and 13 | Request images or load the selected image and apply sf_remember if requested |
| 14 through 16 | Open the image, read rows and select the prefix, prepare the strict probe |
| 17 and 18 | Inject a repair refusal or open the writer for a refused commit |
| 19 through 21 | Open the repaired image, commit the probe, reopen a resulting image |
| 22 through 24 | Take the current crash, retain the selected prefixes, inject the commit refusal |

Each depth has its own borrowed handles. K selects the depth, trace index,
image index, next epoch, de-duplication scope, acknowledgement and rule.
The caller executes requests, marshals values and drops the handles on
return. The duplicate tables use caller storage and K-managed lengths.
The subject itself is an input to this crate. Arbitrary user-supplied
open, commit and entries methods continue to run in the caller.
