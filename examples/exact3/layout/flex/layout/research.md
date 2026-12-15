# Layout research

## Saved independent columns

[observed] The [saved-column driver](oracle/layout-samples.csv) makes
40 passes over 24 columns with 1, 4, 32 or 65 children, changing one
row or an entire suffix. Some old tails have an offset different from
the new cursor. It clones the held list and drives each frame through
check, placement and finish. The checksum covers source order, every
child offset, final height and last baseline. The matched comparator
uses the original Resume over K geometry and alignment. Four warmups
precede 20 rotating paired rounds.

[observed] K took 2.632 times the shipping time at the median, with
middle ten 2.437 to 2.736. Against the matched implementation the ratio
was 1.544 with middle ten 1.533 to 1.593. Repeating Rust shifted the
median by −1.37%. The frame took 128 bytes in Rust and 120 bytes in the
adapter. Both borrow the API's child list and use row backing space.

[observed] The [whole example](oracle/layout-edges.csv) linked the
previous groups and this reuse implementation. Median elapsed ratio
was 1.784 with middle ten 1.699 to 1.971. Rust control shifted by +5.47%.
Peak RSS medians were 4,096,000 and 4,202,496 bytes. The binary grew
from 948,368 to 999,488 bytes. These measurements are not an isolated
test of resume throughput. Retain shipping Rust.

[hypothesis] Asking K which row to decode first would avoid projecting
up to three placements on each call. A contiguous loan could also let
K scan the eligible span without trading away the one-row budget. Check
this when profiling the integrated job. The equal-cursor shortcut must
preserve sharing of untouched list chunks.

[observed] The first partial graph join exposed an undeclared
la_graph_pair. Joining the existing graph lifetime source resolved both
the name error and a downstream Lean error. No record changes were
needed. The lane excludes independent reviewers.
