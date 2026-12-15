# Timeline declarations

Run `./check.sh` in this directory with the parent environment. It
rebuilds the stock examples, compares the generated grammar, runs the
combined native and Wasm replay, checks local mutations and runs
the unmodified style and SVG dependent tests on both trees. From
the crate root use `kmutate timelines/scroll.lsrk --root . --run 'python3 -B timelines/oracle/run.py'`
for an additional sweep. Repeat for range and timeline.

The [interface](NOTES.md) maps the public items in the
[parent inventory](../README.md) to the current entry points. K
validates and canonicalizes text, queries stored values and
computes placements. Rust retains the process link cell, public
String and enum carriers, borrowed static name table and the
caller's closure. The adapter uses 252 lines of Rust. The vector
and grammar harnesses use 420 lines including their shared helper.

Each parser takes a Rust str input on the reference side. The
generator compares every field, binary32 bits including zero signs,
CSS bytes and refusals. It also tries invalid single UTF-8 bytes
directly against K. The fixed cases include pre-link calls, repeated
link, getters on manually constructed values, repeated name
resolution, fallback and nonfinite values. The output size check
uses a buffer one byte short on every accepted text vector.

The generated check also compares raw stored names, clock spans
and scope membership. It takes the zero tie rule from the host
and checks all sign combinations in three named ranges.
