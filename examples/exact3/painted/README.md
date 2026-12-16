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
The normal suite skips the hourly browser comparison. See the separate run below.

Paint order uses one K-owned Arena[u32] for a full projection. A stable
bottom-up merge orders row indices by parent and signed rank. Root and
tie order are structural. First-child and sibling links turn this result
into one iterative preorder, reused by the three output passes. The
scratch requirement is 3n + 1 words for n rows. An allocation failure
returns -4294967298, outside the domain error range. The adapter calls
Rust’s allocation error handler. Ancestor queries still depend on tree depth. NaN clip operands
follow Rust min and max. The low byte of the first row's flags carries
the signed-zero tie mode in bit 1. The native adapter sets it on arm64.
The x86-64 mode selects the right operand on a zero tie.
oracle/zeros.rs probes the target at runtime. The separate translated
Linux x86-64 run is recorded in oracle/linux-x86_64.json. Fixed fixtures have this bit
clear and the private tests exercise both modes. A present font size with all bits set is carried
as a quiet NaN because the transport reserves all ones for absence.

## Field transport

The overlay packs handles in place of nonempty labels, names and text.
K selects fields, inserts separators and emits the structure. The
adapter expands each chosen handle using painted_part in raw or Debug
mode. None and Some("") remain distinct. Snapshot rows, the number of
fields, the order arena and the compact structural result still have
u32 limits. The stock oracle uses the original direct encoding for its
small fixtures so their expected bytes stay independent of handles.

The loan length is a u32. Empty text stays empty. The template contains
only grammar bytes and nine-byte handles beginning with @. The grammar
has no literal @. The adapter scans the template once and never rescans
expanded data. It lends up to four bytes first and up to 65,536 bytes
thereafter, ending at a UTF-8 boundary. For quoted pieces it removes the
two temporary framing quotes. K already wrote the outer pair.

The normal check exercises multi-window text, including a four-byte
scalar, escapes and handle-shaped data. For the separate 64-bit probe,
set out to the absolute directory containing the generated ABI after
the full check. Run one probe at a time with room for both input and
output. The commands and result are recorded in oracle/large.json.

    LANE_ABI="$out/painted.rs" rustc --edition=2021 -O oracle/large.rs -Lnative="$out" -lstatic=painted -o "$out/large"
    "$out/large"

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

The full check runs fixed cases, generated comparisons, integration
and mutation checks before linking the Wasm suite. A failed link still
fails the command and leaves the earlier evidence available. K-only
builds require both native and Wasm output.

For each changed implementation, run the probe from this directory.

    kmutate FILE.lsrk --root . --jobs 2 --seed 1 --max 40 --fast 'python3 -B oracle/fast.py' --run 'python3 -B oracle/replay.py'

The first failing fixed case stops the fast replay. Unresolved samples
go to the full Wasm replay. The named list in oracle/mutations.tsv uses
the same fast probe with a three-arm fallback. The driver checks its
compiler, joined suite and input hashes before reusing oracle/faults.json.
Remove that file in a disposable copy to force a fresh named run.
oracle/sweep-inputs.json records the original compiler and replay inputs
for the independent samples. The check verifies the recorded digest,
each sampled source and its raw TSV. Older samples retain their original
join and compiler provenance.

The raw runs predate some guard tests. In oracle/rechecks.tsv each
surviving change is paired with the test that subsequently caught it or
a reference to mutation-survivors.tsv. A repeated operator can occur at
several positions on one line. Each matching position was checked.

## Additional target and browser runs

For native Linux use the ordinary command with the same prerequisites.
For a cross run, set CARGO_BUILD_TARGET, the target-specific Cargo
LINKER, RUNNER and RUSTFLAGS (static CRT), EXACT3_TARGET_CC and
EXACT3_TARGET_DESCRIPTION. Use single executable paths for the linker,
runner and C compiler. The runner must see the copied workspace and
output directories at the build paths. The compiler must accept C11
and llvm-ar must be on PATH. Run ./check.sh. Cargo and the direct
probes use the same runner. The K-only builds, Lean checks, three-arm
tests, fault checks and Node run on the build machine. oracle/cross.py
also compiles every fixed test and all eight signed-zero comparisons
as target executables. See oracle/linux-x86_64.json for the run on
translated x86-64 Linux.

The hourly check uses a local Bun, Chromium and the pinned playwright-core
directory. Set PLAYWRIGHT_CORE to that directory, and CHROME if needed.
Run python3 -B oracle/browser.py on the build host after the normal
check with the same output directory. The original test compares the DOM
to scene clips without calling painted. Its companion test sends the
same BORDERED snapshot to stock and K and compares the complete Read
and both text views. See oracle/browser.json.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and generator, excluding bench | 894 |
| Benchmark | 52 |
| Rust adapter | 522 |
| Python adapter including embedded Rust | 126 |
| Python harness, replay and entry probe | 669 |
| Wasm runners | 27 |
| K replay and private checks | 304 |

## Recorded run

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1 (20ddd0171 2026-11-25) ran on macOS-27.0.1-arm64-arm-64bit.
The Rust reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The check replayed 176 Rust vectors and
25 private cases through all three test arms
and Wasm. All 49 hand-selected faults were refused.
The separate kmutate runs refused 259 of 267 changes initially.
Follow-up tests caught 6 more. The remaining 2 are equivalent.
The negative controls detected 5 early returns and the same number of stock-body substitutions.

| Generated comparison | Inputs |
|---|---:|
| read | 1,000,000 |
| read_accessibility | 1,000,000 |
| accessibility_text | 1,000,000 |
| display_text | 1,000,000 |
| require_clips | 1,000,000 |

The mutation samples for scene.lsrk, projection.lsrk and painted_parts.lsrk used the compiler above.
The unchanged implementations retain their samples from
91ed8193ec878057442a32463ff2c33e4a7b57be. The full hand-selected
mutation suite ran with the current compiler.
The 2 supplemental tests in oracle/guards.lsrk are included on every arm and Wasm.

| Children | Rust read ns | K painted_read ns |
|---:|---:|---:|
| 1,000 | 625,042 | 143,625 |
| 4,000 | 2,916,584 | 438,541 |
| 16,000 | 13,870,875 | 1,807,500 |
