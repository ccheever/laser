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

The corpus also needs indirect first instance, robustness2, maintenance5
and matching Vulkan and wgpu adapters. The injected trace campaigns need
live driver and surface paths. There is no permission to install any
missing components. All six commands and statuses are in evidence.json.

## Ownership boundaries

The queue, encoder and native allocation owners are outside the nine
assigned files. The Rust queue owns acceptance and flight retirement.
Its callers fill a Vec of Rust Read variants directly. The access
adapter keeps the native owners, takes a private table copy and uses a
Rust result allocation for the byte payload. Replacing the enclosing
queue and these producer types requires coordinated changes outside
access. See NOTES.md for the import request and README.md for opcodes.
The isolated shared-record checks pass, including the release order.
The live path through those owners remains unqualified.

## Friction

- I wanted a helper that just edits a slice to omit its return type.
  I used `fn gv_access_remove(edit q: Slice[u64]) -> unit:` and a
  `facets fuel` loop. The explicit unit return is required.
- I wanted to import the whole access schema once. With an unused
  `from "shared.lsrk" import GvAccess` the compiler reported
  `try.lsrk: K line 1: [LSR0202] unused import \`GvAccess\` from module \`shared\` (Go/Roc hygiene rule)`.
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
  removes group imports and reconstructs a fixed selection. I used
  private u64 loans backed by the frozen schema and tested the additional
  imports separately. The lead can extend the selection in combined.py.
- Cargo reused the stock link configuration for the scratch workspace.
  The failing link reported `undefined symbol: laser_gv_access_enter`.
  A scratch-only access-link feature now isolates the build script.
  The test command also compares symbols in the linked binaries.

There is no outstanding compiler rejection for the current implementation.
