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

## Boundaries

Rust still gathers IDs from the snapshot, reads the engine test-ID
cursor, maintains the backing maps and forwards feature calls. It
provides inherited state, dynamic colour and material results,
symbol bytes and quiet intervals. The caller decides which tables
to visit for invalidation. K merges the raw mask events, compares
generation and child state, chooses the node order, computes scroll
bounds and emits the wire sections. The shared field and delta
writers call the same colour conversion.

## Verification

Run `./delta/check.sh` to capture the Rust results, compare all three
execution paths and Wasm, and replace the selected bodies in the Rust
tests. Add `audit` for fresh mechanical edits, or `bench` for nine
paired timings of 200,000 length-prefixed UTF-8 writes. Use the root
`./check.sh jvm` for the opt-in Android canvas and host suites.

The implementation spans 444 K lines in six files. Replay and
boundary checks use 461 K lines. The temporary
adapter has 433 Rust lines. Observers, boundaries and the seeded
generator add 178 Rust lines. Setup and scratch-package substitutions
use 189 Python lines and the launcher uses ten shell lines. The
common driver and generated bindings are separate.

The group check captured 14,363 observations and replayed 2,579
distinct inputs in 16 cases on all three builds and in the Wasm
trace. The seeded comparison passed a million strings including
27,040 empty and 785,574 containing a zero byte, plus a million
colour words. The adapter refused all 24 early returns. The tests
rejected all 20 directed changes and 129 of 130 sampled edits.
The remaining comparison follows an early return on equality.
See [evidence.json](evidence.json) and the [sample review](mutation-survivors.tsv).
