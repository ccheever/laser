# Android gestures and layout

The interface in [the crate README](../README.md) is the intended
session boundary. The release in this directory exposes individual
operations of that boundary. The Rust adapter retains the public signatures, supplies storage and
translates borrowed snapshot rows and motion provider values.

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
release. The K commit store keeps all nine payload variants. A reorder
commit includes four string ranges and a presence bit for the optional
key. Detach drops commits for the retired node and a drain releases
the surviving payloads once in delivery order.

The registration controller requests the four initial engine values
and preserves any value that already exists. The frame controller
chooses advance, transition, observation and frame calls in response
to the provider's last result. K selects the deadline fallback, scroll
axes, valid screen-reader command and output fields for lifted rows,
sibling offsets and autoscroll hints.

The session lends a K node set and style directory to the gesture
writer. K merges the previous nodes and new IDs in unsigned order.
A whole frame recreates membership from every nonempty spec. A
patch applies all spec changes in arrival order, then removes explicit
tombstones and deleted nodes. An empty spec evicts the style even if
a later update restores the node in the same patch. The four-section
writer requests rows in wire order and patches the style count after
emitting only the changed rows.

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
A second comparison drives the original writer and the replacement
through the same sequence of whole frames and patches. Every turn
compares encoded bytes, live IDs and cached style keys.
`./motion/check.sh audit` also seeds fresh mechanical edits and executes
all exported tests including the complete captured differential on Wasm.
`./motion/check.sh bench` prints nanoseconds in Rust then K order for
5,000 decodes of the same 64-slot frame per sample, including creation
of the typed results on both sides.

Six implementation files contain 393 K lines. The adapter uses
640 Rust lines in oracle/adapter and 30 in oracle/sample.rs. Other
test and comparison code uses 501 Rust lines. Assembly uses 367 Python
lines. The replay uses 351 K lines and the launcher uses ten shell
lines. The adapter also uses 84 Rust lines for the common node and row
loans. The counts exclude other shared drivers, vendored code and
generated bindings.
