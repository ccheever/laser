# Scene delta

The [interface](../README.md) defines the public role conversion.
The encoder borrows the scene and sends draft bytes to the session.
The frame header carries revision, generation and whole flag followed
by root, removal and renewal lists and the count of node rows.
A sparse row starts with node ID and a byte mask. The mask selects
geometry, paint, text style, clip, scrolling, children, text and
metadata in that order. Feature owners append their tails before
the session lends the frame to flight.

The shared RGBA conversion is also used by the field hints writer.
K receives colour channels, lengths and numeric codes in the scene's
order. It writes little-endian wire values, including the original
float bit patterns.

## Interface

The first five words in a revision loan are the whole bit, forced
recovery bit, entry count and the two entry and node table codes.
Removal pairs follow. The result is a whole decision, an entry
invalidation bit and every removed node ID in order. The side-table
mapping is separate. Its input orders authored state, paint, material,
text colour, font, heading, typography, effect, image style, colour
roles, clip, text, label, field hints and image source.

The tree loan has six header words for whole, force, the scene scroll
flag and the numbers of nodes, roots and mask requests. Each sorted
row has 14 words. The node ID, presence, generation and flags precede
the last sent presence and generation, the live and published child
ranges, and the raw bits of x, y, width and height. Roots and mask
requests precede the child data. A missing previous list has all ones
as its length. The patch scratch holds two words per node for merged
masks and first-touch order. A whole walk needs a visited word per
node plus a stack for roots and child links.

Geometry writes 31 bytes. When the result includes four more bytes
the caller retains that word with the ID for the accessibility tail.
The motion writer accepts sorted rows with two timing records, the
revision changes, table removals and selected node masks. It clears
stale animation rows too. A short count of all ones discards the
draft. Strings are already UTF-8 by contract. Their lengths count
bytes, including embedded zeroes.

## Session storage

The [frame API](../EXPORTS.md#frame-bytes) controls the draft.
The Rust adapter retains a byte loan and a three-word header.
K requests any growth and rejects nested or excessive completions.
A direct writer receives only its reservation. Feature writers that
still expect a Vec produce an independent section first. K copies and
commits the section. Only the completed prefix can reach flight.

## Retained state

Each session supplies independent K directories for sent generations,
the ordered root row, child lists, authored inertness and quiet intervals.
The two inertness walks use a K stack of ID and parent-state pairs.
The visited directory marks roots before descendants and retires
with the draft. A directory lookup returns a borrowed word range. Presence is distinct
from length, so an empty child list is different from an absent parent.
The quiet comparison uses both unmodified float words. A changed sign
of zero counts as a change. The flight reset clears the same stores
that the encoder reads. An ordinary removal erases sent generation
and children. A node replaced in place keeps its previous inert bit
until the replacement has been compared.

The engine enumerates identifiers into a separate draft. The K label
store owns UTF-8 bytes and the last offset and length for each ID.
Publish the draft when the engine returns a cursor. Discard it on a
cache hit. The metadata writer and dialog projections borrow the same
published text without reconstructing the Rust map.

For reparenting, the snapshot lends children and current generations.
The adapter pairs each one with the previous generation loan. K compares
each parent or root list independently, using a permutation from
base_sort32 to search the old list with base_lower32. It reports a
move only for a newly attached ID with a live row and the same sent
generation. The output follows the input order, including duplicates.
The Rust fixture records each original loop's output before comparing
the combined reparenting list in the integration tests.

## Paint, ink and feature order

The paint projection accepts zero or eighteen source words. K selects
the active background and four border colours. Widths and radii keep
their original bits. Text colour presence is independent of the ARGB
value. A raster image skips authored text colour. A symbol can use
that colour, an explicit image tint or a later surface fallback.
The caller applies dynamic roles before the fallback check.

K also chooses which tail writers to call and in which order. The
feature word names motion, navigation, Tier-2 text, video, vectors,
transforms, dialogs and native views. Gestures and valued entries
are unconditional. A whole frame requests the motion snapshot.
The entry controller removes hidden rows from back targeting and
applies the guard to the first surviving top.

## Boundaries

Rust still gathers IDs from the snapshot, reads the engine test-ID
cursor, enumerates invalidations and calls the feature encoders. It
provides inherited state, dynamic colour and material results,
symbol bytes and quiet intervals. K also retains covered roots, entry membership and scrollable IDs.
The entry walk needs the ordered union of old and new IDs. Covered
roots use the symmetric difference to select geometry updates.
K selects reparented roots and quiet-band notifications,
merges mask events, compares
generation and child state, chooses the node order, computes scroll
bounds and emits the wire sections. The shared field and delta
writers call the same colour conversion.

## Verification

Run `./delta/check.sh` to capture the Rust results, compare all three
execution paths and Wasm, and replace the selected bodies in the Rust
tests. Add `audit` for fresh mechanical edits, or `bench` for nine
paired timings of 200,000 length-prefixed UTF-8 writes. Use the root
`./check.sh jvm` for the opt-in Android canvas and host suites.

The implementation spans 659 K lines in ten files. Replay and
boundary checks use 734 K lines. The temporary adapter has 743 Rust
lines. Observers, boundaries and seeded generators add 555 Rust
lines. Setup, scratch-package substitutions and input checks use
569 Python lines. The launcher uses ten shell lines. The common
driver and generated bindings are separate.

The group checks retain all 2,579 previous observations and cover
35 additional root, movement and quiet cases, plus 516 set cases.
These include both merge modes on every pair of subsets of four
IDs. The native retained-state test compares a million updates
with Rust maps and sets. It compares old child lists, the presence
of empty values, changed generations, deletion, and the complete
ordered result of a union or symmetric difference at each step.
The earlier string and colour streams compare another million
inputs each. The mask check adds 17 stream cases and the gesture projection
adds 65 more. K chooses sections for each of the 25 input streams.
An authored gesture edit may contain an empty string. A new node
inherits only a nonempty gesture. The gesture planner sorts an
index permutation to identify duplicates and returns marks in the
original order. A whole frame selects only the node entries. In
a separate million generated streams, a Rust set model compares
the marks and the untouched output suffix. This model supplements
the original encoder observations.

The 59 additional observations cover 19 paint projections, 36 ink
decisions and four feature sequences. The K boundary cases also
check all 256 feature masks with and without entries on both whole
and incremental frames. This exercises the planner independently of
the host build flags.

The four new K files have separate samples of 40 edits.
The input digests are in [oracle/sweep.json](oracle/sweep.json).
