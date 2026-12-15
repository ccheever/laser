# Color port observations

The hue slice matched 32,768 Rust returns bit for bit. Removing equality
from the longer arc's nonpositive branch failed test_color_hue_arcs in
all three arms. Lean approved 4/4 sites with that test included. K owns
the adjustment, with no allocations. This tiny check says little about
mixing cost. The baseline below will measure a complete path.

## Recovered build failures

The stock workspace command failed offline with
`failed to get ibex-bc as a dependency of package exact-js-ibex` and
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
oracle/reference.py copies both unchanged crates and extracts their lock
entries plus libm and the workspace release profile. This ran 22 tests.
The initial archive build failed with `ar: illegal option -- D` and
`ar rcsD failed (exit status: 1)`. Compile the emitted C directly.
A standalone link first failed with `Unknown attribute kind (105)`
(LLVM 22 Rust bitcode versus Apple LLVM 21). Using Rust thin LTO as in
the release profile resolved it.

The copied keyword dispatch from examples/color checks full spellings
after the hash. All 148 lower-case, upper-case and suffixed variants
matched Rust parse. The shorter comparison path uses immutable literal
data and no per-key allocation. The first red test failed after changing
its low byte. Full parse including UTF-8 checks is a separate step.
