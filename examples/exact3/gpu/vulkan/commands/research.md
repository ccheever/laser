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

## Baseline before the Update 7 follow-up

The command group uses the parent snapshots of device and manifest
and the published core slots implementation. Device geometry replaced
manual block math. Record imports let the encoder and destination
retirement checks reuse the published release operations. Slot lookup
and the two ordered scans stay local to their pass. There is no local
replacement dependency to promote. Within this group the borrowed fixture creates
a native target, and that test cannot open a device on this host.

The base compilation approved 20 of 26 sites, with 6 residual. The
extended unit includes admission and shared providers. It approved
931 of 1,665 with 734 residual. The 58-source manifest builds each
approved 3,218 of 4,821 with 1,603 residual. These overlapping units
are separate measurements. The parent inventory stops before this
build at the missing workers entries described in NOTES.md. The
manifest-only build copies the listed files to scratch. It cannot
certify that the parent inventory is complete.

The base and extended corpora contain 386 and 646 rows respectively.
Their 41 and 136 checks pass separately on optimized native, instrumented
native, Pilot and wasm32. The uninstrumented native archive and wasm32
exports also agree on all 1,032 rows. Eighteen individual bypasses
are detected including the admission export. All 14 implementation
files have a 40-change sweep. The seven equivalent survivors are in
[mutation-survivors.tsv](mutation-survivors.tsv). Sampling 40 changes
per file leaves many possible changes untested.

The timing baseline covers 500,000 viewport conversions per arm. Median
elapsed times were 5.851 ms for Rust, 5.444 ms for K and 2.307 ms for
the control. Peak resident sizes were 2,224 KiB, 2,228 KiB and 2,224 KiB.
The samples exclude passes, adapters, GPU and frame allocation costs.

The adapter uses the original Rust tests unchanged. Its native Vulkan
run reached three K exports 2,038 times. Stock and adapter each passed
168, ignored 16 and failed the ASTC negotiation test with
`ERROR_LAYER_NOT_PRESENT`. The unmodified Linux dependent exact-gpu-census
passed 34 and ignored 13 on each side, with no command calls. The four
ignored borrowed and clear pixel tests, run explicitly on each binary,
failed on driver creation. The seeded clear panic had the wrong cause.
The active tests cannot demonstrate submission, driver cleanup, pixels
or a dependent invoking the replacements. No rung 3 credit is claimed.

## Update 7 follow-up on encode.rs

Before editing, rerunning the whole check at 3214567e reproduced the
original counts. The previous pin here was already Update 7. The
frame walker now owns a typed GvPictureEntry arena, orders unordered
acquisitions by surface, consumes a picture once at the matching
command, and looks up readback metadata by the acquisition ordinal.
The K cursor walks consecutive writes and finds pass ends. Legacy
length hints remain checked when supplied. New vectors with no hints
come from the original Recording::run, using unsorted input. The
overlay invokes K for each compressed block and returns its bytes by
value. It has no format cache. The device stream reader, native
resource owner and transfer mapping are still outside the frame walker.

The follow-up check ran 1,032 vectors and 178 checks per arm, plus
one million generated inputs each for frame, image, upload, classify,
viewport and zero. All 18 correct-answer substitutions and all 18
early exits failed as required. The first substitution runner checked
stdout alone and missed the diagnostic on stderr. It now checks both
the failed suite and that entry's diagnostic. The changed frame sweep
refused 39 faults, with one equal-alignment survivor. The other units
kept their original campaigns. A focused test fragment had one fewer
trailing newline, so the final frame replay was requalified with the
full harness's exact fragment. The aggregate was 552 of 560 refused.
Lean approved 948 of 1,686 extended sites and 3,233 of 4,839 joined
sites. Both stock comparisons retained the same outcomes.

## Rendering across the pass boundary

The pass builds an arena of the shared GvView records from unsorted
view loans. Slots index the records by view identity. Texture indices,
attachment handles, mip levels and view identities are distinct. The
first color or depth attachment determines the clamped mip extent.
The oracle extracts the original mip_size from resources.rs. The new
pass form calls the draw kernel between the default scissor and end,
checks the number of admitted commands and returns both sets of counters.
It checks both rendering profiles. The generated inputs vary every
viewport, blend and clear component, including signed zeros, infinities,
subnormals and NaNs. A negative NaN in the Rust viewport result was a
positive NaN on K. Only the two arithmetic viewport positions compare
by NaN class. Stored clear and blend words must match bit for bit.

One early render campaign survived suppression of the allocation error
from the slot table. The bound-result helper now has direct tests for
failure, unchanged binding, success and full output. The changed helper
also invalidated the scope dependency. An initial focused render fragment
had a different trailing newline from the joined test, and the saved
campaign is for the exact joined bytes.

The full check measured 1,036 fixed vectors and 182 tests on
each native arm and Wasm, plus 7,000,000 generated comparisons.
The two controls each refused 18 substitutions. Mutation campaigns
refused 553 of 560. See mutation-survivors.tsv for the rest.
Lean approved 974 of 1,727 extended and 3,259 of 4,880 manifest sites.
The stock and overlay suites retained the same outcomes.

## Encoder ownership

gv_commands_session holds GvEncoderLease rows by acquisition number,
so a later use of the same handle cannot complete the wrong loan.
It drives the begin continuation, cache and serial check from one
K function. The Rust fixture uses the original Context, OwnedEncoder
and PoolCache bodies and observes the raw calls and live counts.
It varies the family, flags, injected failures, handles, cache depth
and drop order. The first run with arena_new(n) refused a second
acquisition because that argument is a byte budget. The growable
arena passes the same input. A generated failure at the infallible
destroy operation was an oracle mistake. Only fallible native calls
and the two injection points now return errors. The test doubles
stand in for ash. A real queue still has to execute the requests.

The full check measured 1,048 fixed vectors and 195 tests on
each native arm and Wasm, plus 8,000,000 generated comparisons.
The two controls each refused 19 substitutions. Mutation campaigns
refused 552 of 560. See mutation-survivors.tsv for the rest.
Lean approved 1,061 of 1,852 extended and 3,346 of 5,005 manifest sites.
The stock and overlay suites retained the same outcomes.

## Copy and draw payloads

The copy path now owns typed buffer rows in a sixteen-element K array
or a growable arena. The direct legacy path avoids the modern array.
The original ffi/copies.rs calls feed a synchronous ash sink. It checks
structure headers, null extension chains, handles, layouts and every
region field including high offsets, signed coordinates and both blit
ends. The deterministic cases cover lengths 0, 1, 16, 17 and 65.
Generated draw arguments cover all four direct and indirect forms.
The first invalid-family vector also had an invalid image count, so
changing the family condition did not affect the result. A count of
one isolates the intended rejection. The new sweep refused all 40.

The full check measured 1,084 fixed vectors and 204 tests on
each native arm and Wasm, plus 10,000,000 generated comparisons.
The two controls each refused 20 substitutions. Mutation campaigns
refused 592 of 600. See mutation-survivors.tsv for the rest.
Lean approved 1,109 of 1,936 extended and 3,394 of 5,089 manifest sites.
The stock and overlay suites retained the same outcomes.

## Graphics bindings and dependencies

The fixed graphics request now covers every ffi/encode.rs call. The
barrier request stores both buffer and image dependencies in a typed
K arena. The payload retains layouts, ranges, offsets, sizes and
full stage and access masks. The legacy branch forwards both arrays
and returns the access provider's count. The Rust test sink records
that boundary. Legacy stage grouping belongs to access/legacy.lsrk.
The modern sink reads the native dependency info at the call site.
Rendering info remains an opaque synchronous loan, with its identity
checked through a framebuffer handle or view mask. The generated
graphics words include both zeros, both infinities, NaNs and subnormal
values at every float position. No arithmetic occurs in these setters.

The full check measured 1,148 fixed vectors and 214 tests on
each native arm and Wasm, plus 12,000,000 generated comparisons.
The two controls each refused 22 substitutions. Mutation campaigns
refused 631 of 640. See mutation-survivors.tsv for the rest.
Lean approved 1,191 of 2,046 extended and 3,476 of 5,199 manifest sites.
The stock and overlay suites retained the same outcomes.

## Borrowed readback inputs

The driver tests share check_pixels_and_retirement. The probe extracts
its original format, size, extent, invalid frame, image barrier, read
region and host buffer barrier. It feeds the submissions and readback
commands through K twice using distinct inert handle sets. Both markers
are required in the full generated comparison. This adds a native input
probe outside the saved fixed corpus. The labels identify which test
uses those inputs. Neither label means a device was opened. Provider
selection, waiting on a real fence and mapped sRGB pixels remain
unverified. The coverage row stays at rung 0.

The full check measured 1,148 fixed vectors and 214 tests on
each native arm and Wasm, plus 12,000,000 generated comparisons.
The two controls each refused 22 substitutions. Mutation campaigns
refused 631 of 640. See mutation-survivors.tsv for the rest.
Lean approved 1,191 of 2,046 extended and 3,476 of 5,199 manifest sites.
The stock and overlay suites retained the same outcomes.

## Borrowed submission and release

K reads the supplied command triples, checks the target before asking
the queue to run and preserves unrelated host errors. The test-only
presentation check retains the full classifier. The active submission
path checks its frame in the same K call as the image. Stage 5 now
takes the raw bits from ash. The 47 names follow the pinned ash 0.38
Result table. The vendored base formatter handles the magnitude of
unknown values, including i32::MIN. All names, numeric limits and
one million generated raw results are compared with the original
drain_images. The adapter has no Debug formatting or concatenation.

The original draw method places its destination view in the transient
loan. The release fixture uses the original VulkanDevice::reap against
a completion provider, with other owners' unrelated cleanup stubbed.
Popping a flight drops the destination and returns its other resources.
K owns an arena of GvFlightEntry and one of GvViewLease. It returns
only the completed prefix, preserving submission and resource identity.
The initial sweep exposed a missing short-row test and unobserved
resource fields. The stale full run was stopped during replay. The
new test checks a one-word shortage and every returned field. A separate
exact-fit suffix test caught the message capacity comparison. Both
changed units refused 40 of 40 mutations. The final full check requires
every generated family by name and counts the cases run.

The full check measured 1,232 fixed vectors and 227 tests on
each native arm and Wasm, plus 16,000,000 generated comparisons.
The two controls each refused 23 substitutions. Mutation campaigns
refused 671 of 680. See mutation-survivors.tsv for the rest.
Lean approved 1,300 of 2,214 extended and 3,559 of 5,329 manifest sites.
The stock and overlay suites retained the same outcomes.

## Recording, transfers and descriptor loans

The frame now indexes the logical surface independently of the acquired
image extent and keeps the readback ID in a full-width slot. The new
handoff differential uses the original Belt, timestamp begin/end and
native_result code with inert platform calls. It checks submitted and
aborted chunks, loan identity, error variants, pair limits and overflow.
The registry probe extracts the original minimum-size loop from
preflight.rs. Its K reader borrows each group once, scans bindings in
owner order and returns the first provider error before later minima.
These are component comparisons. The live recording queue still needs
the device cursor and owner loans listed in NOTES.md.

The initial mutation campaigns exposed missing guards for consecutive
writes to different buffers, stale encoders and the zero-row directory.
The new tests exercise these directly. The shared provider modules are
imported unchanged. Only the scratch manifest normalizes owner paths.

The full check measured 1,288 fixed vectors and 242 tests on
each native arm and Wasm, plus 18,000,000 generated comparisons.
The two controls each refused 25 substitutions. Mutation campaigns
refused 751 of 760. See mutation-survivors.tsv for the rest.
Lean approved 1,440 of 2,468 extended and 5,438 of 8,370 manifest sites.
The stock and overlay suites retained the same outcomes.

## Render state and legacy lookup

The draw walk now uses GvPassBinding for vertex and index slices. Index
format changes still invalidate the current index buffer. Attachment
resolution indexes GvObjectEntry, descriptor and mip rows and records
pass-local stores by exact texture, mip and layer. The access owner
retains cross-pass history. The legacy differential extracts the real
pass and framebuffer cache branches and TransientImage::raw. It tests
pending hits, live use marks, transient images and the first failed
miss, with canonical key IDs and inert miss replies. The private command
plan does not create Vulkan objects. The queue connections still missing
are listed in NOTES.md.

Additional guards exercise implicit zero blend, the two-part pass span,
depth clear padding and overflowing cache counts. The remaining equivalent
mutations are listed with their exact sites in mutation-survivors.tsv.

The full check measured 1,336 fixed vectors and 250 tests on
each native arm and Wasm, plus 19,000,000 generated comparisons.
The two controls each refused 26 substitutions. Mutation campaigns
refused 788 of 800. See mutation-survivors.tsv for the rest.
Lean approved 1,484 of 2,549 extended and 5,474 of 8,437 manifest sites.
The stock and overlay suites retained the same outcomes.

## Encoder pool identity

Each acquisition has a GvFlightLoan paired with the encoder. The session
checks the pool as a full u64 and checks the dedicated flag and serial
before a completion touches the cache. Acquisition failures return their
unsubmitted resources directly. The fixture projects pool identity from
the held Rust object, including shared and recycled dedicated pools.
The capacity test leaves space for every allocation and none for the
first free after four cached returns. It catches a lost failure status.

The full check measured 1,336 fixed vectors and 251 tests on
each native arm and Wasm, plus 19,000,000 generated comparisons.
The two controls each refused 26 substitutions. Mutation campaigns
refused 787 of 800. See mutation-survivors.tsv for the rest.
Lean approved 1,485 of 2,557 extended and 5,475 of 8,445 manifest sites.
The stock and overlay suites retained the same outcomes.

## Borrowed-image retirement

The drain adapter supplies the raw Vulkan result from reap together
with the stable Completed injection site. K constructs the shared native
outcome before formatting the original signed result. The borrowed target
uses a caller-owned image. It has no swapchain picture to consume. Its
submitted view holdings use the existing typed flight-prefix reader.

The full check measured 1,336 fixed vectors and 252 tests on
each native arm and Wasm, plus 19,000,000 generated comparisons.
The two controls each refused 26 substitutions. Mutation campaigns
refused 786 of 800. See mutation-survivors.tsv for the rest.
Lean approved 1,486 of 2,559 extended and 5,476 of 8,447 manifest sites.
The stock and overlay suites retained the same outcomes.

## Compute descriptor reads

A dispatch now walks the bound group directory in slot order and reads
each dependency through a generation-pinned cursor. Error word 9
preserves the first provider token. Unused or replaced groups do not
report a read error. The admitted access list carries scope and storage
information in a parallel arena. The pass admits only complete spans.
The original shader binding numbers, sizes and minimums are consumed
by gv_commands_minimums before this projection. That validation entry
is exercised independently of the already admitted compute pass.

An inline nested walk failed the compiler's Lean cutpoint check. The
binding copy and the dispatch reader now have separate loop bodies.
A new randomized differential uses the original Rust compute pass with
direct and indirect work, pipeline changes, storage hazards, views
and group replacement. The guards exercise out-of-range spans, stale
generations, ordered faults and a missing terminator.

The full check measured 1,336 fixed vectors and 255 tests on
each native arm and Wasm, plus 20,000,000 generated comparisons.
The two controls each refused 26 substitutions. Mutation campaigns
refused 786 of 800. See mutation-survivors.tsv for the rest.
Lean approved 1,488 of 2,572 extended and 5,478 of 8,460 manifest sites.
The stock and overlay suites retained the same outcomes.
