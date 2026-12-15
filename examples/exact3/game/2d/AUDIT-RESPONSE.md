# Response to the third independent game/2d audit

The reviewer returned **VERIFIED WITH GAPS**. The coordinator reserved
the atlas decision for the freeze. The previous responses remain in
the history at 45fc6467b and bd6fabd56. The original Rust tree and
shipping build are unchanged.

## 1. Discarding the colour after calling K

The F2 wrapper preserved the arguments and call counts. Passing the
result to `black_box` satisfied the old check even though the returned
pixel came from Rust. The new [profile driver](oracle/atlas_profiles.py)
extracts the live wrapper and the original Rust methods, then constructs
a second wrapper with that fault. It changes the binding in the isolated
driver only. After each successful native call the driver can replace
the result with 0x9582da41. It checks one call per wrapper, verifies the
ordinary answers and requires all four live cells to propagate the
substitution. The fallback must still give Rust's original pixel. These
checks run in each of the three arithmetic configurations below.

I also inserted the fault into the live wrapper in scratch. The driver
exited 1 with “Atlas::colour did not propagate g2_colour for cell 0,
injected=true”. The [MIR check](oracle/adapter/flow.py) now excludes
black_box arguments when looking for a use in every library caller.
An isolated good wrapper passed. Its faulty copy produced “discarded K
answer” for g2_colour. Removing the g2_cells call (F3) still breaks
the required binding set. A local use does not prove arbitrary
downstream influence. Runtime substitutions also cover rekey_y, both
HUD validators and HudAnchor::place. Per-case traces, actual call
counts, bypass controls and the original suites check different facts.

## 2. Atlas arithmetic and refusal arguments

At abea54295 the new oracle reproduced the mismatch before the K fix.
For dimensions [u32::MAX, u32::MAX], grid [1, 1] and empty RGBA, the
adapter panicked on multiplication. The pinned method compiled with
`rustc -O` returned E0200(4294967295,4294967295,18446744039349813252,0).
K now calculates the wrapped byte count and supplies it to the refusal
sink. Checked arithmetic returns the original multiplication panic.
The tests include a product wrapping to zero, wrong grid and byte
count together, and colour indices that wrap into the image.

There are two distinct optimized builds. The audit used standalone
`rustc -O`. In the pinned game/Cargo.toml, [profile.release] explicitly
sets overflow-checks to true. The driver tests the pinned methods with
plain rustc, rustc -O, and rustc -O with overflow checks enabled. In the
last case it also compares the reported input with the actual linked
`cargo build --release --offline --locked` game library. The stable
compiler rejects `cfg!(overflow_checks)` with E0658. The overlay verifies
the workspace setting and supplies the checked flag for both of its
profiles. The standalone driver supplies the corresponding setting for
each invocation. Arbitrary external Cargo overrides are outside this check.

Atlas::flat now truncates the count to u32 before the ceiling operation.
The pixel lookup still sees the accessible prefix of the original
palette, including the last partial row. Tests cover counts immediately
below, at and above 2^32. They pass the full count and a small prefix,
without allocating 16 GiB. A separate guard exercises 0xfffffffc bytes
and the next pixel. A single borrowed byte window remains limited to u32.
These are 64-bit host comparisons. Running the K tests on Wasm does
not test a 32-bit Rust host's usize overflow.

## 3. Vendored providers

I refreshed game/asset/arrival.lsrk and game/asset/record.lsrk at
10161437a. Neither enters the 2D join. The stale-base table has no
game/2d entry. The base text copy matches both snapshots 005 and 006.

## Scope after the audit

The third reviewer found no surviving K edit among the twelve new
mutants. The second-round min/max fix and the HUD fallback check
remain enabled. The [report](REPORT.md) gives current local results
and the mutation accounting. The reviewer ran on Linux x86-64 with
an earlier compiler. The coordinator reported that the third check
passed. My update 6 measurements are on macOS arm64.

K now requests each stationary arrival pair and orders and sizes its
packets. The waiting page test compares the bytes against the original
Rust fixture loop. Rust still runs the external scene and GPU encoder
and publishes page memory. Browser execution and pointer handoff are
untested. Custom text borrows the K-prepared glyph rows on subsequent
layouts. The [coverage table](coverage.csv) and [blockers](BLOCKERS.md)
identify the remaining Rust owners.

The clean run at fcf2da58b verified the corrected paths in both
native page configurations with a GPU available. The original
2D and tiles suites had no device or Bun omissions. I restored the
local complete ratings for atlas.rs and examples/particles_wasm.rs.
Only the coordinator can assign rung 4. The text and picture
owners remain partial. The build with RUST_TREE unset and the full
check left the archive manifest unchanged.
