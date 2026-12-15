# Canvas painter port study

## Scope and build

The port covers the nine source files of exact-canvas-painter. Seven
unchanged Rust test and fixture files drive the K library. The dependent
is exact-canvas-painter-dash. Its Rust unit remains external, as it would
for any caller implementing Unit. The K test doubles cover the adapters
used by the parent crate. This is an experimental native integration.
The shipping tree is unchanged.

The K-only build works with no Rust tree or lane variables. Floating
fields in canvas_Matrix, gp_P and gp_T and record arguments to the
geometry routines still require a fixed join. The current native imports
allow integer-only public records and scalar or slice calls. The file
list in oracle/vectors.py defines the join. Builds set -ffp-contract=off.
The final engine has 1,433 Lean-certified sites and 972 residual checks.
The smaller solid entry has six of each. Those counts include the joined
dependencies. Residual checks remain enabled.

## Ownership, dependencies and costs

K validates framing, enums, numeric ranges and source text, then issues
commands in one transaction for every callback. A word loan holds the
allocation cursor, references, checkpoints, saves, clips, both paths,
versions of gradients and patterns, decoded source handles, paint state
and work counts. K requests a larger loan when a complete block will not
fit. The adapter grows it and retains any pending dash reply across
retries. A failed callback restores the generation before publication.
The compacting collector follows reference bitmaps, relocates roots and
drops transient commands after export. One retained handle is released
when its last K state disappears. A successful list owns its own handles.

The Rust boundary reconstructs GPU painter types, deduplicates Arc paths
and snapshots within one returned list, and dispatches trait objects.
It lends decoded immutable pixels to K samplers. Counters in private Rust
tests read K's work fields, including verb visits during materialization.
The tests can force low credit by writing their retained field. The
adapter imports this field only in test builds. Rust formats a quoted
source with Debug and supplies the canvas opcode name. K selects each
error and assembles Display text. Static reasons are interned at runtime.

Vendor copies use the shared canvas list, matrix and opcode definitions
from 4c2a6677,
base snapshot 002 text validation, game/turn and the GPU painter. During
the port, local stroke expansion and blur estimation filled two missing
dependencies. After merging 4c2a6677 the adapters in strokes.lsrk and
paint.lsrk call the shared gp_expand, gp_kernel, gp_grow and gp_extent.
The remaining K adapters expose pooled runs and line bounds directly,
avoiding a pack to a second path format. No Rust geometry kernel is
used for translation.

Local helpers include a persistent word allocator, graph collection,
decimal diagnostics, signed floor division for clear spans and stable
merge of interleaved stop triples. Base 002 order needs contiguous keys
and a mutable u32 permutation. K cannot view an Arena as a slice, and
the graph is a single u64 loan. The local merge sorts triples in that
loan, preserves duplicate order and normalizes signed zero. Unsorted
snapshots use three extra words per stop temporarily. Gradient samples
use game_turn for angles, binary64 residuals for f32 fused operations
and a scaled circle root. The overflow path takes a binary64 square root
of the sum of squares of promoted f32 values. Differences from the host
hypot, fused operations or sin_cos remain possible on untested values.

The collector walks the graph even when a callback did little work.
Key lookups scan linked versions, and pruning many distinct keys can be
quadratic. Storage retains its high water mark until drop. Header copying,
temporary arenas, path export and reference counts are unmeasured costs.
K shares geometry across callbacks internally. The Rust representation
can have different Arc addresses across separately published lists.
Trusted caller loans, handles and dash packets are assumed consistent.
The ABI tests cover the u32 ceiling, inconsistent pixel counts and
storage growth arithmetic. They use scalar lengths and constrained loans
instead of exhausting host memory. A trap discards the job with unknown charge.

## Reproduction and differential results

See evidence.json for pins, commands, exit statuses and counts. The
release vector harness links the original crate. Its first run failed
with “requires panic strategy abort” until the standalone Rust program
matched the workspace profile. The 34 solid cases exercise byte
boundaries and seeded inputs over all composite operators. The scenes
harness adds image sampling, revision rollback, gradient kinds, clear,
strokes and blur.

The unmodified stock and integrated Cargo suites each passed 45 unit,
four hostile, two blend and 32 dependent tests. In separate copies an
observation pass inserts probes around the public entries without changing
the tests. The streams in oracle/callbacks.gz cover 76,747 callbacks
including 4,940 refusals and 6,923 image submissions. They contain input
bytes, retained credit on entry, image metadata and pixel hashes, errors,
command counts and a rolling signature over ordered paths, fill rules,
operators, clip transforms, sigma, solids and eight samples per shader.
Stock and K streams matched byte for byte.

The first trace comparison had 508 different callback signatures despite
green integration tests. The reduced oracle/f32.lsrk reported Pilot true
and both native arms false. Named f32 constants emitted unsuffixed C
literals. Explicit f32 complements in interpolation restored intermediate
rounding. Four invalid texture maps still produced a different quiet NaN
sign. Encoding the pinned invalid result as raw bits fixed those samples.

The 429 three-arm tests cover 305 compact sessions (382 callbacks),
34 solid vectors, 33 boundary groups and 57 private checks. Session selection excludes the large hostile
streams, unit exchanges and multi-list callbacks, and samples repeated
opcode failures. The full streams run on native. Hashes can collide and
the shader probes constrain only their coordinates. The integration and
these comparisons do not establish universal equivalence.

The additional oracle/limits.gz probes compare four constructor cases,
malformed inputs and 13 operation sequences at each remaining allowance
from zero through 48, with a second callback after each attempt. This
gives 1,293 callback attempts, including 1,070 successful results with
remaining point and blur budgets. Native probes compare formatted errors,
retention and dash counts too. All 33 generated groups run on all three
K arms. The private checks also cover loan retry, invalid UTF-8,
snapshot reuse and removal, dash charging and short diagnostic buffers.
Mutations in oracle/check.py and oracle/mutations.tsv require actual
failing K tests. A compile error alone fails the harness. A framing
mutant triggers checked overflow. No exhaustive mutation claim is made.

## Audit changes

The complete check ran from a git archive of 18c071632 on Linux x86-64
with K 378c10b8 and Rust 1.100.1. Hashes for all 148 files in the
archived crate directory were identical before and after the run.
The K-only build passed in this archive with RUST_TREE, R, LANE_ROOT
and KPORT unset. macOS arm64 was unavailable. The quiet NaN convention
and host math functions are possible sources of differences there.

Two circle corners were evaluated in binary64 by native C. For a round
dot of width 0.6 centered at (1, 1), both coordinates of the second arc
centre must have bits 1065353215. The K code now rounds the far side
before subtracting the radius. A second Rust scene uses a 0.12 stroke to
exercise rounding in gp_expand. The GPU painter copies include its fixes
to stroke and both raster sites. Tests exercise gp_ramp and gp_events
directly because the translator produces commands for a separate renderer.
The joined canvas modules match their imported snapshot. The frozen
canvas and GPU type files match the merged branch.

The adapter now checks packet lengths, storage growth, image indexes
and public Centreline lengths before forming an ABI slice. The private
missing-gradient query returns a K sentinel that the binding converts
back to the Rust indexing panic. The boundary probe checks this on both
trees. It also duplicates an empty centreline with usize::MAX credit.
The K copy operation now separates failure from the returned allowance.
A first archive failed Rust compilation with E0502. Checking the image
handle in an argument closure borrowed the context also lent to K.
Converting the handle before taking the mutable loan fixes the conflict.
K handles the fieldless Exhausted conversion. Opcode names and Debug
string quoting still use the host's dependency and formatting APIs.

The added Rust cases include lists with multiple errors, rollback after
failed draws and cache invalidation. The tests in oracle/edges.lsrk cover
small allocation loans, callback replies, exact scalar and shader edges,
failure ordering and the internal graph. The diagnostics table checks
message bytes independently of the status probes.

## Fault seeding

The first pass used kmutate with seed 1 and 40 edits per local K
implementation file. It tested a fresh copy for every edit. The native
command joins the K from that copy, replays the committed vectors and
runs the private probes. The first two files used the K-only driver.
Later copies moved test dispatch into a C main to reduce compilation
time. The comparison and all engine work still run in K.

The 14 first passes rejected 510 out of 560 faults with zero timeouts.
The test set grew during the runs. The initial survivors and their
resolution are in oracle/faults.tsv. Reapplying those 50 edits with
the added tests rejected 42. Capacity tests target the corresponding
expressions in cp_capacity_for after its extraction. The other eight
edits preserve results as described in mutation-survivors.tsv. Two
of those may scan extra empty rows. This comparison observes results
and point charges, and does not check performance equivalence. The
native mutation command treats a compiler refusal or checked trap as
a rejection. The separate fixed mutation suite requires test failures.
After the capacity helper and marker conversion changed, another 40
edits per file on the final K rejected 40 for dashes and 38 for store.
Only the two documented equality edits in store survived. There were no
timeouts in either repeat.

## Timing and memory

The named workload is solid source-over conversion. Each batch sweeps
all 65,536 byte channel and global alpha pairs, with a common checksum.
Rust uses the original private solid body extracted verbatim at build
time. K includes the native binding call. The shared host ran one warmup
and nine paired optimized batches with alternating order and a second
Rust sweep as noise control. The medians in oracle/bench.csv are
2,883,512 ns for Rust, 4,897,679 ns for K and 2,304,893 ns for control.
Paired K/Rust ratios range from 0.368 to 2.180 with median 0.941.
Control/Rust ranges from 0.361 to 2.341. Every checksum agreed. The
control spread and concurrent builds make speed comparisons unreliable.
Each loop uses a 16-byte output array and a scalar mode with zero heap
allocation by construction. This loop count excludes stack spills and
surrounding runtime costs. Running GNU time with format %M on the built
bench executable three more times measured 2,308, 2,340 and 2,340 KiB of
peak RSS for the combined process. Those readings include both engines
and the harness. They do not isolate either engine's footprint or measure
end-to-end callbacks.
This microbenchmark provides no basis for replacing shipping Rust.

## Compiler and Wasm

The native builds use the pinned compiler. A local depth binding before
arena indexing resolved a Lean loop cutpoint failure. The subtraction of
held credit needs the wrapping spelling inside its guard. Temporary
mutable subranges are unavailable through take, so the growth test
copies a 300-word header into a second loan. See the lane BLOCKERS.md
for the compiler outputs and reproducers.

Node passed all 34 solid cases using the installed Rust lld exposed as
wasm-ld-21 in scratch. The full build fails in clang with “unknown type
name 'LaserArena'”. oracle/arena.lsrk isolates it. Scratch slices alone
cannot replace the shared painter's Arena signatures without forking
the dependency. The full engine remains native-only.
