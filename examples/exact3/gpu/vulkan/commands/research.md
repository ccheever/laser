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
