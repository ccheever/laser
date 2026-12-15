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
