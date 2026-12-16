# Game 3D group integration

## Joined build on aa4e82d684f

The lead fixed the freestanding link in f9cf9aea46. No group needs to
change its K or a shared layout. Keep using the root entry point for
each group so its staged copy inherits the bulk-memory setting.
All 13 published rows remain done. No new group request or unassigned
row was present at the 19:43 merge. The [clean build receipt](oracle/wasm-build.json)
covers the integration revision with just the three build files changed
and the full lane checkout. Run `./check.sh` for the import tests and
Rust comparison. The build-only command does neither.

## Shared interface

The 91 shared records and 502 fields remain frozen. All 91 import
unchanged on 3214567e. The caller can pass an edited record and
a mutable slice together. The native, sanitizer, Pilot and Wasm
checks cover all 91 mutable loans and both material and override
encoders. See oracle/modules.py for the staged sibling layout.
Private provider types and functions stay with their callers.

The root check reads GROUPS.tsv in dependency order. Put production K
source paths relative to your directory in sources.order, one per line.
List only your implementation, without the root schema, vendor or test
suffix. Place helper declarations before use and prefix private symbols
with the group name. A group can provide providers.order listing any
additional K units it needs before its own sources. Keep a check.sh and
coverage.csv in your directory. The root check sets G3_JOIN_CHECK=1 in a scratch copy, requires fresh
evidence.json from each group, runs each available check
and verifies the joined sources. Send shared layout requests under
`## For the lead` in your NOTES.md. No requests were present at the first
integration after the handoff.

## Sun

The lead owns sun. Atlas, maps and producer can borrow G3Shadows from
types.lsrk. Call g3_cascade_room for guard texels. The sun README gives
the input and output spans for the live fit.

## Provider update at aa1a78cb3

There were no group requests at this merge. The asset, game core and
render-core copies have been refreshed without edits. The shared record
digest is unchanged. The cross-file example in oracle/modules.py now
passes G3Shadows from the values constructors to the sun guard for both
standard and high quality. Use only the public names from that example
when staging those modules separately.

The CPU fit handles settings before producer validation. Pass the actual
cascade count to g3_cascade_fit and g3_splits. They bound the number
of outputs and preserve the requested divisor. The producer must still
validate the count before registration. g3_sun_plan and the receiver
writer refuse counts above three.


## Clusters

The lead claimed this open row at 7e2b6a035 after the provider merge.
The latest fetch still had no clusters directory or request. Atlas and
sockets can use the frozen G3Lamp, G3Spot, G3LampRow and G3Light carriers.
The contracts in clusters/README.md include who releases view state.

## Effects

Commit 0cf4fd56e reserves effects for the lead. At f871cbfb9 the
shared branch still listed effects as open and had no such directory.
Both models and producer depend on it. The interface in effects/README.md
uses the frozen records. No layout or path changed.

## Geometry

The lead reserved this row in a041078e2. The heightfield sample
protocol, mesh capacity calls and flat word layouts are in the
[geometry interface](geometry/README.md). Each vertex uses seven
words and each index is local to the published shape. The caller
retains both loans through the last upload. No type layout changed.

## Visibility

Commit 31294e094 reserved visibility after the 07:54 fetch at 49a000de2.
There was no group directory on the shared ref. Five open groups need
this row directly or transitively. The [visibility interface](visibility/README.md)
keeps renderer-owned bound identifiers opaque.

## Models

Commit 97239f8d8 reserved models after checking the shared ref at 49a000de2.
Four open groups depend on it. The [models interface](models/README.md)
uses the existing look, arrival and asset records. No layouts changed.

## Animation

Commit ba7512d6b reserved animation after the coordinator fetch. The
[animation interface](animation/README.md) uses the existing clock,
instance and progress records. The sockets and producer groups can use
the current table. No additional shared types were requested as of the
09:39 merge at 0b618a2e6. The shared layout is unchanged.

## Sockets

Commit 5225bc28d reserved sockets after fetching the shared ref at
513a16a27 and checking for a group directory. The [socket interface](sockets/README.md)
uses G3AtJoint, G3Host, G3Socket and G3SocketView unchanged. The 09:58
merge brought no new requests for shared records.

## Maps

Commit f286ef856 reserved maps after the 10:30 fetch at 513a16a27.
There was no group directory or separate 3D branch for maps. The
[maps interface](maps/README.md) uses the existing attached, pool,
report and batch rows. No layout or path changed.

## Sky, atlas and producer

The lead reserved sky in d4c817709, atlas in fcc08894d and producer
in 5009ecd5c after checking the coordinator branch for each group.
The 13:22 merge had no shared-type requests. All three use
the frozen declarations. No group path moved. The 13:24 joined run checked
renderer callbacks, the part table and view retirement together.
All paths outside the two reference failures have passing evidence.

## Models

Import G3ModelWork and g3_model_work_{new,note,publish} from
[model_work.lsrk](shared/model_work.lsrk). For game/3d/src/models.rs
the generated K row replaces the pair of Rust cells. Start a delta,
note event 1 on each visit and publish it at the end of sync. New
catalogues, including animated copies, start from the K constructor.

## Maps

Use [model_work.lsrk](shared/model_work.lsrk) in game/3d/src/model_draw.rs.
Replace both draw loops' given counters with g3_model_work_new,
g3_model_work_note for each draw and stand-in batch count, then
g3_model_work_publish for the pass. The renderer keeps its handles.

## Producer

For game/3d/src/producer.rs, import g3_model_work_new and
g3_model_work_note from [model_work.lsrk](shared/model_work.lsrk).
An issued batch contributes one event 0. Return the delta's batch
count to the model draw caller. A skipped batch contributes nothing.

## Animation

For game/3d/src/model_animated.rs, use the same
[model_work.lsrk](shared/model_work.lsrk) visit and publication calls
as the rigid sync. Both adapters now share the same template, and
the animated path retains its own catalogue row.

## Animation

Use [animation_work.lsrk](shared/animation_work.lsrk) with the original
G3AnimationWork import from types.lsrk. For game/3d/src/animate.rs,
G3MotionBook and g3_motion_clear replace the two Rust readouts and
reset. Call g3_motion_note after composition. For game/3d/src/animate_upload.rs
use event 1 with the K-computed matrix count and bytes. The public
AnimationWork value is a field conversion at read time.

## Sockets

Use [animation_work.lsrk](shared/animation_work.lsrk) on the borrowed
palette book. For game/3d/src/socket_motion.rs replace visit, resolution
and composition increments with g3_motion_note and publish current
sizes with g3_motion_retained. For game/3d/src/socket_draw.rs note
candidates with event 2 and completed writes with event 5. No counted
event requires Rust arithmetic.

## Animation

Use G3PlayingSlots and g3_playing_new from
[playing_slots.lsrk](shared/playing_slots.lsrk) in game/3d/src/animate.rs.
Publish the result of g3_animation_active through g3_playing_publish.
The owner lends the active and deadline buffers. Its live lengths come
from the K header. The same module supplies g3_animation_lower for
slot, deadline and catalogue lookup.

## Sockets

Import g3_playing_find from [playing_slots.lsrk](shared/playing_slots.lsrk).
In game/3d/src/socket_motion.rs and game/3d/src/socket_draw.rs, replace
the Rust binary searches on the palette's playing slots with this call
on the borrowed K index and rows. A spare row after the active prefix
is never visible.

## Provider refresh at 3dfd1fda9d

The 15:24 merge followed unchanged checks at 14:37, 14:52 and 15:08.
All groups are still assigned. There were no requests in group notes.
The compiler is 335a4d45 and base remains at 007. The refresh includes
new core and render-core modules and a changed game-math interpolation
body. The joined library uses gm_exact_lerp, so the new revision needs
its own evidence. All three record layouts and the original 91 types
remain unchanged.

## Compiler 3214567e

All six Laser test calls in the gate name one file each. The gate
now requires a complete version 2 entry for that file, no entry
errors and matching test totals. See oracle/test_result.py. The
validator rejected eight inconsistent reports built from a passing
geometry result. Local arrays of nested records are available on this
compiler. The three published record layouts and the caller-provided
variable-length buffers need no change.

## Provider refresh at 03cc742837

No group requested a layout change at the 15:50, 16:07, 16:22 or 16:38
merges. The last merge brought 28 additional game-core files, four
updates to its content and frame modules and two additional render-core
files. The render-core callback type covers deadlines and arrivals in
that crate. The 3D work and playback records do not own those hooks.
The delivery and filesystem changes require no 3D adapter change.

## Staffing handoff at 17:05

Commit 07eb7e02b5 opens every group except animation and sets every
ready field to yes. Each already has a directory and a port. No group
is waiting for a missing shared record. [The import table](EXPORTS.md#imports-by-group)
covers every group. The original root path links to the frozen
schema in shared/ without copying it. The three additional modules are ordered
by the line totals in SEAMS.tsv. No group needs a local type substitute.

Animation retains the pending integrated checks for model_animated.rs,
animate_upload.rs and animate.rs. There is no directory-free group to
claim from the bottom of the list. Rows with a completed implementation
can return to done after their evidence and ownership checks.


## Final assignment check

All three [published operations](SEAMS.tsv) are adopted. No new
request was present at the 16:53, 17:09 or 17:23 merges. The active
animation group finished with the playback check. The five groups
that used the new records closed as their rows passed. The other
eight already had ports before the staffing handoff. Their ledgers,
K inputs, current group receipts and source coverage were verified
before restoring done. Each of the 13 groups has an implementation
directory. There is no unassigned group left to claim. The remaining
two test issues are tracked in [BLOCKERS.md](BLOCKERS.md).

## Provider refresh at aa4e82d684

All 13 published groups are done. The 18:39 merge brought no group
lane or new 3D request. It added eight clips, 58 core, 19 render-core
and three device files, and changed seven core and two device files
in the vendor selection. The [before and after inputs](oracle/provider-501.json)
match for every production and replay unit. The new filesystem walk
for the CLI has no consumer in this crate.
