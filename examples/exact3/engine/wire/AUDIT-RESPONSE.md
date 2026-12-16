# Audit response for engine/wire

## Round 3

The independent Linux x86-64 run at aa4e82d684 passed all 11 integration
tests, including the explorer. This closes F6. The four wire rows now
record rung 3. K owns both build products and the committed schema as
described in README.md. The earlier limitations below are historical.

### F-R3-1 and W1

The K cap already matched Rust. The old test input used preset budgets,
which masked the last nonsaturating multiplication. The Rust collector
and native comparison now also set max_alloc_bytes to usize::MAX. Both
cross the last three relevant remaining counts (2^58 minus two, minus
one and exactly 2^58) with four allocation sizes. At 2^58 minus one the
limit is 2^64 minus 64. The exact size fits and the next byte fails.
At 2^58 the maximum size fits. oracle/mutations.txt requires the change
from <= to < to fail the K replay. The fault passed 21/21 tests with
the old vectors. With the new vectors test_wire_seed fails.

### F-R3-2 and G2

The old host exited 1 on a 22,600-byte input the Rust build accepted.
oracle/generate.c now reads all bytes, lends input-sized event, string
and sort buffers to wire_generate_with and grows output with saturation.
oracle/host.py compares both pinned outputs across the old 16 KiB limit
and checks the Rust page bytes on the audit input and a 3,000-field
message. The latter produces 341,699 bytes, above the former output cap.

oracle/tables.py records page and Rust source bytes for versions 32767,
32768, 65535 and 65536. The K replay now detects a 15-bit mask without
the million-input comparison. oracle/generator.txt includes this fault.
The fault passed 70/70 tests with the old vectors. With the new vectors
the page and Rust source tests fail for both 32768 and 65535.
G1, G3, G4 and W5 were already rejected by the audit. The budget and
generator samples were repeated because their vectors changed.

The shared reach test derives the entry set from adapter calls. It checks
each of the seven bindings twice, first skipping the call, then calling
K and discarding its return value. The successful baseline also runs
against the original Rust crate.

## Earlier round at 95645d51d

### F6. Linking the dependent

The reference and adapter have the same Cargo package name, version
and relative path. Their build scripts do different work. Sharing a
target directory lets Cargo reuse the reference script and omit the
native link directives needed by the adapter.

I reproduced both undefined symbols in a Linux x86-64 cross-build.
I built the reference first, kept the adapter build script timestamp
no newer than its reference counterpart, then linked the explorer test
against that shared target. Cargo's saved build script output contained
only the actor table change trigger. The adapter rlib lacked wire.o.
The exact timestamp history of the review machine is unknown.

run.py now puts the reference in cargo-reference and integrate.sh
uses cargo-adapter. With the same source tree and timestamps, switching
the target directory restored the static kwire link directive and
wire.o in the rlib. The four Linux test binaries linked with Rust 1.100.1
and Zig 0.16.0 targeting x86_64-unknown-linux-gnu. The explorer artifact
was an x86-64 ELF executable. I ran the integration tests on macOS arm64.
I did not execute the cross-built tests on Linux. All four coverage rows
stayed at rung 2 until the round 3 native Linux confirmation.

### F9. Counter publication and truncated UTF-8

The original 21 runtime tests passed with the allocation counter replaced
by the item counter. Each Rust trace now runs through both wire_charge
and the public wire_step ABI. The new trace keeps three items while
charging 262,143 bytes, refusing two more, consuming the final byte as
a string and refusing one more. It compares the returned counters after
each call. The mandatory mutation swaps counters[1] to t.items.

The generator mutation changing base_validate's inequality to a strict
greater-than also passed all 34 earlier tests. A truncated scalar returns
its starting offset, below the input length. A new test ends a comment
with a lone lead byte and then with a complete scalar. Both the dropped
validation and greater-than versions failed one or more tests.
The counter swap failed three. All 32 mandatory wire mutations were refused.

### F3 and F4. Wire schema, generator and runtime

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

At the earlier revision build.rs was partial at rung 2. The local
reader did not cover all TOML constructs. The current generator uses
the snapshot 007 TOML reader and compares both files directly with Rust. Generated K reserves id zero for the envelope and assumes unique
ids, nonempty message fields and a version-first envelope. In addition
to the pinned runtime, the wide build compiles the generated K schema
with id 9 and encodes and decodes twelve fields. A dedicated mutation
restores the old nine-field limit. The other alternate tables compare
JS generation and refusals. At a4758abd the base TOML reader had only
an interface description.

### F8 and F9. Replay and boundaries

actor_v2.rs is replayed. The original tests run under the adapter along
with budget tests and exact-data-actor-api. Encoding tests now require
text and payload caps, valid message ids and width checks including u32.
Decoding tests cover id zero and byte budget. Additional tests cover
depth underflow, all four enum counts, invalid UTF-8, short scratch and
exact schema bytes. The previous ASCII-only guard was replaced by UTF-8
validation. A lone 0x80 is refused. The schema snapshot detects a changed
count even when JS is unmodified.

### F2, F5 and F6. Reproduction

The shared driver takes the deployed pin from K_PIN or LASER_PIN,
forces Rust 1.100.1 and verifies rustc -V. Evidence
records the actual compiler version and the Laser binary SHA-256 as
well as pins. It uses the supplied tools, RUST_TREE, output directories
and Cargo cache. Offline builds require the pinned dependencies in that
cache. No script selects a lane or a private registry. The driver uses
portable copies, a native C generator harness and Python resource usage.
Without wasm-ld both targets still undergo Lean verification and the
evidence records the skipped Wasm execution. These reruns used Darwin.

## Mutation replay

The mandatory checks replay the committed vectors in a native development
build, stopping each mutant on its first failing test. A survivor goes
through laser test. The unchanged input must pass first. The independent
sample in oracle/km-summary.tsv records compiler pins by file. Historical
samples retain their original pins and are separate from current checks.

To sweep a changed file, run the shared engine/wire/oracle/sweep.py with
Python 3 from the crate directory, passing the affected filenames. It
uses kmutate with seed 1, at most 40 faults and two jobs. The fast stage
runs the joined native development tests. Survivors run all three test
arms. New samples include a digest in oracle/km-cache.json covering the
compiler pin, sources, tests, vectors, vendored K and replay scripts.
The check verifies these digests. mutation-survivors.tsv gives the
reason for each equivalent edit.
