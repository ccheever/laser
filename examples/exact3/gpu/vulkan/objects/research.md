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
The overlay feeds the resulting descriptors to the requested ash function
after K issues the injection and creation requests. Typed pointers remain
valid through the call. The existing Owned constructor adopts the result.

## Memory requests

The reference buffer, image and transient constructors run on a recording
device. The fixture replaces the allocator boundary and handle destruction
with observation, including the actual Rust field and local variable drop
order. It compares all four words of every dispatch on 28 cases. The
first sweep missed acceptance at the largest u32 descriptor coordinates
and overwriting a live handle. Added width and occupancy controls. The
suballocation algorithm, host mappings and Vulkan loader remain external.

## Runtime overlay

The overlay replaces hash updates, mip dimensions, Feedback::read, eviction,
lazy memory selection, transient image construction and Drop, layout probing
and render pass creation. The controls compile the same fragments beside
stock bodies with recording dispatch. Each entry must reach the generated
binding and its result must change when the binding result is perturbed.
The two negative controls skip the call or discard its answer and return
the stock value. Each runs in a separate process.

The generated comparison runs a million inputs per path. Native effects
include injected errors, device errors, rollback order and refusal text.
The driver calls are recorded. The inputs satisfy the Vulkan preflight
contract, including one resolve slot per color whenever resolves are used.
The generic eviction fixture still tests a single ordered removal sequence.
The live adapter also replaces Cache. K keeps the full key and use records
and returns native ownership positions for insertion, adoption and release.
The scratch overlay changes two preflight readers to borrow minimums from
either staged preflight maps or the ordered K result. It leaves the
reference tree and all suite assertions unchanged.

The unmodified crate and the overlay each passed 166 cases, ignored 11
and had the same single failure. The ASTC test reported ERROR_LAYER_NOT_PRESENT at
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

The installed resource map passes namespace and index words to K.
K searches staged before live, chooses replacement or insertion, publishes
staged slots and transfers the last slot on removal. Tests compare the same
Rust Resources::get expression, including a staged key shadowing a live
one. The host retains typed Object payloads in the returned positions.
Each queue owns an isolated generation. The overlay does not exercise
cross-generation recovery.

The cache comparison includes the original Passes::begin on a recording
encoder, the installed adapter on the same inputs and separate checks for
lookup, insert, commit, eviction, retirement and counts. A mutation changed
the first matching framebuffer retirement into a last match. A two-user
test now checks exact removal order. Other tests distinguish an empty
loan at its exact capacity, an accepted encoder reuse and a commit with
both live and new holdings. Reconstructing the K rows per ABI call costs
copies and repeated searches. No cache throughput gain is claimed.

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
worker invocation and shader verification outside the measured path.

The shared turn table now gates the second completion on the first and
keeps the dealt fault. A failed reservation rolls back both arenas. A
missing reply can contain stale result bits. Its guard test supplies a
stale device loss and checks that only the panic is observed. Batch loss
includes timeout, while the context loss bit tracks native device loss.
The context fixture runs the original observe method and Error::lost.

## Module retention and lookup

The K registry imports GvShaderEntry and retains verified modules in typed
arenas. A failed copy restores all lengths. Lookup compares stage and exact
byte name in reflection order. The oracle uses the search in Prepared::new
before its preflight assertion. The 36 replay cases and seeded million
compare lookup hits and misses. A miss is an absent search result. It
does not exercise the preflight assertion. Two surviving mutations exposed
gaps at the first failed copy and at an unpublished registry row. Added
tests for both. The trim tests also check scratch state and bounded storage.

GvShaderEntry now indexes a GvReflectionView directory. Each module
carries a GvEntryView. A registration failure restores all five arenas.
Pipeline minimums use the largest nonzero reflected size at each group
and binding in sorted order. The prefix for earlier pipelines is immutable.
A failed read must take priority over a full destination. This required
a test for both conditions on the same row. The original preflight
minimums function supplies the reference values for both pipeline types.

## Passes and bindings

The 72 assembly cases call the original PassKey and Passes methods.
They compare raw attachments in creation order, partial resolves,
unused references, the depth slot, view identities and the clear prefix.
The 40 binding cases inspect layout support, per-type pool counts and
the writes observed at update_descriptor_sets, together with the group's
buffer and texture access records. They exercise all 13 binding kinds.
No native allocation occurs in these fixtures. On the first pass sweep
the short loans were too short to detect a one-word change in the minimum
header. Adding exact lengths separated capacity refusal from a trap.

## Native lifetime

The original create macro, layout and set methods, render pass method,
Owned constructor and Drop run against a recording device. The device
answers before Rust drops the owner. The 28 cases compare injection,
support queries, native failures, update ordering, handles and teardown.
K checks cancellation, stale completions and exhausted ticket space
separately. Context retention is a caller obligation. The synchronous
overlay drives layout, transient image and render pass requests.
Other general buffer and image operations still need a native
allocator token and a generation-aware dispatcher.

The installed transient path captures device identity, idle state and
the initial native loss flag in the loan. K chooses the injection point
and retains the original error kind, native bits or refusal byte span
through cleanup. An idle context remains a device owner obligation.
Shared pass bindings, format snapshots, view leases and encoder serials
have direct K state tests. The corresponding queue, preflight and display
callers still need to lend actual records for a live run.

## Graphics records

The with_record callback reads Rust's borrowed VkGraphicsPipelineCreateInfo
before any scratch is released. The 64 descriptors cover vertex
slots and rates, attribute formats, target lists, constant factors,
depth tests and writes, negative and rounded integer bias, sample masks,
render passes, dynamic rendering and feedback chains. Slope comparisons
use bits for both zeros, infinities, NaN payloads and signed subnormals.
The K record is a projection. Connecting the registry to live layouts
and worker execution requires the other owners. Two initial
mutations removed early size checks while later checks still rejected
small malformed inputs. Inputs near u64 overflow exercise both checks.

## Dependencies and friction

The group imports the published Vulkan schema and shared modules from
the parent. This avoids separate definitions of GvRequest, GvRetired,
GvObject, GvError, GvObjectEntry, GvTransientAllocation, GvPreparedJob
and GvPassCacheRow. Per-feature builds stage those imports unchanged and
take conversion and clamping functions from core. The combined build
takes one copy of each provider. No new vendor snapshot is needed here.
Device labels and low-level Vulkan bits cross as wire numbers. The local
hash update, ordered key store, reference counts and compact slot storage
replace Rust library operations. Grouping and sorting use bounded scans.
Texture and descriptor tests do not establish device admission.

The monolithic pass writer failed the Lean cutpoint check with four loops.
Extracting the resolve scan and clear suffix allowed certification with
residual checks. Mutating a pop loop also exposed a nonprogress case.
The counted form bounds rollback. See the lane blockers for diagnostics.
Lean counts include imported providers and some test drivers. Summing
across graphs would count providers more than once.

The [second run](oracle/keys-repeat.csv) after separating the hash module
gave medians of 40.33 ms Rust and 45.34 ms K. Both reached 10.5 MiB peak
RSS. Every pair yielded 4181407864735984971. This variable result on
the shared host reinforces the need for a coordinated timing run.
