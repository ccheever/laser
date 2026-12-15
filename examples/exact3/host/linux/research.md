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
