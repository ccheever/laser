# SVG group handoff

The five SVG rows reopened for the shared service audit now meet
rung 3. They cover 1,063 assigned lines in mod, filter, shape,
length and transform. Path retained its 19 lines at rung 3.
All six rows are complete. No row stops at rung 1 or 2, and no
row has independent rung 4 review. No separate test file was
assigned. See [coverage.csv](coverage.csv), the [interface](README.md)
and [lead notes](NOTES.md).

## Checks

The [group run](evidence.json) uses Exact3 fa6a2bcc, K 3214567e
and rustc 1.100.1. The joined library verified with Lean for native64
and wasm32. Each target had 9,531 approved sites and 4,238 checks
retained at runtime. A second build pointed at a nonexistent Rust
tree reproduced the joined source, generated sibling, static archive
and Wasm byte for byte.

| Check | Result |
|---|---|
| Rust and K overlay output | 2,123 identical records including 41 supplemental records |
| Portable fixed vectors | 2,082 replayed in the core K suite |
| K replay and imported client | 101 core tests and 10 client tests passed on O3, ASan with UBSan, Pilot and Node Wasm |
| Generated parser inputs | 1 million each for 16 entries plus shapes and diagonals |
| Additional typed inputs | 1 million each for dashes, origins and filter arguments |
| Seeded changes | 101 of 101 refused on the current replay |
| [Changed K module](oracle/published.json) | 40 of 40 refused, no timeouts |
| Bypassed bindings | 93 of 93 detected, including 34 nonzero exits |
| Unmodified exact-kernel-style tests | 153 passed on stock and 153 with K |
| Unmodified exact-svg-file tests | 30 passed on stock and 30 with K |

The default check covers the SVG overlay and its provider adapters.
The 41 supplemental records exercise live theme, color, filter,
segment and viewport services through native Rust. The portable
client separately tests the shared imports, web link state and
malformed ranges. The earlier four sweeps are historical. The
repository check passed 22 cap tests, issue formatting and
validation of 2,549 references across 337 LLP documents and
the surrounding source tree.

The [benchmark](baseline.json) used nine paired samples.
Transform-origin parsing and CSS took 179.93% longer through K,
and ordered fallbacks took 16.06% longer by paired median.
Median peak RSS was 2.25 MiB for K and 1.50 MiB for Rust on
both workloads. The Rust control changed by +40.14% and −17.68%
respectively. These measurements include substantial host variation.
See [research.md](research.md) for methodology and earlier failures.

## Integration status

The parent command `./check.sh combined` stopped before the library
build at oracle/groups.py line 25.

    assert sorted(assigned)==sorted(r["rust_path"] for r in csv.DictReader(table)), name
    AssertionError: storage

Storage's coverage file has only a header. The group run stages
the 12 assigned rows from the crate ledger in a scratch copy.
The parent overlay installer also ran independently in scratch.
Its SVG example reproduced the original vectors and checked the
supplemental records internally. In that workspace the 153 style
and 30 SVG-file unit and integration tests passed with all installed
group adapters. The parent ledger and crate-wide checks remain open.

The lead notes request inclusion of fifteen frozen records in the
shared selector and full u8 segment coordinates for constructed
dimensions. The local join selects the original declarations,
and the SVG adapter sends segment requests to ks_env_measure.
The calculation owner handles fallback text before the shared
numeric resolver runs. Registry lifetimes and dynamic row conversion
remain with their owners. No SVG source row waits for another
publication. Host allocation exhaustion and near-u32::MAX buffers
remain untested.
