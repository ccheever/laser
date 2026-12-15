# Game audio port observations

## Reverse PCM

The inline reverse test supplies the six frames and both windows. The Rust
harness adds a deterministic LCG, capacities including zero, odd inputs,
overlong and empty reads, clear and reuse. Six traces matched on three
native arms and wasm32. Four independent changes failed with wrong answers.
Lean certified the module with 15 of 53 check sites approved. Bounds and
nonlinear arithmetic still carry checks. The two host buffers are sized by K.
The adapter allocates and drops them, so storage ownership remains partial.

The [raw pairs](oracle/paired.txt) time both release builds with 2,000
pushes of 1,024 frames and reads of 768 per sample, alternating first arm.
Both have 8,192 live ring payload bytes and 6,144 temporary result bytes,
excluding allocator overhead. The K bridge zeroes the output before use.
The range of the nine observations does not establish integrated parity.
The machine is shared and these are payload calculations, not RSS readings.

Build joins follow LLP 0040.001. The compiler's standalone imports do not
pass record parameters. Rustc must run inside game to select 1.100.1.
On Linux Clang 21 looks for wasm-ld-21. The driver links the existing
toolchain linker under that name in scratch.

## Commands, measurements and resonators

The overlay runs the original tests, including the full division grid, with
generated bindings compiled in an independent rlib. K operates on paired
u64 limbs, script-sized command rows, ordered places and the undo prefix.
The current host still lends allocations and translates public Rust values.
Math's shader expander consumes the pinned core sampling definitions. No
Rust track implementation is called by the generated K. Vendor copies are
unchanged from the local data, math and core directories. In particular, the
frozen core type file is not a second independently maintained schema.
Modal coefficients are transcribed from modal.rs. The host still exposes the
const preset slices and formats expectation text. The ledger's Rust view is
a mirror required by the borrowed slice API. K computes insertion position,
retention, projection and overflow. Storage and mirror costs remain.

## Wire and sound banks

A shared read/write cursor keeps the first error. For the wire codec the
adapter lends input and scratch rows, then publishes the decoded prefix.
The Rust tests for all three track forms and batch capacity reuse passed.
The bank keeps encoded prefix spans distinct from parameters. This matters
when a decoded default was explicitly present. The mixer can borrow the
same little-endian PCM without constructing Arc sample arrays. Repeated
enlargement on decode is still delegated to the bridge.

## Full mixer

With K rendering the fixed stream, the first integrated run failed three tests.
The digest test printed 0x981e8a7e18808470 and the heard digest printed
0x6b3b5a18f153da38. The seeded clock failure said “after the refusals the
mixer refused: a render continues from tick 335546, not 2..10”. K now applies
that fault on the earlier size refusal as well as allocation failure.

Channel comparison localized the initial difference to the attack-to-sustain
decay. See the lane BLOCKERS.md for a five-line reproduction of the binary32
constant problem. Using typed local lets left 1,315 and 59,536 differing
channels, digests 0xcdcbef563be80730 and 0x9900ac41f3ce6df1. My positive
polyBLEP branch had one extra x term. Correcting it made both streams
bit-identical (192,000 channel samples each), with 130 audio and 4 music
tests passing. Check endpoints, memory, reads and allocation refusal matter
separately from those hashes.

K maintains sorted slots in a dense prefix. Replacement moves whole slots,
including filter memory, and retiring several voices can copy a large
suffix. This differs in cost from Rust's free list. Coefficients are
recomputed once per segment rather than held in an Arc. The adapter
translates command words, lends growable storage and materializes Rendered.
K returns allocation requests before advancing the clock. Limits and work
tests pass on the original global allocators. Explicit storage duplication
and additional limits from u32 slice lengths remain experimental costs.

The observing test build recorded two differences after the assertion suite
already passed. In heard.txt line 268 filter reads were 122 vs Rust 121,
and work.txt line 8 had 132 vs 130. The original constructor stops at
the first filtered sound **by ID**. Searching insertion order produced
the same audio but different work. Count through the lowest filtered ID.
All six traces now compare byte for byte. The observer is separate from
the Cargo run and checks progress, refusal, order and output digests.

## Storage, dependencies and the second audit

After merging port/exact3 at 4c2a6677 I recopied data text and digest,
and copied snapshot 002 text for UTF-8 validation and search. As in
game/data the join takes the prefix before the unrelated case data.
The pinned shader expansion is committed as sampling.lsrk. This is
the stand-in for core's missing sampling module, generated by the
vendored game/math expander from the pinned sampling tokens. It owns
fractional track interpolation and needs no Rust at build time. Core
only published lz and sections on this merge. The audio overlay uses
core to access a real world, admit poses and request cue publication.
The runtime serializer, fixed decimal places and failure messages are
now K. Snapshot 002 number supplies shortest float formatting.

The observer now includes decode, banks, poses and commands. It sees
114 case names, including the seven cases without a mixer. No Rust
tests are edited. The separate Cargo run exercises the allocation
tests without the observer. The native test source and K vector source
are distinct. The long histories exceed the Pilot step budget. Only
bounded fixtures are replayed on all three builds. The native trace
comparison supplements them. The first full Wasm replay ran out of
stack. See BLOCKERS.md for the failing frame and explicit link size.
