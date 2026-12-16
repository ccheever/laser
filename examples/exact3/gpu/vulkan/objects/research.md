# Objects experiment

## Resource keys

Measure 500,000 streaming updates of 32 u64 words, starting with the
same seeded words and carrying forward the previous digest. Compare the
median elapsed nanoseconds of seven alternating pairs after a warmup.
Require the same digest. Include the generated K boundary and process peak
RSS. Both paths reuse 264 bytes of word storage without heap growth.
This is a baseline only. It cannot establish integrated map performance.

The stock Linux library ran 104 tests with 11 ignored. The differential
fixture also extracts the unmodified private FxHasher, Feedback, mip_size,
evict and heap selection bodies into a disposable workspace. It compares
the entire word loan, including input fields, and checks bypasses.

[Raw pairs](oracle/keys.csv) gave 22.99 ms Rust and 22.87 ms K, 12 MiB
process high water on both. The paired differences change sign. RSS includes
launch overhead. There is no speed or allocation advantage established.

## Render passes

The Rust fixture gives the unmodified Context::render_pass two recording
dispatchers and inspects the borrowed ash records while live. The 30 loans
include differing profile and extension availability. A first mutation
survived subtraction of the resolve count from the required capacity.
A two-reference loan with room for one now rejects it. All 40 seeds failed.
The injected call and ownership of the returned native handle are separate.

## Memory requests

The reference buffer, image and transient constructors run on a recording
device. The fixture replaces the allocator boundary and handle destruction
with observation, including the actual Rust field and local variable drop
order. It compares all four words of every dispatch on 28 cases. The
first sweep missed acceptance at the largest u32 descriptor coordinates
and overwriting a live handle. Added width and occupancy controls. The
suballocation algorithm, host mappings and Vulkan loader remain external.

## Runtime overlay

The test-only shim bypasses hash updates, mip dimensions, Feedback::read,
eviction decisions and lazy memory selection at runtime. The unmodified
crate ran 166 passing cases, 11 ignored and the same single failure on
both sides. The ASTC test reported ERROR_LAYER_NOT_PRESENT at
tests/astc_zero_init.rs:83. The transient heap test reached K. Of the real
dependent's cases 34 passed and 13 were ignored on both sides, with no
observed object call. The unmodified corpus build failed at
tests/support/bake_corpus.rs:37 with “provide the pinned validator with
EXACT_SPIRV_VAL”. All three gaps prevent rung 3. Earlier staging failures
came from mixed stdout and stderr and from applying a workspace-only
wrapper to a dependency outside that workspace. Separate the streams and
pass the generated crate when compiling Vulkan in either graph.

## Table and cache ownership

The K table allocates nodes, reserves dependency edges before publishing,
keeps them across uncertain submission and lets the queue drain only
completed holdings. The Rust lookup fixture puts the actual Resources::get
over integer payloads for all ten namespaces. Private K tests cover
generation refusal, capacity restoration and two pipelines sharing a
layout. The latter caught an early-release mutation. Full frame table
commit also needs device changes and the queue owner's publication gate.

The cache uses ordered rows and compact variable-length key blocks in
arenas. Removing the block also removes its view references. This trades
the Rust reverse map for a scan on retirement. The Rust Cache and Passes
run unchanged with a recording encoder. Six histories compare per-operation
counts and framebuffer identities, including the two-view and over-bound
patterns of repair_tests, duplicate raw views, aborted hits and resolves.
These are projected cache histories. Pixel readback, loss and fixture shader
validation remain unobserved. One mutated rollback loop timed out after
120 seconds when it continued popping an empty arena. A counted rollback
replaced it. The two equivalent compaction mutations are in the TSV.

## Texture and sampler descriptors

The original constructors capture ash image, subresource and sampler fields
at the context boundary. K consumes the lead's wire conversions and profile
clamp. Compare extent, presentation usage, sampled versus attachment alias,
explicit mip views, array semantics, anisotropy bits and filtering. The
sampler input is an admitted u8, so widening through f64 is exact.

## Pipeline completions

K deals unique tickets to the shared prepared-job arena and records each
reply once. Replay in reverse arrival order, then compare the staged
pipeline handles, aggregate counters, earliest failure and sticky device
loss with the original stage_made. The 70 batches include a missing result,
a later device loss, timeout, empty batches and the test probe beyond eight.
The fixture lends already compiled handles. This leaves real pipeline records,
module lookup and worker invocation outside the measured path.
