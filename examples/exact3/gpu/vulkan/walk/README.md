# Vulkan presentation walks

This group owns six test files and no shipping API. Under [PLAN](../PLAN.md)
the Rust fixtures and their assertions stay authoritative. The empty
join.txt contributes no production code. The adapter links the other
owners' K at run time. A comparison against one operation establishes
only that operation. See coverage.csv for measured reach.

## Interface and state

| Rust test interface | K boundary and owner |
|---|---|
| presentation.rs, all seven direct tests, private GraphicsQueue::show | present owns gv_present_extent, gv_present_acquire and gv_present_queued. Rust supplies the frame, driver, replies and assertions. |
| trace::Seed, Boundary, Trace | Rust controls injection and observes diagnostics. |
| driver::PoolCache, DedicatedPools, PresentRotation, Owned and Drop | Rust double supplies empty pools, Deg0, native tokens and destruction checks. |
| Ledger, handles, fence_masks, covered, unfinished_images | Rust owns the ordered handle and fence oracle. gv_present_queued returns the image fence and retry obligations. |
| Context::new, call, platform, headless, binary, fence, color_view, present_fences | Rust issues fake handles and consumes the selected failure occurrence. |
| Context::observe, idle_until, wait_wsi_for, wait_wsi, reset_wsi, finish_idle_wait, received | Rust effects for gv_present_acquire and native lifetime checks. Shared gv_context_observe and gv_context_can_release handle loss and outstanding idle work. |
| Context::destroy_cached_commands, warming_lost, display_timing, timing_now | Rust no-op, false or unreachable controls. |
| NativeSurface::configuration, chain, Configuration::format, vk_format, readable, color_attachable, extent, rotation | Rust capabilities and handle allocation. gv_present_extent checks the requested dimensions. |
| Chain::acquire, present, past_timing, destroy, handle, finish_front | Rust WSI effects. present owns slot selection and enqueue classification. The driver separately refuses early destruction. |
| presentation_model::Status, Chain, Surface::chains, State::start, with_images, check, image, unarmed, step, MEMORY | Rust owns the two-window reference state, image order and predictions. Shared gv_generation_next guards recovery. Full gv_surface_step and gv_queue_recover await their owners. |
| Call, Event, Answer, alphabet State::events, continuations | Rust supplies ordered injections. Shared gv_native_outcome and gv_native_lost consume typed results, present owns queue classification. |
| presentation_walk private driver, prefixes and seeds | Rust supplies initial busy slots and effects. Queue owns gv_queue_reap. Physical handle retention, driver calls, validation and releases require the native run. |
| presentation_witnesses::walk and three tests | Rust owns directed paths and worker timing. Shared generation and context gates consume recovery and idle inputs. |

## Running the checks

Use the port environment with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUSTUP_TOOLCHAIN, LASER_CACHE_DIR and CARGO_TARGET_DIR exported. The
full run uses the pinned Exact3 checkout in RUST_TREE and an offline
Cargo cache. The K-only run uses the committed inputs and needs no
Rust tree. Use a separate scratch target directory per concurrent run.

```sh
./check.sh
env -u RUST_TREE ./check.sh k-only
./check.sh bench
```

The runner writes evidence.json and k-only.json under
`$CARGO_TARGET_DIR/vulkan_walk`. The committed copies are reviewed
snapshots. Command paths use $S for this scratch directory and $BUILD_ID
for Cargo's directory-dependent binary hash. The runner obtains each
executable from the Cargo artifact stream. Changed mutation inputs also produce candidate sweep records
there. Review any survivors before copying the records into oracle/.
The runner leaves both checkouts alone. Cargo compiles a byte-checked
copy of the library separately from the modules included by the test
binary, which alone has access to its comparison macro and K bindings.

Use `./check.sh bench` for paired samples of
present-result classification on the same result stream. Measure elapsed
nanoseconds per batch in alternating order and report memory separately.
Count the present owner's overlapping checks only once in Vulkan totals.

## What the checker runs

* The shared present harness rebuilds its 85 vectors and compares the
  calling threads with the direct test names. A second copy of the
  driver's idle-only case captures the actual present result and ledger
  between queue idle and the attempted destroy. Its pending and held bits
  must agree with K. The original case runs unchanged as well.
* The model harness uses the pinned event generator, visit, count_states
  and directed witness lists. It compares typed errors, loss, recovery
  admission, installation, per-image pending and retained flags, held
  completions and fault order where the published operations apply.
  The trace in scratch records every event, answer, resulting Rust state
  and loan. [Its digest](oracle/order.sha256) fixes order and repetition.
  [Distinct loans](oracle/vectors) run through Laser's three native arms.
  The checker compares fresh captures in scratch with the committed rows
  and digest. A change in either stops the run.
* The model reads synthetic image orders. A real Rust worker against
  scripted ash withholds its return at the timeout and completes on the
  second call. The seven K request and reply steps match the final two
  traces of the [submit oracle](../adapter/oracle/submit-vectors).
* A second scratch overlay leaves the six source tests untouched and
  removes selected production bodies. K supplies slot requests, extent
  validation, enqueue classification, recovery admission and the ordered
  fault prefix. The overlay compares the stock test names and corrupts
  each K result in turn. It also restores one original Rust body per
  build and requires the call log to detect the missing K entry. Three
  additional tests compare refusal order, caught panic state and fault
  publication across buffer boundaries. Rust dispatches the effects,
  owns resources, builds replies and runs closure and reconstruction.
* The Wasm comparison executes the same 44 walk tests, checks the ABI
  lengths, field widths, flags and injection site bounds, and verifies nine owner mutations.
  [Owner controls](oracle/owner-faults.json) and the [row adapter
  campaign](oracle/rows-sweep.json) retain fixed input hashes. The
  historical present sweep keeps its original compiler identity.

## Scaffolding

Local handwritten Rust totals 484 lines of probes and benchmark plus 86
lines of production adapter fragments. Other local scaffolding comprises
627 Python lines, 54 JavaScript lines, 53 K adapter lines and 83 K test
lines. This excludes generated bindings, the shared checker and the
original Rust files and excerpts. None counts as ported production code.
See [research](research.md) for the limitations and [evidence](evidence.json)
for commands, pins and observed counts. The lead owns the final linked
suite and Linux gpu-census run.
