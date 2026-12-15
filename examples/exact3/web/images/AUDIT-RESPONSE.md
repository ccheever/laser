# Images audit response

The audit reviewed 7ed7c602af. The updated check uses compiler 335a4d45
and Rust 1.100.1. [Evidence](evidence.json) and the [report](REPORT.md)
separate the Rust comparison, replay, mutation and integration results.

## F1. Aspect ratio without a width or height

The old replay accepted M7, which changed the aspect-ratio wire ID
from 30 to 31. [The axis generator](oracle/axis.rs) now compiles 512
programs through stock Contract and asks Rust for CSS and HTML. They
cover every subset of seven sizing properties, literal or dynamic values
and the presence or absence of object-fit. The aspect-ratio-only case
has dimensions 12 by 34 and binding words 0,1,1,1,30,1. It must emit
`height:auto;`. [The fixture table](oracle/fixtures.tsv) includes empty
answers as well. The updated replay rejects M7 with exit 41. The named
fault run in `./check.sh seeds` requires a successful control build and a
failed assertion for the mutant.

## F2. Malformed SVG

K returns where Rust does not terminate on an SVG header with `>` at
an attribute-name position. Rust's scanner stops before that byte and
then restarts at the same offset. [Both reported inputs](oracle/svg-progress.tsv)
are committed. In `./check.sh vectors`, the pinned Rust decoder must print
a startup marker and still be running at the two-second timeout in each
isolated process. The three K arms require 2 by 3 for the first header
and absent dimensions for the second. These are progress tests, excluded
from the Rust equality totals. The [README](README.md) and
[coverage row](coverage.csv) record this intentional difference.

## F3. Asset traversal and field depth

The old replay accepted M9, which capped paths at 63. The stock
push_field_path helper now supplies [66 consecutive steps](oracle/depths.tsv).
Depth grows from 63 to 64 and remains at 64 on the next two attempts.
The replay compares both size and last field and now rejects M9 with
exit 41. This tests the helper directly. Reachability of that depth
through a complete Contract program remains unproven.

The [walk corpus](oracle/flow.tsv) now has 71 ordered results from
the original six programs and [65 added programs](oracle/programs.py).
These vary literal paths, suffixes, remote paths, case conversion,
conditionals, derived values, interpolation and record projections in
loops. The replay compares length and every byte in encounter order.
The million-case literal, value and path generators are separate tests.

The seven-byte M10 change is equivalent. A matching local prefix of
that length must end in a slash. Tests check `assets/`, `assets/x`,
a suffix on the prefix and a trailing slash. See
[mutation-survivors.tsv](mutation-survivors.tsv). JPEG SOF lengths
six and seven now also distinguish M1 in replay and the named fault run.

## F4. Reproducing the three test arms

The audit machine failed to link even a trivial K test with ld64.lld.
On Darwin the replay now obtains the SDK and compiler from xcrun and
uses a [clang driver](oracle/clang.py) that removes only
`-fuse-ld=lld`. Optimizations, sanitizer flags and the Pilot run remain
required. On Linux, `WEB_IMAGE_SYSTEM_LINKER=1 env -u RUST_TREE ./check.sh replay`
exercised the driver and passed all three arms. Darwin itself was
unavailable for verification.

## F5. Large asset files

A direct 4 GiB slice reproduced OverflowTrap. The native adapter now
lends bounded windows to K. K supplies JPEG continuation offsets, carries
the SHA-256 chaining words, pads with the full u64 length and creates
the published path. K accepts wide read completions and checks the
restat against the completed read. The host still needs memory for the
file. The generated ABI retains a u32 bound on each individual slice.

[Seven comparisons](oracle/wide.rs) exercise GIF and JPEG around 2^32
bytes, including a final SOF beyond that boundary and its truncated
prefix. [The hashing check](oracle/generated.rs) compares 4 GiB plus
57 bytes to the pinned sha2 implementation, using a repeated 1 MiB
buffer. [32 shorter cases](oracle/stream.tsv) check padding and splits
across block boundaries. `./check.sh vectors` runs both comparisons
and the three-arm tests for malformed requests and buffer limits.

## Remaining test file and ownership

The disposable linked build now passes borrowed syntax and schema
words to Contract's vendored K validator. It verifies all four original
image hint cases call cl_images_check_value and bypasses that binding
in the invalid case to test the guard. `./check.sh linked` also runs all
five root asset cases and the per-binding bypass trials. The check
compares original test sources to the pin during evidence assembly.
Both test files are replayed at rung 1. No Contract source lines count
toward this group's coverage.

All eight base files are checked against snapshot 006. The plan and
Contract sources are byte-checked against the other groups' copies.
No generated K needs a Rust checkout. The sampler uses one unchanged
control per implementation file and seed 41. See the report for the
sample counts and the full-suite failures that keep rung 3 open.

## Additional sampled faults

Two changes to img_dims passed the first sample. Disabling the check
for a single opening angle bracket allowed an out-of-bounds read.
The replay now checks both `<` and `<s`. Returning immediately on any
WebP signature skipped the SVG fallback on an unsupported chunk.
Rust returned 5 by 6 on `RIFF1234WEBPjunk<svg width=5 height=6>` and
no dimensions when the width was zero. Both cases are now in
test_web_images_window. Evidence assembly rebuilds the unchanged
control and each surviving candidate against the final tests before
counting a refusal.

Two more sampled changes affected web_assets_advance. The job limit
test now submits an otherwise valid eleven-word row and requires
refusal without changing the serial or operation. On the full row it
accepts the largest u32 metadata completion but requires the read
counter to remain zero. The large-read test separately requires that
counter to retain a 4 GiB read across restat and commit.
