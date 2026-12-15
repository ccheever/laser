# Gradient experiments

[observed] The first fix-up submitted three nested loops in one
function. Lean reported “style.function 640 failed Lean cutpoint
check”. A forward scan from a known stop to the next one can hand
the gap to a helper. This form proved on both targets. A stray
colon on a renamed edit argument gave “unexpected : in expression”.
The generated comparator first borrowed the error one extra time
(E0308, &&str against &str). Mapping both references back to the
static string restored the comparison.

[observed] Rust aborts at gradient/placed.rs line 81 when a zero
box and a long repeating px ramp round the last cycle down to
minus one while the first is zero. The first harvest stopped
with “index out of bounds: the len is 0 but the index is 0”.
catch_unwind cannot observe this release profile's abort. The
oracle now runs zero-box repetitions in separate processes for
both builds and records the panic message. Ordinary successes
are still checked. The K placement status distinguishes this
case from a zero period, which paints the last stop.

[observed] The first comparison matched 1,712 fixed records.
The position parser requests a color before reporting a bad
length, so a missing or profiled color takes precedence. A
color hint with no name makes no request. The integrated example
agreed on the input token and result for every call. All 72
focused replays passed on the three native arms and Node Wasm.
The initial six generated comparisons passed a million inputs
each, including invalid bytes and 2,048 nested parentheses.
