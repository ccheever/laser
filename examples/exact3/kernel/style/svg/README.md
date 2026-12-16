# SVG style values

Use the [parent environment](../README.md) and run ./check.sh
from this directory. See the [ABI](NOTES.md) for buffer sizing,
the [coverage table](coverage.csv) for the remaining Rust code
and [observations](research.md) for test outcomes. To repeat a
sweep for each file in SOURCES.txt use this command from the
parent, changing the file argument each time.

```
kmutate svg/length.lsrk --root . --run 'python3 -B svg/oracle/run.py'
```

K uses the shared SVG path reader for rendering and motion.
A path with a missing final coordinate retains complete segments
for rendering and is refused in CSS and motion. Each authored
command records its final segment even when an arc expands.
The public adapters copy coordinates into the separate Path,
AuthoredCommand and PathCommand carriers.

K's filter and paint readers issue color requests. The generated
differential completes them with the same Rust color service as
the forwarder. It compares the entire typed result with the
original grammar. The fixed replay checks tags, numbers, local
fragments and color request bounds. Color-dependent serialization
is also compared with the integrated examples.

Use binary32 bits for coordinates and preserve signed zeros.
Compare NaNs by class. The normalized diagonal uses base_sqrtf.
The comparison measures the host square root against libm 0.2.16
and uses libm for expected answers. Arc math shares the shapes
reference and its platform counters.

The adapters use 277 Rust lines in bridge.inc and 164 in
length.inc before constant projection. The 71-line Python overlay
supplies the remaining method replacements. The observer and
constant projection scripts take 11 and 21 lines. The stock
examples, generated comparison, reference helpers and math
counter use 738 Rust lines. These are excluded from coverage.

To stress values constructed outside the CSS grammar, use
`python3 -B extra/run.py` from this directory after a group check
with its CARGO_TARGET_DIR. The additional 147 Rust lines compare
random dash patterns, transform resolutions and filter argument
bits. Every 64th case also checks both string writers, including
nonfinite values.
