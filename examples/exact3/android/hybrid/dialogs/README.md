# Dialogs

The [interface table](../README.md) lists the public surface. The
session lends a snapshot, the current stack of node and generation
pairs, and its last published EXDG frame. K computes the next stack,
the reverse list of retirements, the hidden roots, press and dismissal
decisions and the next emission. The owner installs changes only after
the call succeeds. An empty emission and clearing the last frame are
separate outcomes.

The two readers share a traversal. One requires the complete frame,
the other reports the start of the following section. A successful loan
contains the byte count followed by rows, nested actions and stack IDs
in wire order. Each string is a byte offset and count into the caller's
frame. Zero words means a malformed frame. All ones requests more room.

## Interface

The stack consists of node and generation pairs in presentation order.
A successful close or reconciliation partitions the draft into survivors
and retired pairs. Its result counts retired words at the end of the
draft, with the most recent dialog first. Opening a new generation
removes the old pair before pushing its replacement. Close requests
check a separate request ID, node and generation on completion.

The scene loan starts with 18 words. It identifies the row and edge
counts, text kind and disabled bit, stack size, whole, forced and dirty
flags, prior byte length, revision presence and four stream counts,
three table tags and the depth limit. Each of the 26-word rows contains
the ID, item presence, generation, inert bit, flags, kind, dialog
presence, command, kind and closing policy, part owner, part, style,
parent, previous root membership, reading-order membership, child
offset and count, and four strings as offsets and lengths. Stack pairs,
changed dialogs, removal pairs, changed descendants and children follow.
The first bytes of the data loan hold the previously published EXDG.
The writer returns a byte count and a high word requesting retention,
clearing or replacement. All ones refuses the draft.

## Retained state and effects

One session holds the following K stores. The open stack retains
node and generation pairs. The hidden root bank receives the membership
bits emitted by the K scene walk. A row directory with empty payloads
holds the current turn's close marks. The invoker queue detaches before
any reentrant call. A separate pair queue holds close notifications in
retirement order. An independent frame store retains the last published
tail. Clearing this frame leaves the session delta alone.

The scene supplies rows, names, inertness and target admission. The shim
projects them into flat loans. K sorts and deduplicates the candidate
IDs, checks both old and new membership, chooses the projection size,
then writes and publishes the visible frame. K also owns the request
counter, decision fence, monotonic timestamp and pending tail policy.

For a native event, ah_dg_post first requests a shown-input post.
Only a queued verdict can advance. The next requests are an optional
fence, drain, dispatch verdict and loader pump. The continuation carries
the answer across the pump. The engine owns its identity and performs
the requested effects. ah_dg_finish controls presentation, pending
tail state and delivery of the ordered close events.

## Checks

From the hybrid directory, run `./dialogs/check.sh` for the standard
checks and `./dialogs/check.sh audit` to repeat mechanical edits.
`./dialogs/check.sh bench` measures nine paired runs of 100,000
reads of the same complete frame. The tests include the Rust dialog
cases, direct buffer and stack checks, and seeded native comparisons
of both reader contracts. The focus journey remains device-only.

Six files contain 498 group K lines. The seven adapter source files
contain 751 Rust lines before assembly. They also use 86 shared Rust
lines for node and frame loans. Capture, fixtures and native comparisons
use 522 Rust lines. Assembly uses 133 Python lines. The launcher uses
ten shell lines. The replay uses 403 K lines. Generated bindings and
the common harness are excluded from these counts.

The Android source contract requires the Kotlin files and a build
selection. The dropped focus journey requires an APK and a device.
Those tests remain at rung 0. Neither is counted as a complete K replay.
