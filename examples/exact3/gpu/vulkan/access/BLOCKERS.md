# Vulkan access

## Host

On Linux the stock and substituted Vulkan suites both fail
vulkan_astc_negotiation_and_compressed_zero_init_pass_validation
at tests/astc_zero_init.rs:83. Both finish with 166 passes, one failure
and 11 ignored. The following message comes from each run.

    expected TextureCompressionAstc refusal, got: create Vulkan instance: ERROR_LAYER_NOT_PRESENT; fix: provide a Vulkan 1.1 loader and any requested layer

The loader is present. No ICD appears under /etc/vulkan/icd.d or
/usr/share/vulkan/icd.d. The default gpu-census suite skips the GPU
frames. Explicitly running game_frames_on_both_executors fails at
frames.rs:307 before the submission.

    no adapter; fix: install a GPU driver: No suitable graphics adapter found; noop support not compiled in, vulkan drivers/libraries could not be loaded, metal support not compiled in, dx12 support not compiled in, gl support not compiled in, webgpu support not compiled in

The corpus attempt for indirect_arguments_match_the_equivalent_direct_draw
stops at tests/support/bake_corpus.rs:37 before the test binary runs.

    provide the pinned validator with EXACT_SPIRV_VAL

Both ordinary and seeded surface trace attempts stop at tests/support/surfaces.rs:81.

    called `Result::unwrap()` on an `Err` value: "Vulkan loader lists no VK_KHR_surface, which SurfacePlatform::Headless requires; fix: open the device for a platform whose extensions the loader lists"

The corpus also needs indirect first instance, robustness2, maintenance5
and matching Vulkan and wgpu adapters. The injected trace campaigns need
live driver and surface paths. There is no permission to install any
missing components. All eight commands and statuses are in evidence.json.

## Ownership boundaries

The group adapter imports all nine published modules. K now records
read descriptors, makes publication and retirement decisions and returns
native dispatch plans. The queue still owns the native flight container,
its generic compiler-selected command pool and the real driver allocation.
The host copies payload bytes into the requested Rust representation.
Those device lifetimes have no driver evidence here. The mix of ordered and scattered lookups in a real
queue remains unmeasured. Dense table measurements are in research.md.

At 2eb275736a and 600692d865 the parent `./check.sh build` stops before compilation.

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

After qualifying the four worker paths with owner/ in memory, the next
diagnostic is `unknown import surface_entry.lsrk in windows/live.lsrk`.
An in-memory trial also resolved that name to shared/surface.lsrk.
The native and wasm32 builds then passed without any source exclusion.
The unmodified parent check remains blocked outside this group.

The audit ran on macOS. This lane can inspect Cargo's dependency
selection and exercise the macOS routing on Linux. It has no macOS
runner to verify the native toolchain. The shipping crate excludes
macOS in src/lib.rs. On that host the group runs the whole differential
gate and records the unavailable integration targets.

## Friction

- I wanted a helper that just edits a slice to omit its return type.
  I used `fn gv_access_remove(edit q: Slice[u64]) -> unit:` and a
  `facets fuel` loop. The explicit unit return is required.
- I wanted to import the whole access schema once. With an unused
  `from "shared.lsrk" import GvAccess` the compiler reported
  ``try.lsrk: K line 1: [LSR0202] unused import `GvAccess` from module `shared` (Go/Roc hygiene rule)``.
  I narrowed the import list to the six used records.
- I wanted to append a test consumer with its own imports after the
  assembled library. The compiler reported
  `K line 100: place native imports before all declarations`.
  The generator now hoists the import block. Importing only
  `gv_native_error, gv_native_lost` then gave
  `[LSR0203] missing type GvError required by import from native_result`.
  Explicitly importing GvError from shared.lsrk fixed the trial.
- I wanted to use the published GvHazardEntry, GvQueryPoolLease and
  GvStagingChunk directly in the joined owner. The combined builder
  previously reconstructed a fixed selection of imports. I used ordinary
  sibling imports in owner/ and hoisted them for the group library.
  The current combined builder can infer them from the joined source.
- K inferred a u32 for `4294967295-21` before subtracting a u64 event
  count. LSR0105 reported different integer types. I wanted contextual
  inference for the expression and used `as_u64(4294967295)-21`.
- K required the declared field order for GvStagingChunk (LSR0109).
  I wanted named arguments in wire order and supplied prepared before
  recycled. The binding `out` was reserved (LSR0002), so I used
  `let outcome=gv_native_outcome(...)`.
- The production Lean approval count changed from 652/1155 to 650/1150
  after removing redundant unused mask reads at owner/barriers.lsrk
  line 30. The source now has five fewer sites and three fewer residual
  checks. The change follows the source edit on the same compiler.
- Cargo reused the stock link configuration for the scratch workspace.
  The failing link reported `undefined symbol: laser_gv_access_enter`.
  A scratch-only access-link feature now isolates the build script.
  The test command also compares symbols in the linked binaries.

There is no outstanding compiler rejection for the current implementation.

## trace.rs, 554 lines

The missing capability is a live headless swapchain with synchronization
validation. `repro/trace.lsrk` exercises the last host-independent step
of one transfer-to-present barrier. The group check appends this case to
its K consumer. The actual Rust barrier trace stops while opening the
device at surfaces.rs:81 with the loader error above. The recording sink
can compare emitted calls and seeded filtering, but it cannot supply
acquisition and presentation events. This is a host prerequisite. No K
compiler failure was observed for that input.

## indirect_readback.rs, 170 lines

The missing capability is an execution environment that can render the
same shader corpus on Vulkan and wgpu. The first failing dependency is
the pinned SPIR-V validator at bake_corpus.rs:37. The test then requires
the same physical adapter on both APIs with indirect first instance,
robustness2 and maintenance5. `repro/indirect_readback.lsrk` exercises
a one-pixel reply descriptor. The group check also feeds the original
fixture pairs through the real staging adapters using known bytes.
These checks cannot establish what the two executors actually render.
This is a device qualification gap. Both K witnesses compile and run.
