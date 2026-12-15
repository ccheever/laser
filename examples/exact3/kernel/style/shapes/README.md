# Corners, shapes and clips

Run `./check.sh` with the parent environment. The root check also
runs these controls and joins the same production sources. For a sweep
run `kmutate shapes/corner.lsrk --root . --run 'python3 -B shapes/oracle/run.py'`
from the parent. Repeat for shape, outline and clip.

The [interface](NOTES.md) lists the value and output contracts. See
the [parent inventory](../README.md) for the public items. The K
library works on borrowed input and caller storage. The adapter keeps
the Rust public types, immutable reference counts, link cells and
trait implementations. The URL span must be copied or retained before
the input is released. Rust owns the public path vector.

The example replays the pinned unit-test strings, shorthand and
serialization cases, SVG commands, geometry, generated radii and
border widths. The reference example temporarily redirects the
platform math methods in the original corner and SVG path bodies to
libm 0.2.16. It logs the platform calls independently. The original
sources and manifests are restored before the unmodified Cargo tests.
The generated test compares a million inputs each to the three
grammars, including refusals and exact CSS. The examples and math
probe contain 583 lines of Rust. The adapters contain 269.
