# Replaced-element controls

The K caller supplies an output span, a family tag and an index. A
negative result means short output or an invalid index. Callers discard
the output on either failure. K builds each tree from its dimensions,
style variants, index and template policy. The recorder compares every
word at exact capacity and checks one word short. Native comparisons
also exercise labels and the Rust assertions on stored captures.

| Tag | Family | Trees |
|---|---|---:|
| 0 | Cyclic maximum with an image leaf | 48 |
| 1 | Direct and nested cyclic minima | 24 |
| 2 | Cyclic preferred width | 24 |
| 3 | Positioned SVG with a view box | 48 |
| 4 | Default SVG dimensions | 64 |
| 5 | Authored ratio and natural maximum | 159 |
| 6 | Inline replaced images and following text | 108 |
| 7 | Exact natural dimensions and their doubles | 75 |
| 8 | Automatic ratio and border box sizing | 36 |
| 9 | Automatic minimum in a grid, flex box or float | 54 |

Tags 0 through 7 use the generator's Node arena. The two copies in the
cyclic cases are allocated independently. A viewless SVG stores two
negative coordinates. The two Control families preserve insertion
order, including explicit zero borders. Their stream has exactly two
nodes. A negative one closes each node. Negative three introduces an
automatic aspect ratio, negative four introduces a float. A single grid
track has its own five-word payload.

The first sixteen inline cases per direction and image combine limit,
authored ratio and line width. The last two insert horizontal padding
and a following span. Natural-size multiplication keeps odd dimensions
in integer pixels. The comparison includes raw 1/64 pixel constraints.

Run `./replaced/check.sh`. The host formats labels, loads the captured
readings, calls the solver and invokes the comparison and seed checks.
The capture assertions and live browser paths still require those host
services.
