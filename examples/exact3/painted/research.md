# Painted projection

## Earlier checkpoints

[observed] Rust's scene port at this checkout lacks Snapshot traversal.
scene.lsrk implements window-frame accumulation and ancestor intersection.
The scene still supplies preorder, paint permutation, roles, colour
refusals, input eligibility and inertness. Snapshot 001 supplies UTF-8
checks. Each check compares exact projected bytes, including float bits,
ordered node IDs, row presence, names, fonts, clips and refusal messages.
Paint and colour payloads are references, so the integrated tests check
their materialization. The adapter still packs Debug atoms for K line
layout. The row, UTF-8 and output storage loans are caller allocations.
These limitations keep lib.rs partial.

[observed] The capture saw 121 calls and 82 distinct cases. An additional
16 seeded clip lists and four formatted lines exercise the public Read
methods. Six test suites include a browser case ignored by Rust, plus
several cases that never invoke painted. Stock and adapter both report
the two hidden fixtures now matching in pixels.rs. Keeping the old
expectation makes this a failing integration check.

[inferred] The benchmark scans 128 unclipped drawings 50,000 times.
Report nine alternate-order pairs of nanoseconds, Rust first, with
separate whole-process peak RSS. K had higher elapsed time in all nine
initial pairs. Comparing compact tags to native drawings excludes
packing and allocation, so this gives no integrated speed claim.

[observed] Rebuilt on dc92ac9b. All 102 cases agreed under optimized
native, ASan/UBSan, Pilot and Wasm. All 14 mutations were rejected.
No dependent was found in the workspace manifests. The check returns
failure after writing the evidence, preserving the pixel assertion.
The browser file has no painted calls and its ignored test starts an
external browser server. It remains outside the replay count.

[observed] The next 16 vectors compare the exact clip refusal or the
empty success text. The two paint list checks now lend raw IDs instead
of Debug strings. They include zero, multiple pairs and u32::MAX.
The remaining Debug atoms are still Rust, as are Snapshot traversal
and the materialization of public values. The available record import
form cannot represent float rectangles or private mixed-type writers.

[observed] The expanded suite passed all 118 cases on each build and
refused 17 mutations. The original 53 passes, one failure and one
ignored case remain in the integration log. Both newly matched hidden
images still trigger the original test's AWAITED assertions.

[observed] At the steering merge the actual joins had no duplicate
declarations, unbound calls, dynamic eq_at needles, signed 64-bit
slices, exported arenas or arithmetic with f32 literals. The largest
local in any replay was the painted 24 KiB buffer. The linker now
sets an explicit stack. A scan checks the production and test joins
before execution. The adjusted checkout paths passed native and Wasm
builds with the reference omitted. The base files matched snapshot 002
byte for byte and moved to that numbered directory.

[observed] Steering pass. The line printer now receives typed fields
and option tags. K writes payloads, roles, flags, Rust string escapes,
Debug and Display floats and clips. The escape ranges came from the
pinned Rust char escape_debug over Unicode scalars with string quote
handling. The 82 existing projection inputs were regenerated for the
new line ABI. Added probes for complete payloads, escaping, optional
fields, exponents and output exhaustion. All 122 tests passed four
ways and all 28 mutations were rejected. The unmodified tests reported
53 passes, the same pixel failure and one ignored browser test.

[inferred] The bridge still calls Snapshot traversal and role methods
and require_literal_colours. In particular the bridge supplies a paint
permutation, so this is not an independent K producer of scene facts.
The partial scene port at the merge lacks the complete public snapshot
contract needed here. Base number comes from snapshot 002 unchanged.

[observed] The last projection update removed calls to scene paint_order,
role, inert, navigation_covered, takes_input and require_literal_colours.
The adapter lends records from the snapshot's applied tables, cover
roots, entry fields and the original immutable side rows by key.
The pinned scene Kind and Role tables and property and colour spellings
were transcribed once into catalogue.lsrk. Runtime checks compare every
entry with the unmodified Rust build. These sources require no Rust
input to compile. The local scene helpers cover the default desktop
configuration used here. The separate exact_native pointer effect
configuration was not tested.

[observed] All 82 captured projection answers remained identical with
the new raw inputs. Added comparisons for 44 colour errors and three
catalogue tables, plus private signed-rank and sheet-boundary cases.
The intermediate full check passed 171 cases and rejected 36 mutations.
The original pixel mismatch remained. Two whole text comparisons now
include nested children and both ID collections. K walks the structural
markers, computes depth and orders lines, with explicit failure for
malformed streams or insufficient space. The previous Rust traversal
in the text adapter now only marshals field bytes and child boundaries.

[observed] Final check on the pinned desktop build passed 170 Rust
vectors and four private cases on native O3, ASan/UBSan, Pilot and
Wasm. All 39 seeded mutations were refused. The original tests again
passed 53 with the one stock pixel failure and one ignored case.
The source is complete at rung 2. No integration credit is claimed.
The separate detached check built both targets without the Rust tree.

[observed] Refreshed both evidence files on 378c10b8 after the
shared compiler update. The new unknown-call diagnostics accepted the
joined program. The same 174 cases, 39 mutation refusals and original
pixel and browser results were reproduced on the new pin. The only
arithmetic-literal candidate in the scanned program was f64 scale
multiplication in the vendored decimal conversion.

## Update 5

[observed] The earlier checkpoints describe the code at those pins.
The current join takes the published 007 files unchanged, drops their
sibling imports and lowers public record declarations for the single
compilation unit. The build compares all copies with the published
snapshot. Rust 1.100.1 changed the Debug escape intervals. The new oracle
regenerates them over every Unicode scalar before accepting a run.

[observed] The generator uses the real scene Producer and both reads.
It also exercises nested accessible nodes, every role, arbitrary f32 bit
patterns, clip variants and Unicode names in the two text renderers.
Projected rectangles at the update 5 checkpoint were finite and compared by bits.
For NaNs the oracle compares the Debug class spelling, never a platform
payload. Signed zeros remain distinct. Offsets in Paint once survived
mutation because adjacent values were zero. A typed record with different
values at all 23 positions now exposes them. Negative zero exercises
all three equality cases in rectangle clipping.

[limit] The pinned desktop pixel test disagrees with its AWAITED list
on the stock implementation. There is no dependent for rung 3. The
ignored browser comparison does not call painted. Native-only builds
with different scene representations remain untested.

## Update 6

[observed] The generator first encountered a signed-zero mismatch on
scene 479. This is separate from the NaN regression. The arm64 release
build selected +0 in max(-0, +0). The previous test assumed ties always
selected the first input. The next audit refuted this assumption on x86-64. The generator
continues to compare every non-NaN float by bits. See AUDIT-RESPONSE.md
for the wide-scene comparison and the ordering algorithm.

## Update 7

[observed] Rust 1.100.1 on the Linux x86-64 target returned its second
input on opposite-zero ties for both operations. K now matches all eight
observations. The exact seven-node case compares the rectangle words,
including the zero sign. oracle/linux-x86_64.json records the five million
generated comparisons, wide scenes and raw signed-zero pairs. The
Linux run used the same emitted K C file as the macOS check. I linked
the unmodified generator against the stock crates for x86-64 Linux
and ran the static ELF in an offline Ubuntu VM through Rosetta. The
VM kernel and physical machine were arm64. The times in that transcript
include translation and are unsuitable as a native benchmark. The full
three-arm, Wasm, integration and benchmark driver ran on macOS.

## Standalone audit

[observed] A clean git archive ran the driver on macOS arm64.
SHA-256 checks before and after found no changed file in the crate.
An additional check
instrumented the entry of each function in a disposable unoptimized
Wasm build with a fresh hit flag. The replay executed all 42
functions defined in the local implementation files. This establishes
entry coverage only. The ordinary replay used the uninstrumented build.

## Third audit

[observed] The optional 64-bit probe used a string of 2^32 ASCII bytes,
then a four-byte scalar and a literal handle-shaped suffix. The output
matched the entire payload and its surrounding bytes. The run recorded
8,593,833,984 bytes of peak RSS in oracle/large.json.

The overlay packs handles in place of nonempty labels, names and text.
K selects fields, inserts separators and emits the structure. The
adapter expands each chosen handle using painted_part in raw or Debug
mode. None and Some("") remain distinct. Snapshot rows, the number of
fields, the order arena and the compact structural result still have
u32 limits. The stock oracle uses the original direct encoding for its
small fixtures so their expected bytes stay independent of handles.

## Recorded measurements

[observed] Lean approved 489 sites on native64 with
574 residual and 489 on wasm32 with
574 residual. The generated comparisons in the README use
the same static library as the overlay. Baseline median paired time was
958,625 ns in Rust and 1,765,916 ns in K. The separate single-sided
processes peaked at 2,015,232 and 2,048,000 bytes of RSS
respectively. These microbenchmarks use prepacked inputs on a shared host.
