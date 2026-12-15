# GPU painter audit response

The review covered the painter at aa1a78cb3. These changes address F1–F6
and the runtime bypass. The [coverage ledger](coverage.csv) retains three
partial source files. The highest claimed rung is 2. A new independent
audit remains with the coordinator.

## F1. Maximum blur charge

Commit 4712bb2f4 added the five failing examples in
[the audit cases](oracle/boundaries/audit.lsrk) before the implementation
changes. All five failed on the old K in native, sanitizer and Pilot.
`gp_blur_samples` now returns availability separately from the u64 output.
For the 5e9 rectangle at (-10,-10) and sigma zero, 4294967289 by
4294967291 returns Some(u64::MAX). Increasing the width by one returns
None. Geometry mode 19 uses Rust's actual Option result. The public Rust
probe also compares both outcomes through the adapter.

## F2. Rotation, radius and Gaussian math

Removed the private approximations. The committed shared code supplies
`base_sincosf`, `base_hypotf` and `base_exp`. The two angle regressions
use bits 0x3b1b2970 and 0xd355a117. The finite radius returns 0x3fb50aea,
and the artificial quarter arc with [infinity, NaN] charges 11236.
[The math reference](oracle/math/Cargo.toml) locks libm 0.2.16.
[The generated tests](oracle/generated.rs) compare 200,000 inputs per
function for sine, cosine, hypot and exp, preserving signed zero and
comparing NaNs by class. The platform comparison in evidence.json
records differences and maximum ULP distance separately. The rotation
vectors use sincosf and the private Rust weight oracle substitutes
libm::exp at its sole exponential call.

## F3. Descending edges

The strip rasterizer collects edges, performs stable bottom-up merge
sorts and compacts duplicate cut values after sorting. Each sort takes
O(n log n) comparisons and O(n) scratch. This removes insertion shifts.
The scan still checks pairs of overlapping edges for crossings.
`growth` in oracle/generated.rs checks all mask words at 2,000, 8,000 and
20,000 descending edges and records both times. Rust rasterize includes
flattening. K receives the already flattened contour. The timing is a
growth observation on a shared host, with no speed threshold.

## F4. Refusals, mutations and rerunnable file comparisons

The full check discovers every [boundary file](oracle/boundaries),
requires a nonempty three-arm result per file and runs the following
negative controls. A compile error alone cannot satisfy these controls.

| Audit case | Observable result and control |
|---|---|
| M1 | Mode 19 accepts sigma 2^20 and refuses 2^20 + 1. The strict comparison fails. |
| M2 | Mode 19 distinguishes the full u64 charge from overflow. Removing the guard fails. |
| M3 | Mode 7 pins the half-sigma coverage floor. Changing the inclusive comparison fails. |
| M4 | The old exponential cutoff is gone. Mode 22 compares the complete array at sigma 0.09 and rejects a zeroed tail. |
| M5 | Mode 20 uses a 45-degree corner and width 2. Limit bits 0x3f8a8bd3 and the preceding float distinguish miter and bevel. A strict comparison fails. |
| M6 | The EXGL fixtures include a range ending at the text length. Refusing equality fails. |
| M7 | Mode 21 clips a rectangle whose first side is a collinear quadratic. Treating it as linear changes the state tag. |
| M8 | The private subdivision test starts the same nonflat curve at depths 17 and 18. Stopping at 17 changes the point count and remaining credit. |
| M9 | The copy replay tests 4095 + 1 and 4096 + 1. A 4095 limit rejects the valid job. |
| M10 | The handle test covers MAX-1 plus 1 and plus 2. Removing the overflow check fails. The Rust suite also runs the expected overflow panic. |

The four requested per-file differentials can be replayed independently
from committed Rust answers using `python3 oracle/mutations.py NAME`.
The full command regenerates the answers from the pinned Rust tree.

| NAME | Rust producer and compared values |
|---|---|
| clip | oracle/geometry.rs modes 4, 5, 11, 12 and 21 compare scissor and mask application, state words, save and restore. |
| destination | oracle/main.rs compares all 26 operator predicates. Also run NAME copies for 30 cases from oracle/copies.rs covering regions, groups, budgets and refusals. |
| resources | oracle/engine.py joins the stock observer for pipeline selection and 64 blur offsets. Also run NAME bindings for oracle/resources.rs with eight creates, 37 pipeline descriptors and 24 release sequences. |
| stroke | oracle/geometry.rs modes 2 and 20 compare 57 expansions, including both open and closed paths, style choices, exhaustion and remaining credit. |

The separate kmutate sweep used the command in [README](README.md) on
every top-level implementation file. It tested each unchanged copy
first, then up to 40 faults per file with the default seed. The command
joins the copied source, retains code reachable from the selected tests,
compiles with Lean and forced checks and replays committed vectors and
boundary cases. Record-only types.lsrk had no eligible sites. Shared
immutable dependencies and test code are outside this sample.
[Per-file counts](oracle/mutation-counts.csv) and [individual
outcomes](oracle/kmutate.tsv) record 891 seeded changes, 864 refusals,
zero timeouts and [27 equivalent survivors](mutation-survivors.tsv).
This sample is separate from the negative controls in check.sh.

## F5. Public operations and adapter bypass

[Geometry adapters](oracle/adapter/geometry.py) now call K for
Transform::map_point, Transform::clip_to_device, box_pass, RowSpan::at
and SparseStripMask::coverage. Modes 23–26 cover the mapping, clipping,
strided box pass and span boundaries. The host lends one Rust span at
a time during the binary search. K updates the search bounds and reads
the selected coverage byte. A missing span returns zero.

[The bypass check](oracle/bypass.py) runs the same assertions on stock
Rust and the adapted API. Test bindings record calls only after a K
function returns successfully. It also runs the crate's internal tests,
including ignored ones, with traced bindings. The required lists persist
if an adapter call is removed. Every binding mentioned in the adapted
source must have been observed. Returning default answers fails the
value assertions or the required-call check. Restoring blur, clip, stroke,
gpu_blur and raster from stock Rust in a disposable copy preserves the
answers but loses 12 required calls. The check requires that exact loss.

Rust still assembles typed batches, holds dynamic objects, forwards
replies and yields during polling in gpu.rs. It retains bitmap loans,
cache objects and rasterizer dispatch in glyph.rs. It marshals tile and
glyph queues and owns Step and Frame storage in encode.rs. These three
rows remain partial. No serde derives provide codec behavior.

## F6. Generated EXGL comparison

[The seeded generator](oracle/generated.rs) compares 1,200,000 v3
encodes and 1,200,000 v1–v3 decode attempts with Rust. It varies text,
nested line, run and glyph counts, float bits and flags. Faults include
truncation, invalid UTF-8, count overflow, magic and version changes,
nonfinite values, trailing bytes and bit flips. It compares document
words or exact public errors and reports the first mismatching case.
The 318 fixed vectors still run in three native arms and Wasm.

## Reproduction and limits

[check.sh](check.sh) takes its tools and trees from the environment.
Cargo artifacts come from its JSON output. The check records the
compiler pin, executed rustc version, Rust revision and host. It checks
vendored base files byte for byte against snapshot 006 and rebuilds
all five libraries. The standalone K build uses no Rust tree.

See [evidence.json](evidence.json) and [research.md](research.md) for
measurements. The six remaining GPU failures occur at adapter discovery
in both stock and adapted Rust. The wire comparison stops before GPU
execution. Metal examples, device-specific memory tests and GPU pixels
remain unverified on this host.
