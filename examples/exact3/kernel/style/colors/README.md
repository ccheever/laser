# Color parsing and wide tables

Run `./check.sh` here in the parent environment. The group's
[interface](NOTES.md) maps the [planned public items](../README.md)
to the current K calls. From the parent, repeat
`kmutate colors/wide.lsrk --root . --run 'python3 -B colors/oracle/run.py'`
for each implementation unit in SOURCES.txt.

K uses the unchanged Exact3 SVG parser for hex and legacy sRGB
and the color provider for CSS components, conversions, profile
metadata and serialization. The Rust dependency calls libm 0.2.16
itself. The K provider implements those pinned transfers.
The comparison checks the packed RGBA value, space, missing
components, binary64 channels including signed zeros, profile
source ordinal, narrowed binary32 profile channels, CSS bytes
and refusals. In the nonfinite linear conversion tests, the
result under comparison is an integer pixel.

K maintains the sweep counters, decides the intern action and
computes the exact sequence of slot releases. Rust provides the
locked backing store for text and values, the hash maps and the
thread and batch registrations. Rust invokes the availability
callback, owns declaration guards, traverses nested Rust values
and publishes the public snapshots and diagnostics. See
[coverage](coverage.csv) for per-file ownership.

The fixed corpus includes precomputed declaration scopes, duplicate
ICC names, profile shadowing, masks, table saturation, fallback,
slot reuse and capture. The generated check uses one million
inputs for each of the five parsers. The generator also sends
invalid single bytes to the candidate. See the independent seeded
faults in oracle/mutations.tsv and the skipped-call audit in the
parent check.

The differential harness has 404 lines of Rust including its
reference helper and private test access. The Rust adapter has
290 lines. Neither is counted as ported code.
