# Recording study

The original three exports replay 386 rows including four projections of
the source fixture from ffi/borrowed/tests.rs. The Rust extraction runs the
original functions in a test of the pinned crate. It observes words and
status, including the sign of zero. It does not show lazy iterator behavior.

[Raw viewport samples](oracle/viewport-samples.txt) record ten alternating
pairs after warmup. Each call consumes and returns six words. Both paths
use stack storage and no per-call heap allocation. Process high water
marks include startup. Code layout, boundary cost, load on the shared
host and the very small kernel preclude a performance conclusion. The
first bench build failed with E0463 for ash. Passing Cargo's actual rlib
directories to rustc resolved the transitive dependency search.

## Caches and draws

The scratch test imports the original pool implementations, Slots,
RenderState and draw methods. A sink captures the final Vulkan arguments.
Both modes are checked at occupancy zero through four, including drain
order and a second take. The pass tests compare all eight counters and
the entire ordered stream. They include both changes frames, two launch
frames, all eight invalid fixture configurations up to the rejected draw,
and dynamic constants, a sparse slot, large offsets and indexed indirect.

Five initial render mutations survived. A repeated group immediately
followed by a draw revealed the missing rebind observation. An invalid
tag after a pipeline tests the dispatch guard. The two remaining changes
only introduce redundant scans under the admitted layout invariant.

## Compute, classification and transfer

The original compute pass runs against a recording Accesses and the
original ffi/compute.rs methods against a raw call sink. The resulting
trace compares every storage dependency, flush, set and indirect
argument along with pass progress. The mocked driver returns null and
non-null partial failures. No shader runs in this comparison. The
resource loan includes the full group dependencies and the pass borrows
core's slots implementation. Table capacity failures discard the private
trace. The adapter materializes these rows before replay, so host allocation
and lookup costs remain unmeasured.

Both native-present lengths reach the streaming export. The oracle checks
all repeated calls natively and captures prefix and suffix boundaries for
replay. Replaying only the aggregate classification would miss an eager
iterator. The stock and overlay tests check the seeded overrun too.

Upload rows exercise seed 0x5ca1ab1e, touching and overlapping writes,
reservations on another chunk, invalid input, allocation refusal and
the two MiB split. A K test supplies 257 disjoint regions. The Rust oracle
uses the shipping run size with the test-only LongCopy injection removed.
A mutated empty-write check prompted a case with an out-of-range empty
span. The actual mapped staging bytes still belong to the access provider.

## Encoder and queue effects

The pool oracle now runs Context::begin with both modes, fresh and
recycled loans and an injected failure at each fallible call. The native
sink receives actual ash structures. The loader comparison observes
legacy, core and extension decisions and selected arguments. It cannot
establish pointer lifetime, struct padding or valid device objects.
An equivalent mutation exposed duplicate handling of the render path.
The implementation now shares the loader choice with copies.

Borrowed submission compares the original methods against synthetic
queue answers. Refusal bytes, unchanged serial, error precedence, empty
drain and a stalled oldest flight are observable. The queue retains its
own error text. K writes the retirement prefix and the host formats the
native Debug suffix. A surviving mutation required an exactly sized text loan.

## Destination retention and draw fixtures

The borrowed target oracle feeds the original method a view and drawer
sink. The view's Drop records the precise release point on failure and
after the holding vector drains. K keeps the image separate, emits the
barrier and draw, rejects stale tickets and consults the shared view
lease before release. Injecting stale completion data caught a mutation
that reused a successful draw's error word at retirement.

The original draw_states fixtures supply every launch width, a recovered
generation, both index paths and 82 invalid commands across eight option
combinations. The refusal oracle uses the expected strings in the fixtures,
translated to the admission group's reason codes. Its K preflight receives
the actual layouts, sizes and buffer bindings from each generated frame.
No setup shader text is evaluated and no raster output is inferred.

## Texture staging

For each compressed mip, the Rust recorder reserves one block buffer
and copies it into all layers. The K staging call uses vendored device
block geometry, clamps shifted dimensions and emits one region template
and a repeat count. Padded writes are deinterleaved row by row. Compare
every byte, offset and dimension against the original loops. Two boundary
mutations survive with identical results, recorded in mutation-survivors.tsv.
The comparison lends one word per byte. This measures behavior only.

## Pass scopes

The two clear fixtures exercise the bit pattern of the native clear
value as well as default viewport, scissor and store. Further cases
compare both rendering paths, depth-only passes, resolves, discard,
unique buffer scopes, dead bindings, repeated groups, sampled stage
unions and sorted read ranges. The inner draw differential runs separately.
The original pass has a mock RenderState in this comparison. The view
loan supplies the resolved mip size, native handle and texture index.
A single large function hit the Lean cutpoint failure. Splitting the
command traversal from setup and teardown retained the same state and
passed. Four surviving faults needed explicit checks of rejected inputs,
unused clear bits and the empty cursor state.

## Whole frame ordering

The original Recording::run loop executes in an oracle-only module.
The borrowed feature branches are enabled there. Inject a failure at
the original provider call and compare the entire prefix and failing
command, including the picture's command on a late reserve failure.
The mappings in frame.in supply tags and twelve-word command loans.
Readbacks are observed when appended. Read chunk membership, actual
allocation, hazard storage and query slot selection are external effects.
The tests observe call order and representative arguments. The separately
compared pass and upload helpers return consumed lengths at this boundary.
The access sink retains no resource state and cannot expose a missing
driver dependency. The error replay accepts an operation, token and
command number. A returned prefix must never be resubmitted.

## Encoder retirement

The K retirement call borrows a cache and a GvEncoderLease, checks
generation and completion, and chooses recycle, destroy pool or free
buffer exactly once. The Rust oracle drops a real OwnedEncoder against
a recording driver with zero through four other cached items, then
compares each remaining pair. The queue must keep the original loan.
An extra status check on the internal pool call is defensive. Its only
refusals have already been excluded by the retirement preconditions.
