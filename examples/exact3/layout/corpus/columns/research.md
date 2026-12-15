# Column control generation

Run `./columns/check.sh` from the corpus port. The standalone library joins
the generator arena with the files in join.txt. It needs no Rust syntax or
source transcription to build. The 53 parameter sweeps return false on a
short row or the first out-of-range ordinal. The names and coordinate
types in oracle/domains.py identify the corresponding Rust loops.

| Tree tag | Family | Cases |
|---|---|---:|
| 0 | Short content including zero and subpixel heights | 56 |
| 1 | Overflow of empty boxes | 16 |
| 2 | Widths, counts and gaps | 72 |
| 3 | Balancing | 30 |
| 4 | Break before, after or neither | 18 |
| 5 | Automatic height with optional caps | 16 |
| 6 | Avoid and avoid-column | 16 |
| 7 | Nested decorations and deep breaks | 40 |
| 8 | Borders and padding on empty blocks | 24 |
| 9 | Flex baseline with a clipped or multicolumn child | 12 |

Each tree is built from the selected parameters and inserted properties,
then published in preorder. A null handle indicates an invalid case. The
K ABI returns -2 for that case and -1 for insufficient output space. Tests
compare exact property order, the entire tape, exact-size storage and a
one-word shortage. The caller must discard a failed publication.

The recorder collects original loop coordinates and ordered trees. It
invokes a family again when harvesting its trees, so the record count
includes repeated coordinates. Replay requires repeated observations to
agree. A second comparison checks the original label and Node vectors
against the same Rust templates using K-generated parameters or trees.
The native runner also calls each active release test in these files.

A negative trial omits each parameter stream and each tree producer in
isolation. The overflow trial drops just the last generated case because
a derived control needs an earlier case by name. Cutting off the entire
stream triggered an Option unwrap before the equality check. All 53
independent terminal-bound mutations are compiled in a single test binary.
Each test calls one mutated function, and every test must fail. Composed
tree faults run individually on the full suite.

In the first adapter the returned tape length shadowed the column count
in two names. The tree-only checks passed. Comparing the ordered entries
caught the name change. The adapter now names the length separately.
Non-K templates, labels, live comparisons, solver calls, and host file
loops remain as described in coverage.csv.
