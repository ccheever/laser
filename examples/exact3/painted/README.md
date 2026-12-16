# Painted

Interface at the Exact3 pin for the default desktop build.
A snapshot supplies borrowed scene rows during a synchronous projection.
The caller owns the returned Rust values. A refusal discards scratch output.

| Rust | K boundary | Owner |
|---|---|---|
| Frame, Clip::{Unspecified, Unclipped, Rectangle} | painted frame bits and clip tags 0, 1, 2 | scene geometry, K clip choice |
| Accessible (node, role, level, name, platform_name, frame, takes_input, reachable, children), read_accessibility | painted_access | K tree projection |
| RoleDrawing (role, flags), Drawing (node, rectangle, paint, text, font, heading, colour, drawn_by_role, clip) | painted_draw | K selects facts and composes faces |
| Read (revision, accessibility, display, covered, owned), read | painted_read | K partitions paint order and reports refusal |
| Read::require_clips | painted_clips, painted_require | K validates all clip tags |
| Read::accessibility_text, display_text | painted_text, painted_line, painted_ids | K orders and formats lines |

## What runs

Run `./check.sh` and `./check.sh bench` with the environment below.
The scripts use a scratch copy of the workspace. The
recording pass redirects only calls at test sites to a recorder over the
stock crate. The integration pass restores the original test sources.
See evidence.json for the stock pixel mismatch retained in the adapter.

The input is structural preorder with a UTF-8 pool and 100 bytes
per node. The adapter lends raw fields, cover roots and colour rows.
catalogue.lsrk contains the pinned role, control and colour spellings.
scene.lsrk derives roles, signed sibling order, cover, authored inertness,
eligibility and frames. projection.lsrk computes clips, joins text,
selects heading or authored font and writes the forest and three ordered
paint partitions. Immutable Paint, Heading and TextColour values are
referenced by node key. Only valid applied snapshots are in contract.

The caller retries insufficient capacity (-1) with fresh storage.
A negative result of -2 minus length publishes an error string. A trap
discards the entire output. For the two text views the bridge packs
node fields and child boundaries. painted_text tracks depth and display
phases, and writes through painted_line, debug.lsrk and paint.lsrk.
No Debug or colour diagnostic strings cross the input boundary.

The bridge reuses the public Rust type declarations. The integration
command checks the unmodified stock suite and the overlay separately.
They must agree on counts, failure names and the hidden pixel assertion.
The ignored browser test stays ignored.

Paint order uses one K-owned Arena[u32] for a full projection. A stable
bottom-up merge orders row indices by parent and signed rank. Root and
tie order are structural. First-child and sibling links turn this result
into one iterative preorder, reused by the three output passes. The
scratch requirement is 3n + 1 words for n rows. An allocation failure
returns -2. Ancestor queries still depend on tree depth. NaN clip operands
follow Rust min and max. The low byte of the first row's flags carries
the signed-zero tie mode in bit 1. The native adapter sets it on arm64.
The x86-64 mode selects the right operand on a zero tie.
oracle/zeros.rs probes the target at runtime. The separate translated
Linux x86-64 run is recorded in oracle/linux-x86_64.json. Fixed fixtures have this bit
clear and the private tests exercise both modes. A present font size with all bits set is carried
as a quiet NaN because the transport reserves all ones for absence.

The K interface uses u32 lengths for each loan. Growth and expanded
output estimates saturate at u32::MAX so a doubling step cannot request
2^32 elements. The bridge still requires each packed loan to fit.
Oversized fields would need streaming across calls. A conversion or
allocation can fail for such data.

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Set K_PIN to the compiler revision and EXACT3_PIN to the Rust workspace revision.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 007 supplies the vendored base files.

Each check runs refresh.py against the checkout's shared base directory.
For a standalone copy, set EXACT3_BASE_K to that directory. Each check
rebuilds the string Debug escape intervals for every Unicode scalar and
compares them to K. The generated examples link the emitted static library
and compare it with the unmodified Rust crate before the overlay runs.
The overlay also injects early returns one entry at a time. The trace must
diverge or an original assertion must fail. See evidence.json for the
individual probes. Generated data and compiler bindings are excluded
from the following counts.

Use separate CARGO_TARGET_DIR values for simultaneous checks of
different packages. Cargo can replace a dependency while rustdoc from
another workspace still needs it. The drivers leave the checkout unchanged. They print the path of each
new report under \`$CARGO_TARGET_DIR/exact3-proofs/painted/\`. The committed
\`evidence.json\` and \`bench.json\` record the reviewed run. Without
CARGO_TARGET_DIR the driver creates a private temporary directory.
The K-only path needs no rustc or reference tree.

To check runtime entry coverage, set CARGO_TARGET_DIR and run
`python3 -B oracle/trace.py`. The probe instruments a disposable Wasm
copy, runs all committed tests, and fails if a local implementation
function was never entered. The release build has no instrumentation.

Use kmutate for each implementation file in this directory.

    kmutate FILE.lsrk --root . --jobs 2 --seed 1 --max 40 --run 'python3 -B oracle/replay.py'

The probe joins the copied sources, runs the committed vectors and private
tests in Wasm and checks the number called. See oracle/kmutate for the
raw runs and oracle/mutations.tsv for the separate three-arm fault suite.

The raw runs predate some guard tests. In oracle/rechecks.tsv each
surviving change is paired with the test that subsequently caught it or
a reference to mutation-survivors.tsv. A repeated operator can occur at
several positions on one line. Each matching position was checked.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and generator, excluding bench | 844 |
| Benchmark | 52 |
| Rust adapter | 426 |
| Python adapter including embedded Rust | 126 |
| Python harness, replay and entry probe | 447 |
| Wasm runners | 27 |
| K replay and private checks | 281 |

## Recorded run

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1 (20ddd0171 2026-11-25) ran on macOS-27.0.1-arm64-arm-64bit.
The Rust reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The check replayed 176 Rust vectors and
21 private cases through all three test arms
and Wasm. All 48 hand-selected faults were refused.
The separate kmutate runs refused 235 of 240 changes initially.
Follow-up tests caught 3 more. The remaining 2 are equivalent.
The negative controls detected 5 early returns and the same number of stock-body substitutions.

| Generated comparison | Inputs |
|---|---:|
| read | 1,000,000 |
| read_accessibility | 1,000,000 |
| accessibility_text | 1,000,000 |
| display_text | 1,000,000 |
| require_clips | 1,000,000 |

The mutation samples for scene.lsrk and projection.lsrk used the compiler above.
The unchanged implementations retain their samples from
91ed8193ec878057442a32463ff2c33e4a7b57be. The full hand-selected
mutation suite ran with the current compiler.
The independent Wasm mutation replay also runs 2 supplemental checks in oracle/guards.lsrk. These are excluded from the three-arm count.

| Children | Rust read ns | K painted_read ns |
|---:|---:|---:|
| 1,000 | 761,708 | 163,292 |
| 4,000 | 3,745,833 | 515,208 |
| 16,000 | 100,531,417 | 5,269,375 |
