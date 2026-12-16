# Apple session ownership and work distribution

[GROUPS.tsv](GROUPS.tsv) assigns all 47 Rust files at fa6a2bcc once. The lead
writes the root files and lead implementations. Each other writer owns only
its named subdirectory, including its own oracle, check, evidence, notes and
coverage.csv. Keep each Rust path in just its writer's coverage.csv. The
existing stamp and tool subcrates are outside this assignment. The public
inventory in [README.md](README.md) names targets, including unimplemented ones.

## Shared contract

Use [types.lsrk](types.lsrk) from commit 3ea7f314d, SHA-256
`96f666f4c62673accb81910ef88f517fb07a6f63b431f5a3259ae024b58126f2`.
Only the lead changes it. A missing projection comes back to the lead.
Never maintain a private copy. Shared records contain public fixed-width
integer fields only. Closed alternatives with data use a checked integer tag
and payload. No separate shared sum declarations are needed. Preserve f32
and f64 wire values as u32 and u64 bits. Borrow text as validated UTF-8.
A span names a start and length in a separate byte slab. A u32 index into
an owner's storage is meaningful only with that owner. Validate a range
by subtraction. Use u64 for byte charges and resource handles. A zero
handle means absent, while node, slot and offset zero are valid.

## Build and shared records

Stage types.lsrk unchanged beside each consumer in scratch. Import the
needed names in **both** the calling module and the defining module, for
example `from "types.lsrk" import AppleRegistry`. On compiler 3214567e
all 33 shared records and their 165 fields passed cross-module argument,
return, edit and caller-owned arena tests. The generated relay reverses
the import order in its caller. Each case checks the returned value, an
edited record and an appended arena element on native O3, ASan/UBSan,
Pilot and Wasm. Each numeric record also passed a native call with a
read-only source slice and an editable destination slice. The driver
checks empty slices and a guard row after the destination.

Use these declarations directly. Keep the integer bit patterns of
floating-point fields and every published layout and name. Nested public
records also import successfully. Import each declaration directly from
its defining file. Keep sums and checked constructors private.

The AppleNames owner now imports AppleIdentifier and AppleCursor from
types.lsrk. Concatenate only identifiers.lsrk and cursor.lsrk, in that
order, after the import. The native owner accepts declaration-only
dependencies. Importing an executable helper into an owner still fails.
Portable replay imports AppleRegistry and both cursor records. Its
private probes share a module with the functions they exercise. Ordinary
sibling functions can accept edited records and arena loans. Keep
private vendor helpers in dependency order and avoid duplicate exports.

The root check builds the lead libraries first, then visits landed groups
in dependency order, breaking ties by the published TSV order. A group
can start against this contract while a provider has no landed files.
The staffing state never excludes a landed adapter. Each group check runs in a
scratch copy and leaves the other writer’s report untouched.
The final native link force-loads the release archives together so even
unused duplicate symbols and unresolved cross-group references fail.
The gesture and motion archives are separate. Import AppleReorderRow,
AppleGesture, AppleRequest, AppleCompletion and AppleProgress from the
shared file. Use the applemotion prefix for motion. The native gesture
profile stages the session snapshot producer, gesture facade and image
consumer in one scratch workspace. Run both visitor tests and the image
ABI test, then suppress each side of the session handoff separately.
LEAD-NOTES.md describes archive discovery and pending group questions.

### Fleet build

Use `./check.sh build` from the Apple root. For each archive use the
same staged K source as the native build. The fleet path takes the
source assemblers for snapshot, gestures, motion, text and Canvas
directly. Snapshot's observed_source() includes the raw catalogue and
scene tier rules. Keep these in the shot archive before adding the pixel
and response functions. Run the lead gesture replay as an independent
client so the group’s per-file mutation fingerprints remain unchanged.
[The archive inventory](oracle/group_stage.py) identifies all
20 archives by group and relative path. Each build clears the previous
archives and checks the complete manifest before joining. Update the
inventory with any change to a group's outputs. The archives include
eight owners. Compile the
owners as K without requesting Rust bindings. Verify the published
provider hashes in [provider-pins.json](oracle/provider-pins.json)
when a dependency has moved since a group copied it. Mirror just
that release in scratch. An unrecognized copy fails the build. The regular check
builds and exercises those bindings.

[The join](oracle/fleet.py) stages one root for native64 and wasm32.
It preserves the public exports from motion and Tier-2 text, checks
repeated provider bodies for equality, and rejects lost ABI exports or conflicting
sibling contents. The frozen record module remains an import. Shared
arena helpers stay private to the joined unit because Wasm cannot
export arena loans. The 17 shared modules enter through the gesture
owner, direct imports and the remaining staged definitions. The
settings and Markdown providers supply implementation source only.
Compile the root twice with `--release --lean`. The archive link checks
native symbols without executing the result. Run the combined suite
without arguments for smoke calls, test clients and Cargo comparisons.

## Ownership and interfaces in build order

Needs in the TSV describes integration order. The lead finished its seven
paths. All eight open groups are ready. The staffed snapshot group
superseded the lead’s earlier claim at the 9103dc16d5 merge.
Use recorded dependency replies in isolated tests until a provider lands.
A missing production operation needs a named local K implementation and
a research note. Replace it on integration. Group boundaries below use
borrowed inputs, exclusive edits and caller-lent output slabs. The host
owns physical pointer conversion and individual platform calls.

| Group | Rust lines | K entry points and startable work | Publisher and release |
|---|---:|---|---|
| lead | 805 | apple_links_create(deferred), apple_links_select(flags, action), apple_links_grid(bits), apple_revision_rows(array, last), apple_revision_loan(request, catalogue, edit loan), apple_identifier_visit and finish. Start with registry and reader vectors. | A constructor transfers one registry to session boot. Bits 0–9 select open, accessible, requests, account requests, lists, seek, router, transport, settings and row pairs. Grid bits zero mean absent. A cursor owns sorted slot records, name bytes and since. Emit removals before advancing the epoch. Its caller frees it. A revision transferred by take outlives the session and is released once by its reader. |
| snapshot | 1,619 | apple_snapshot_apply, apple_snapshot_install, apple_snapshot_list, apple_snapshot_visit, apple_snapshot_visit_reorders, apple_snapshot_render, apple_snapshot_observe, apple_snapshot_publish. Import AppleHeld and apple_shared_held_install from the staged declarations and revisions module. | AppleHeld owns scene, grid, roots, lazy order and all-node caches (ready bits 0 and 1), modals, entries and name/error storage. Publish after base validation. Invalidate derived caches on apply. Views expire on the next corresponding edit or free. |
| gestures | 1,500 | apple_gesture_register_dsl, apple_gesture_step_pointer, apple_gesture_advance, apple_gesture_reorder_sync_snapshot. Begin with pointer and foreign visitor traces. | AppleGesture owns the motion engine, runtime, last events and two drain queues. Snapshot lends AppleReorderRow plus ID bytes during a visit. Detach cancels node work. Draining commits leaves haptics alone. Drop releases both and the runtime. |
| text | 1,709 | apple_measure(edit request, runs), apple_boot_styled_inputs, apple_session_font_ref. Begin with offer conversion and label cache. | The window owns its cache and callback loan. AppleMeasure indexes runs and paragraph data. Width/height tags 0, 1, 2 mean definite, min, max. Publish finite AppleMetrics to cache only for eligible runs. Release font holds, stress corpus and cache with the window. |
| canvas | 1,274 | apple_canvas_validate, apple_canvas_lower, apple_canvas_take, apple_canvas_apply_drawing. Start with command and word vectors. | AppleDrawing owns worker, replies, ordered retirements and pending acknowledgement. Keep the head on backpressure. Transfer a frame's scene, rows, commands and errors together. Free drops frame storage. Worker teardown releases wake exactly once. |
| calls | 1,654 | apple_app_modules_take, apple_app_modules_publish, apple_app_modules_reply, apple_ibex_carrier_call, apple_mac_calls_pump. Begin with notice order and argument shapes. | ApplePending owns inbox, ordinary FIFO and live calls keyed by ticket. Notice kind 0 cancels, 1 starts, flags bits 0 and 1 mean stream and gesture. Validate sequence before delivery. Complete or cancel each nested continuation once. AppleWorker drains answers then releases jobs, runtime and wake. |
| window | 2,739 | apple_app_create, apple_session_update_owner, apple_host_command_wire, apple_session_resize_placed. Start with share and navigation encoding, viewport verdicts and wake lifetimes. | AppleApp owns the shared plan and auth epoch. Each window retains one app hold and owns WindowIo slabs, controller and geometry. Stage updates before publication. Last release including in-flight wakes drops the foreign wake handle. |
| session | 3,388 | apple_boot_inputs, apple_session_run, apple_session_take, apple_session_acknowledge, apple_session_refuse, apple_session_drive. Start with URL, turn and failure policy. | AppleSession owns the loader, errors, output, carried exchanges, clock origin, settle hook and optional group owners. Retention 0 forgets after hook, 1 reads, 2 keeps. Preserve taken revisions, refuse stale answers, cancel exchanges and drop child owners before final release. Settings keys belong to the app namespace. Only the host touches preferences, allocator and clock. |
| contracts | 1,233 | apple_non_applier(path) and source census. Start with the pinned Swift inventory. | The build owns the immutable exclusions. A scan owns its file list and counter scratch, publishes the complete diagnostic set, then releases scratch. Keep the original source-contract tests in Rust. |

## Calls that leave K

Copy the request/completion discipline of delivery and filesystem.
An owner keeps one outstanding AppleRequest per job. Operation zero is
idle. Reserve ranges 100–199 for session, 200–299 for snapshot, 300–399
for gestures, 400–499 for text, 500–599 for canvas, 600–699 for calls,
700–799 for window and 800–899 for contracts. The host executes the
named operation once, lending bytes only for that call. Match operation,
session, generation and ticket before applying AppleCompletion. Status
zero succeeds, negative values carry host errors. K decides whether to
retry, release a handle, advance, or publish. Return AppleProgress with
status (0 done, 1 suspended, 2 needs space, negative refusal), visible
count, consumed prefix and remaining charge. Keep the first error through
cleanup. Cancel drops unpublished work and resolves pending holds. On trap
discard private edits, treat the charge as unknown and do not replay an
already visible effect. No mutable global registry or callback state.

Run checks with the pinned tools and unmodified Rust inputs. Build any
adapter in scratch only. Exercise cancellation, retry, stale generation,
exact capacity, one-short capacity and failure before and after publication
where applicable. Record only the rows actually reached by each test.

## Shared storage and callback imports

[SEAMS.tsv](SEAMS.tsv) ranks Apple interfaces by the original lines of
the waiting files. The group coverage ledgers supply the lengths.
The [file map](shared/waiting.tsv) is the reverse index. A file can wait on more than one interface. A published row
means the K module and its independent caller are available. It does
not promote the Rust file. Group ownership remains in GROUPS.tsv.

Stage the required shared files as siblings of types.lsrk. Import each
frozen record directly from types.lsrk in every module that names it.
For example, a client of the gesture visitor uses these two declarations.

```
from "types.lsrk" import AppleReorderRow, AppleSpan
from "reorder.lsrk" import AppleVisited, apple_shared_reorder_collect
```

[EXPORTS.md](EXPORTS.md) gives the 12 added record layouts and 76 public
function signatures. Each new record is declared in its owning module.
All 33 records in types.lsrk keep their original layouts. The added
AppleMailbox record contains booleans and crosses modules by value or edit.
The session controller and nested completion helpers specialize a named
predicate and dispatch a stored choice with a private tagged sum.
An adopted interface has a checked consumer. Both controller entry
points use the shared session request. Stage shared/revisions.lsrk, shared/hooks.lsrk and
shared/reorder.lsrk beside types.lsrk and row.lsrk for snapshot. The production entry imports the
installer directly. It commits the root prefix and clears both order
caches only after scene acceptance. A refused delta keeps both views. The ledger
retains only the remaining consumers, so adoption can coexist with waiting
paths. Each root creates and budgets its own arenas and lends
them to the imported operations. Keep data and row arenas paired.
For a native owner, stage the executable bodies in its entry file if
necessary. Only declaration modules can be imported by that backend.
On 3214567e the owner still rejects an imported helper even when it
returns a constant. A borrowed slice cannot leave an owner method.
Keep typed event loans with motion and pass numeric IDs to the Apple
owner. Cross-module record arenas use direct arena arguments. An arena
of records cannot provide a slice view. A payload sum stays private.
See the minimal programs in the lane's BLOCKERS.md.
See [LEAD-NOTES.md](LEAD-NOTES.md) for replacements by group and
[NEEDS.md](NEEDS.md) for the types retained by other providers.
