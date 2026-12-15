# Motion port study

[observed] The first slice compared the high and low tick words from 225
Rust cases with all three K arms. A comparison alone had no Lean deletion
sites. Cargo places artifacts in per-package directories on this machine.
The harness reads the dependency directories from Cargo JSON.

The baseline workload is a sequence of fraction calls on the same recorded
inputs in optimized Rust and K. Alternate order, compare bit checksums and
report each pair and peak process RSS. Timing is descriptive only.

## Sampling

[observed] The vendored math shader expander runs as K on Wasm. It reads
the committed typed tokens, emits the eight CPU functions and converts
the same input to WGSL. The check compares both outputs and the entire
Rust text. The adapter will expose this constant via include_str. The
imported math sources are unchanged. Only the generated functions get
the core prefix for the joined library. No native record import removes
a join here. The math records contain nested fields and flags.

[observed] All 19 arm comparisons passed. Initial reduced mutation inputs
missed the doubled denominator and far interpolation (both printed
`5/5 passed`). The low bit of the generator alternated regularly. The
replay now uses the high bit for precision and includes the interleaved
far cases, including one negative extreme with a smaller positive end.
All 22 changed programs failed tests. The shader mutation also changes
the expansion and the text. No GPU ran.

[observed] [Raw pairs](oracle/baseline.csv) cover 64 passes over 28,404
samples. Timings include a K ABI call per fraction. Rust took about 11 ms
and K about 15 ms per run. Both processes peaked at 9,984 KiB including
the harness and input. Both kernels use scalar temporaries. Process RSS
includes launcher costs and cannot isolate small changes. No shipping
speed claim follows.
