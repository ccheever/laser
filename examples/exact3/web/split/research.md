# Split study

The first slice compares every loader byte, the absent vs empty library
distinction, and exact and short output limits. It uses unmodified private
Rust runtime source in an isolated harness. This is weaker than fixture
harvest through the crate. K owns validation, loader choice and emission.
The host lends storage. Scratch is invalid on refusal. Base snapshot 006
supplies UTF-8 checks. No language change is needed for this writer.

Benchmark rule set before measuring: alternate order on paired batches of
10,000 runtime assemblies. Include allocation and comparison against the
same expected bytes, measure elapsed ns and process peak RSS, and keep the
raw pairs. The host and allocator overlap, so RSS is a baseline only.

The runtime-only benchmark produced 14 pairs in baseline.json. Every K
batch was slower. K includes zeroing the output and rechecking UTF-8 on
conversion to String. Peak process RSS was 1,998,848 bytes. The host was
under heavy load and even the Rust batches differed by over 60 times.
This does not support a performance claim.

## Selector and common declarations

[observed] The pinned reference passed 16 data_split tests. The first
partial adapter passed 13 and failed routed_data_apps_share_authenticated_modules,
the_views_check_refuses_views_left_in_the_runtime and
shop_splits_into_authenticated_modules with "index.html has no boot that
opens the runtime". Rust boot vectors 85–87 all returned false on all
three K builds (109 passed). The writer omitted the closing parenthesis
of the first import. Keep the three regression vectors.

[observed] The current loader sample has 14 slower K batches and joint
peak RSS of 2,621,440 bytes. The preceding sample was from an earlier pin.
This is a writer baseline only. The larger algorithms operate on immutable
semantic facts supplied by Rust. Caller storage for the library is four
u32 words per interned name, one output buffer and two words per module
plus one end offset. Lean rejected the combined candidate walk. Separate
read-set, pruning and intersection helpers passed. Ordinary named spans
and the existing snapshot suffice. No additional language change proposed.

## Arm movement

[observed] All 16 data split tests passed after the import fix, and
again after replacing the route view mover. The 12 seeded arm cases
include both sides of 1,024 bytes, writes, reserved names, secondary
uses and dependencies shared with another arm. The traversal marks a
unique owner or shared status per statement in five words, reusing
queue slots. It never materializes the Rust matrix of reach sets.
Time for the whole adapted test process includes Oxc and unoptimized
Rust. No speed conclusion follows. Keep the Rust parser and diagnostic
path pending the dependency in NOTES.md.
