# Vulkan presentation

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE, K_PIN and EXACT3_PIN set. See
[coverage](coverage.csv) for measured scope. The table is the interface
plan. A planned operation earns no credit until exercised.

| Rust item in src/present.rs | K interface | Owner and lifetime |
|---|---|---|
| SurfacePlatform (Headless, Xlib, Wayland, Android), extensions, listed, extension | gv_present_platform, gv_present_probe | K selects ordered names, stops at the first missing extension and formats the refusal. The loader owns its list. |
| Attachment (ExactFormat, Window, Renewal), Call (Attach, Resize, Detach), Release (Evidence, Closure, Loss) | gv_surface_step, gv_present_effect and host release rule | One generation retains the native window until release. |
| BOUND, left | gv_present_left | The clock supplies nanoseconds. K spends one closure deadline. |
| Slot, Image, Swapchain, new, touched, acquire, finish | GvAcquireSlot, GvChainAcquisition, gv_present_acquire, gv_present_effect, gv_surface_step | Three submission slots per chain. Image fences and completion semaphores follow each image. A recording abort keeps its slot and image. |
| Surface (native, size, format, convert), unbuilt, build, recovered, replace, touched, finish, release | GvSurfaceEntry, gv_surface_step, gv_present_registry, gv_present_effect | K keeps the current and one retired chain. A failed replacement can still retire the old chain. The host holds opaque native allocations. |
| Picture (image, view, index, wait, signal, command, format, extent, rotation, readback), Presentation (pictures, skipped), has_fault | GvPictureEntry, gv_present_batch, gv_present_ready, gv_present_picture, gv_acquire, gv_present_step | One frame owns command order, readback transfers, skipped IDs and faults until publication. |
| GraphicsQueue::surface_live, check_attach, check_extent, attach_headless_surface, attach, attach_created, own_surface | gv_present_extent, gv_surface_step, gv_present_registry | Validate before dispatch. The queue publishes the resource table entry only on acceptance. |
| surface_error, fault, queued, Queued | gv_present_step, gv_present_queued, gv_present_reason | K classifies raw results. The generation retains fault text through the serial barrier. |
| rebuild_surface, resize_surface, resize_window, resize, read_surface, surface_lost, detach_surface | gv_surface_step, gv_present_registry | A view retains its requested size through a window race. Failed closure keeps ownership. |
| picture, acquire_surface, acquire_surfaces, uncertain_surfaces, present | gv_present_picture, gv_acquire, gv_present_step | Visit each view once in first-command order. Uncertain submission records the serial. Only accepted submission consumes acquisition. |
| picture_receipt, unreported, flush_timing, flush_all_timings, poll_timings, PacedVulkanDevice::timing_expiry, earliest_timing_expiry, pending_timings | gv_present_notice, gv_present_receipt, gv_present_timing, core gv_timing_step | Per-view queues retain submissions until report, expiry, eviction or drain. |
| answer_presents | gv_present_payload, gv_present_answers, gv_device_fault_publish | Publish skips before faults. Loss supersedes earlier faults. The queue owns delivery. |
| accounting::Account and Surface::account, forget_credit, status_flags, handles, fence_masks | gv_present_account | Rust test instrumentation only. |

## Calling the group

Read [join.txt](join.txt) in order. The joined root imports the schema
and the shared native result, context, surface, swapchain, presentation
and device fault modules.
The standalone check stages those modules unchanged. It uses the same
core timing implementation, worker VkResult formatter, base radix and
adapter error text as the root. The window provider supplies configuration
answers. The clock supplies monotonic time and native timing records.

Each entry takes one mutable u64 loan with the layout in its source.
Zero the scratch and output spans. Pass validated device tags, u32
lengths and indices, full-width native identities and zero-extended
VkResult bits. Native handles use zero for absence. Arena indices use
UINT32_MAX. Keep the loan private through each transaction.

* `gv_present_payload` owns frame fault rows and reason bytes. Append
  with operation 0, replace with 1 on loss and read with 2. Use only
  offsets returned by the current bank. Invalidate them on replacement.
* `gv_present_notice` appends skips to the frame in encounter order.
  On a receipt query only, status 5 needs a picture lookup and status
  6 needs the timing queue lookup. Resume with the Boolean result.
* `gv_present_batch` takes a three-word header and one 14-word record
  per acquired view. Operation zero builds the sorted table and its
  permutation. Operation one returns a view's position or the count.
  `gv_present_ready` decides whether to rebuild before acquisition.
* `gv_present_registry` owns sorted view rows, duplicate rejection,
  generation checks and release on closure acknowledgement. Operation 2
  queries loss and operation 4 queries membership in word 14. Grow the
  caller-provided table on status 3 before replaying an unpublished edit.
* `gv_surface_step` takes operations 0 through 7 for check, attach,
  resize, follow window, recover, read, detach and touched. A failure
  phase distinguishes native configuration (1), closure (2), creation
  (3) and failure to obtain the initial native surface (4).
* `gv_present_effect` takes modes 1 through 4 for construction after
  native enumeration, finish, image fence reuse and release. Echo the
  generation, ticket and result at words 4 through 6, preserving the loan.
  Status 1 requests an effect. Status 0 finishes, 2 refuses, 3 needs
  capacity and 4 rejects stale input. Cancellation is word 15. A cancelled
  build requests destruction before returning. Release consumes both
  chains even after cancellation. Other modes retain the owner on refusal.

| Opcode | Effect and target |
|---|---|
| 2562, 2563, 2564 | Create view, semaphore or fence for the image index |
| 2565, 2566 | Create semaphore or fence for the slot index |
| 2567 | Destroy the unpublished chain under Evidence |
| 2568, 2569, 2570 | Wait fence, finish test front, reset fence by handle |
| 2571 | Release the named chain under the caller's rule |

The three synchronous `gv_present_acquire` phases are wait, reset and
native acquire. A retained credit completes immediately. The frame
uses `gv_acquire` for ordered view selection and refusal, then
`gv_present_picture` for the post-acquisition picture and
`gv_present_step` for each submission result. Consume only published
prefixes. An error from recording preserves the credit.

Start the 30-word submission loan in phase 0 at word 21. Word 20
carries native loss, distinct from batch loss in word 6. Supply the
chain handle, pending slot, pending image, image count, paced flag
and timing capability at 22 through 27, and generation at 29.
Status 0 needs no more work. For status 1 present directly. For
status 2 get a tag and set exhaustion at 19 before presenting.
Resume the same loan with the error flag, result bits and suboptimal
flag at 2 through 4. Word 28 selects no reason, ordinary reason,
device loss or uncertain queue loss (0 through 3). A second completion
is invalid. The uncertain submission path only updates the chain serial.

In `gv_present_answers` zero words 7 through 9 on entry except for the
test trace. Those inputs select WrongFault, front-flight presence and
its submission ID. Output replaces them with retained count, reply
count and loss notification. The fault trace never redirects a skip.

## Qualification

`./check.sh` compares fixed vectors, requires native, sanitized and Pilot
agreement, runs the Wasm tests and validates the mutation records.
It also stages each file in [repro](repro) after its K provider, with
the same shared imports as the vector tests. These five tests isolate
host dependencies and are reported separately in policy.repro.
Two additional tests in oracle/handoffs.lsrk check cross-group records
on all four targets. Their counts appear separately in policy.handoffs.
`./check.sh manifest` links all production sources in scratch with the
path adjustments documented in NOTES.md.
`./check.sh bench` prints paired times for 500,000 three-slot acquisition
scans and retries. It includes ABI cost. See [research](research.md).

The adapter is for the portable test driver. It replaces 19 methods
through 16 direct entries. Rust still owns live queue integration,
native object storage, the generation fault queue, dispatch, host refusal
bytes, closure deadlines and generation-wide teardown. The remaining
methods have differential or partial coverage only. Native WSI and the
Linux-only Vulkan path in gpu-census require a supported machine.

The differential Rust fragments have 1,716 lines. The benchmark adds
52 Rust lines. The adapter has 634 Rust lines and 42 Python lines.
The other 613 Python lines cover staging, observation, benchmarks,
manifests and integration. Generated bindings, vectors and pinned
sources are excluded from these counts.
