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
