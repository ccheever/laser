# Linux port notes

[Observed] The stock Rust crate uses per-side modifier bits. A US keyboard
and a keypad interpret a code differently. The first workload is one
million codes cycling through 0..127, with an accumulated checksum,
two warmups and ten alternating pairs. Both implementations perform
a lookup without heap allocation. The ABI returns a status and a u32
with zero for a miss. Paired results include the generated wrapper.
This is an isolated baseline on a shared host. It cannot establish
replacement parity or whole-session memory costs.

[Observed] The host owns app callbacks and an engine with live
capabilities. Neither a borrowed byte slice nor a node ID can stand
in for those capabilities. See the interface in README.md. The
presentation boundary in tests/regressions.rs requires keeping an
unshown scene separate from the frame that still receives input.

## Keyboard, focus and raster checkpoint

The oracle links the stock crate and records exact answers. K packs
keymap words with NUL terminators. A per-side modifier mask preserves
a held sibling on key release. Reflection lets the four focus directions
share a strict comparison, including exact ties. The binary32 projection
happens after integer addition. Rounded boxes fit with i64 cross products
before ellipse cuts. Empty border interiors need a distinct side rule.

The reference and integrated adapter both ran the 72 Linux cases.
The adapter also ran the four exact-windows cases. These include a failed
presentation and the six exact2 page comparisons. Dashed borders retain
the reference's solid rendering. The original negative expectation for
that page remains active. The oracle file holds sampled primitive
inputs, including the explicit chord examples, PLACED rectangles and
divider cases. The full session inputs run in the original tests. They
are not independently replayable engine snapshots in Pilot.

The benchmark file records Rust ns, K ns, checksum, Rust allocator bytes
for the Rust arm and Rust allocator bytes for the K arm. Both allocate
zero in this loop. The K lookup uses no heap-backed object. The counter
cannot see a C allocation or measure a session's peak resident memory.
