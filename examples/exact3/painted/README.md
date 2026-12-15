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

Run `./check.sh` and `./check.sh bench` after sourcing the lane environment.
The scripts use scratch/cargo and a scratch copy of the workspace. The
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

Scaffolding totals 333 Rust oracle lines, 52 benchmark lines and
413 Rust adapter lines. The adapter generator has 26 Python lines,
the recording helper has 45, and oracle/run.py has 200. The Wasm
runner has 11 lines. The replay helper has 10 K lines and private
tests add 57. Counts exclude generated bindings and generated vectors.
The bridge reuses the public Rust type declarations. The command
returns failure on the pinned hidden fixture. The original pixel
assertion and ignored browser test are preserved.

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 002 supplies the unchanged base files.
