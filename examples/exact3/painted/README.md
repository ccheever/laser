# Painted

Interface plan at the Exact3 pin. See coverage.csv for the implemented subset.
A snapshot supplies borrowed scene rows during a synchronous projection.
The caller owns the returned Rust values. A refusal discards scratch output.

| Rust | K boundary | Owner |
|---|---|---|
| Frame, Clip::{Unspecified, Unclipped, Rectangle} | painted frame bits and clip tags 0, 1, 2 | scene geometry, K clip choice |
| Accessible (node, role, level, name, platform_name, frame, takes_input, reachable, children), read_accessibility | painted_access | K tree projection |
| RoleDrawing (role, flags), Drawing (node, rectangle, paint, text, font, heading, colour, drawn_by_role, clip) | painted_draw | K selects facts and composes faces |
| Read (revision, accessibility, display, covered, owned), read | painted_read | K partitions paint order and reports refusal |
| Read::require_clips | painted_clips, painted_require | K validates all clip tags |
| Read::accessibility_text, display_text | painted_line, painted_ids | K orders and formats lines |

## What runs

Run `./check.sh` and `./check.sh bench` after sourcing the lane environment.
The scripts use scratch/cargo and a scratch copy of the workspace. The
recording pass redirects only calls at test sites to a recorder over the
stock crate. The integration pass restores the original test sources.
See evidence.json for the stock pixel mismatch retained in the adapter.

The input is preorder, with one 88-byte row per node and a UTF-8 pool.
scene.lsrk computes ancestry, frames and clips. projection.lsrk validates
the loan, joins text, selects heading or authored font, and writes the
forest and three ordered paint partitions. The caller retries capacity
refusal (-1) with fresh storage. A negative result of -2 minus length
publishes an error string. format.lsrk lays out both text views with
painted_line. K renders the clip refusal and the two ordered numeric
lists directly. K formats role and paint fields, floats and escaped strings in debug.lsrk and paint.lsrk. The Rust adapter supplies scene API facts,
the original immutable paint, heading and colour rows by node key, and
materializes the returned Rust collections. Only valid Snapshot trees
are in contract. A trap discards the whole projection.

Rust scaffolding totals 253 oracle lines, 52 benchmark lines and 366 Rust
adapter lines. The adapter generator has 26 Python lines and the
recording helper has 45 Python lines. The bridge reuses the original public type declarations.

The driver in oracle/run.py is 200 lines. The Wasm runner is 11 lines.
The replay helper adds 10 K lines and the private tests add 11. All counts exclude generated
bindings and generated vectors. The command exits with failure on the
pinned hidden fixture. The original pixel assertion and ignored browser
test are preserved.

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 002 supplies the unchanged base files.
