# Painted projection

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
