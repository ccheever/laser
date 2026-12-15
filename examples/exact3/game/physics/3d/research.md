# 3D physics port findings

## Friction solve

The Rust unit test runs verbatim as a child of a recording module.
Six calls, 52 boundary inputs and 64 seeded inputs yielded 122 pairs.
All matched on three arms and Wasm. Making the equal-diagonal fallback
favor y failed the replay. Numerator-first division covers a determinant
whose reciprocal would overflow. The step owns no scratch here. The
native wrapper returns two floats by value through the generated ABI.

The initial [baseline](bench.json) had nine alternating samples of
1,000,012 solves, equal checksums and median times of 10.72 ms for Rust
and 13.84 ms for K. Both median process high-water readings were
20,058,112 bytes including launch overhead. No heap allocation is needed
per solve. Scheduling noise on this host exceeds the median difference.
There is no evidence of production parity.

The K file uses typed local f32 literals. It shares pc_norm_zero from
physics-core and GMV2 from game/math. Vendor includes the available
production K of game/{math,data,core,collide,spatial,physics/core} at
57ddbe47c. Only the reached dependencies are linked. No local provider
replacements in rotation. Physics-sources is absent, needed by terrain.
The native integer headers import from an assembled declaration sibling.
The vector, tensor and spin calls use a join for nested or float records.
Clang asked for wasm-ld-21 on this host. The check makes a private link
to the pinned toolchain's rust-lld when that executable is missing.

## Spatial math

The six original Rust tests now record every spatial operation, plus
calls to tangent_2d and canonical_quat. The replay includes 357 vectors
in 26 tests. Both targets approved 72 sites with none left checked.
All five seeded edits were rejected. The sum of the diagonal and
off-diagonal matrix products retains the dot product's leading positive
zero. The symmetry branch uses equality before averaging, exercised
by a least-subnormal off-diagonal. We compare signed zeros by bits and
normalize NaNs only at vector transport. The remaining host work here
is type projection and mapping status 2 to Invalid("quaternion").

## Torque-free rotation

The private-module oracle compiles the byte-identical tumble.rs against
its five input fields and calls the original crate for quaternion integration.
Each vector includes the held flag, three unrounded components of world
momentum, axis classification, bound, projection, rate and finished spin.
No trajectory, inertia or Newton step is computed in the adapter.
The K exchange carries a typed P3Axes. LSR0105 refuses a nested enum in
a generated FFI mirror, so the private boundary transmits its discriminant
as u32. The body owner keeps it between calls. The five-iteration cap and
the distinction between a prior impulse and a carried momentum are observable.

Stock Rust fails two saved byte assertions on this host. The lengths in
the earlier hull comparison are 5318 and 5733, with the first differing
byte at offset 1788. The generated-4 loaded boundary has lengths 5143 and
5544 and first differs at offset 882. Each comparison reads 2 versus 0
at that offset. These original fixtures remain unchanged.

After adding five cases for the first mutation sweep, 598 vectors passed
42 three-arm tests and the Wasm replay. All ten explicit mutants failed.
The header fixture imports the integer schemas in a second native module.
Compiler update 3 permits native calls over those integer types. The
rotation join still needs nested floating-point arguments. The new and
earlier rotation builds gave identical compiled C objects and generated
Rust bindings on this host.
