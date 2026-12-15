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

The host still owns the snapshot and session storage. It supplies
effective inertness, names and target admission, performs engine posts,
drains and pumps the loader. K supplies dialog admission, press
classification and command selection, dismissal fences, closure and
retirement order, projection and cache decisions. The adapter stages
the output before changing session fields. The consumer must supply
complete, sorted scene rows and storage for the tree walk.

## Checks

From the hybrid directory, run `./dialogs/check.sh` for the standard
checks and `./dialogs/check.sh audit` to repeat mechanical edits.
`./dialogs/check.sh bench` measures nine paired runs of 100,000
reads of the same complete frame. The tests include the Rust dialog
cases, direct buffer and stack checks, and seeded native comparisons
of both reader contracts. The focus journey remains device-only.

The five implementation files contain 453 K lines. The three
adapter files contain 538 Rust lines including scene projection
and engine calls. The reference instrumentation and generated-input
checks use 420 Rust lines. The setup has 89 Python lines and the group
launcher has ten shell lines. Generated bindings and the common check
driver are excluded.
The replay and its additional boundary checks use 367 K lines.
The close notification gate tests the current scene generation
and inertness before issuing an event. The session still performs
the notification and synchronization after closing the stack.
