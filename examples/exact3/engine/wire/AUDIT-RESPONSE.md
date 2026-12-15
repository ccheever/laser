# Audit response for engine/wire

## F3 and F4. Wire schema, generator and runtime

Before changing the generator, the old code failed all eleven altered
tables. The collector runs the original build.rs in a private directory.
The committed tests compare every emitted ES module byte or require a
refusal when Rust panics on an unsupported field type. They cover Zed,
an extra enum, a misleading comment, digit separators, id 10, reordered
sections, single quotes, u128, bogus, tiny and eleven members. Nine more
cases cover radix and signed casts, dotted and inline keys, quoted keys,
Unicode escapes, a wide message, a type suffix and distracting metadata.
Together with the original table these make 21 generator vectors.

K projects keys by path, orders declarations, handles multi-digit ids
and emits schema.lsrk and wire.mjs. Both are committed, together with
actor_v2.toml. Native generation compares both outputs before runtime
compilation. The committed schema supplies typed declarations, field
kinds and enum bounds. The runtime validates a frame before publishing
fields in a second pass without the former nine-field arrays. Integration
derives the ABI from K declarations. Rust build.rs is confined to the
reference. Bun exercises the generated ES module.

build.rs remains partial at rung 2. The reader covers the actor syntax
tested here. It cannot guarantee parity on every TOML document accepted
by Rust. Multiline literal strings, escaped delimiters in names, arbitrary
non-identifier keys and duplicate enum member names can still change the
result. Generated K reserves id zero for the envelope and assumes unique
ids, nonempty message fields and a version-first envelope. In addition
to the pinned runtime, the wide build compiles the generated K schema
with id 9 and encodes and decodes twelve fields. A dedicated mutation
restores the old nine-field limit. The other alternate tables compare
JS generation and refusals. Base TOML at the merged
revision has an interface description but no implementation.

## F8 and F9. Replay and boundaries

actor_v2.rs is replayed. The original tests run under the adapter along
with budget tests and exact-data-actor-api. Encoding tests now require
text and payload caps, valid message ids and width checks including u32.
Decoding tests cover id zero and byte budget. Additional tests cover
depth underflow, all four enum counts, invalid UTF-8, short scratch and
exact schema bytes. The previous ASCII-only guard was replaced by UTF-8
validation. A lone 0x80 is refused. The schema snapshot detects a changed
count even when JS is unmodified.

## F2, F5 and F6. Reproduction

The shared driver forces Rust 1.100.1 and verifies rustc -V. Evidence
records the actual compiler version and the Laser binary SHA-256 as
well as pins. It uses the supplied tools, RUST_TREE, output directories
and Cargo cache. Offline builds require the pinned dependencies in that
cache. No script selects a lane or a private registry. The driver uses
portable copies, a native C generator harness and Python resource usage.
Without wasm-ld both targets still undergo Lean verification and the
evidence records the skipped Wasm execution. These reruns used Darwin.
Linux execution has not been independently verified here.

## Mutation replay

Run engine/wire/oracle/sweep.py with Python 3 from this directory.
It invokes kmutate on each local implementation file, including generated
K, with seed 1 and up to 40 faults per file. Its command joins sources
from the temporary copy and calls every test export in the Lean-checked
native development build. The samples exclude vendored dependencies
and standalone test files. The regular check runs the curated mutations
under all three laser test arms. The sweep is a sample, not a proof of
exhaustive branch coverage.

oracle/km-summary.tsv counts sampled faults after targeted replays
of survivors. A nonzero exit includes compiler and runtime refusals.
mutation-survivors.tsv explains equivalent cases. See evidence.json
for the full check's distinct counts.
