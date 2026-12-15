# History port findings

## First commit marker

The reference harness compiles the two private persistence functions
verbatim. It takes actual script lines from three turn templates and adds
empty, partial, repeated, Unicode and seeded cases. 51 byte pairs plus an
invalid input test passed on all arms. Both seeded changes failed. This
first slice has no full crate differential yet. The caller owns capacity.
The writer reserves each part before copying and preserves a refusal.
Named positions and the sticky signed result keep later additions from
publishing a partial write (LLP 0037, Where writing the port took attention).

See baseline.txt for seven raw pairs from ./check.sh bench. The K call
validates UTF-8 at entry, while Rust already has a String. The first pair
took 48.7 ms in K and 2.8 ms in Rust over ten thousand scripts. Process
peak RSS includes the harness. Results on a shared host and the difference
in input ownership preclude a parity claim. Keep shipping Rust.
