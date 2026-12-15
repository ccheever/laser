# Game math port study

[observed] The first slice took the exact endpoint and half-scale branches
from examples/game/geometry.lsrk. All nine pairs passed on three arms.
12,000 differential cases passed on both targets. Lean approved 9/13
sites in the test unit. Four probe slice checks remained. The default
Apple archive tool reported `ar: illegal option -- D` and
`ar rcsD failed (exit status: 1)`. Linking the generated object works.
No language or compiler changes are required for that choice.

[inferred] Measure a varying rotation and point transform over a fixed
seeded stream after validation. Compare native release builds on the same
inputs with all components consumed. Alternate order, report raw wall
times and peak RSS in separate processes, median paired change and spread.
Keep a repeated Rust control. This isolated measurement cannot qualify
a game for replacement.

[observed] K takes the turn reduction from examples/game/turn.lsrk
(LLP 0040.001#drift-motion) and ports the other libm 0.2.16 functions
from the locally cached crate. No libm link for K. The first acos
comparison missed by one bit at bf490fd9 (1075730491 vs 1075730492).
The emitted C promoted expressions containing named f32 constants to
double. Typed locals fixed the mismatch without changing the expected
bits. The minimal reproduction and exact failure are in lane BLOCKERS.md.
103,512 scalar cases then passed on each target, comparing NaNs by class.
