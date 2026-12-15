# exact-core experiment

## Range slice

The pinned Rust implementation rejects invalid dimensions and reversed
or oversized ranges before touching the map. The K helper passed one
three-arm test. Both targets matched 4,104 Rust calls. Lean approved 5/5
sites. Replacing the reversed row check with equality failed the test.
The first harness compile hit E0514 and E0282 because rustc in scratch
was 1.93.1. Resolve the 1.100.1 compiler in the reference workspace.
K owns only a scalar check in this slice. No allocation, state or
standalone speed comparison is claimed.

## Baseline protocol

Measure complete two-axis scroll traces against optimized stock Rust.
One trace constructs a fresh 100,000 by 100 viewport with sticky row
and column, alternates row and column moves and exact repeats, consumes
the ordered coordinate and ID pairs, verifies counts and version and
drops the window. Repeat the same trace in both engines, alternating
order after a warmup. Keep raw paired samples and a repeat of Rust as a
noise control. Report the median paired change and sample quartiles.
Record peak and residual requested heap bytes in a separate run. This
is a baseline on a shared machine, with no production parity decision.
