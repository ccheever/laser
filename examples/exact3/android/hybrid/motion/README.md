# Android gestures and layout

The interface in [the crate README](../README.md) is the intended
session boundary. The release in this directory exposes individual
operations of that boundary. The Android session still drives some of
the ordering and keeps the original signature for every Rust test.

## Ownership

K chooses touch slop, interprets the Android curve and time flags,
maps pointer phases, packs scroll and reorder flags, admits authored
style changes and projects sampled values. The session lends an array
of binary64 words to each projection. Bits 0 to 5 of the mask say
which values exist, bits 6 and 7 indicate settling and held properties
and bit 8 indicates height participation. Compare NaNs by class and
other numbers by bits, including signed zeros.

Each session lends an initially zero two-word header with space for
three additional words per live entry. K maintains height membership,
last lifecycle, FIFO order, haptics, delivery, height readoption and
release. Each commit references an opaque provider value by loan
number. A detach removes matching height and cue records and publishes
the discarded commit numbers. A drain publishes each surviving number
once. The Rust shell provides backing memory, owns typed provider values
until retirement, invokes the provider and arranges registration,
seeding and frame operations. The snapshot owner also retains node and
style maps. K writes the four kinds of tail records and decides style
equality, omission and changes to individual keys. Session-wide resets
and ordering of the rows are still Rust work.

The sync decoder takes one temporary u32 per input byte. It checks the
length before advancing each cursor and validates UTF-8 against base.
List descriptors use fourteen words, slots six and handles four. K sorts
equal indices in their original order with a stable merge. Each slot
occupies at least twenty input bytes, enough for the descriptor and a
six-word temporary copy. Keys and names reference the borrowed frame
only during the call. A frame can have unconsumed trailing bytes. The
adapter transcribes the returned rows into typed provider arguments.

Layout observation uses one K command at a time. Command 1 sets timing,
2 clears an old transition, 3 lends a non-OKLab rectangle to the engine
and 4 reports success. Zero reports failure. A timing refusal prevents
the rectangle from reaching the engine. A sampled frame never writes
back into layout.

## Provider and tests

The pinned motion provider under vendor/motion is unchanged. The check
assembles its release as a separate library with an ah_motion_ symbol
prefix. It also builds the provider for Wasm. The scratch Cargo tree
loads its published adapter in place of exact-motion. The reference
tree uses the original Rust crate. For the gated canvas case a distinct
package build script enables exact_layout_motion. The ignored handset
test still requires a device. A separate host case executes its
virtualized quiet band assertion on the same fixture.

Run `./motion/check.sh` from the crate for the Rust capture, three-arm
comparison, Wasm, native generation, paired bypasses, directed changes
and verification of the archived mutation reports. The native generator
changes counts, UTF-8 strings, signed float words, repeated indices,
slot lists, disabled bytes, truncations and trailing bytes. It compares
the normalized Rust and K projections including all key bytes.
`./motion/check.sh audit` also seeds fresh mechanical edits and executes
all exported tests including the complete captured differential on Wasm.
`./motion/check.sh bench` prints nanoseconds in Rust then K order for
5,000 decodes of the same 64-slot frame per sample, including creation
of the typed results on both sides.

The four implementation files contain 274 K lines. Local scaffolding
includes 217 adapter Rust lines, 252 other Rust lines, 271 Python lines,
228 replay K lines and ten shell lines. These counts exclude shared
drivers, vendored code and generated bindings.
