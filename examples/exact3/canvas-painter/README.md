# Canvas painter

This is the experimental K port of exact-canvas-painter at fa6a2bcc.
The Rust crate remains the reference. See [coverage.csv](coverage.csv),
[evidence.json](evidence.json) and [research.md](research.md).

## Run

Use the pinned compiler and Lean checker in LASER and LASER_LEAN_CHECK.
Set LASER_CACHE_DIR and CARGO_TARGET_DIR to writable absolute directories.
For the oracle set RUST_TREE to the root of the pinned Exact3 checkout.
The lane environment supplies defaults for all five. The installed Rust
toolchain must match rust-toolchain.toml. Cargo runs offline and locked.

- `./check.sh build` verifies and builds K without reading a Rust tree.
- `./check.sh` builds, records and replays vectors, rejects mutations, runs
  the original and integrated test suites, and writes evidence.json. It
  also attempts both Wasm builds. Only the known LaserArena error on the
  full engine is recorded as a nonfatal failure.
- `./check.sh bench` prints nine raw paired batches for solid source-over
  after one warmup. It updates oracle/bench.csv.

The script writes its joined sources, libraries, generated bindings and
disposable test trees under `$CARGO_TARGET_DIR/canvas-painter-run` (S in
the evidence). CRATE denotes this directory. The separate dash subdirectory
is another port. The integration uses the original Rust dependent.

## Interface and ownership

| Public Rust item | K counterpart | Owner |
|---|---|---|
| canvas_list | cp_new, cp_begin and cp_translate without a unit | One fresh generation per call |
| Context, Context::new, size, with_dashes | cp_new, header words 1 and 2, cp_with_dashes | K initializes the generation and its roots. Caller lends raw words and supplies the unit |
| Context::add_image | cp_add_image | K validates source, dimensions and count, binds the handle and charges once |
| Context::translate | cp_begin, cp_translate, cp_abort, cp_collect | K accepts or rolls back all lists together and sets point and blur credit |
| RECORDING_POINTS | cp_POINTS | K charges held and newly generated geometry |
| CanvasError::{Malformed, Unsupported, Exhausted, Over}, Display, Error | status, detail words, cp_error and cp_display | K selects and formats the diagnostic. Rust supplies Op names and Debug quoting of source text |
| IMAGE_BYTES | cp_IMAGE_BYTES | K enforces the generation limit |
| Image { width, height, pixels } | dimensions and premultiplied RGBA8 loan, cp_sample_image | Host retains the decoded allocation for accepted handles and published shades |
| dashes, dashes::Stroke { path, shift, rectangle, caps, matrix, offset } | cp_cut packet | K provides mapped verbs and metadata until completion |
| dashes::Centreline { runs, dots }, Default, again | empty or populated contour and dot ranges, cp_duplicate, cp_again | K charges a second outline before reusing the immutable cut |
| dashes::Refusal::{Transitions, Exhausted}, From<Exhausted> | cut reply 1 or 2, cp_dashed | Unit reports refusal and K selects the corresponding callback error |
| dashes::Unpaired | nonzero accept reply | Supplied unit |
| dashes::Pattern, Pattern::cut | cp_cut and completion | Host dispatches to the opaque external trait object on request |
| dashes::Unit, Unit::accept | cp_accept and completion | K charges lengths and decides whether to retain the pattern |

## Calling the engine

A generation starts with at least 300 u64 words. Give the initialized
loan back intact on each call. The header layout is in types.lsrk.
K allocates persistent blocks, records their pointer maps, chooses loan
growth, and compacts live roots. The loan and external handles are
released on generation drop. Indices are u32 and byte totals are u64.

Call cp_begin once per callback and cp_translate for each list in order.
Start each list with an empty reply. Status zero completes that list.
On 1000 grow to cp_capacity and resume the same record with the same
reply. For a growth request from cp_begin, call cp_abort with retry set
before growing and restarting. On 1001 supply an accept reply, on 1002
supply a cut reply, and on 1003 clear the consumed reply and resume.
The packet layouts are in dashes.lsrk. These are internal typed exchanges
with a trusted binding. Recordings and image source bytes are untrusted.

For an ordinary error, read the diagnostic and call cp_abort with retry
clear. On success, export the chain rooted at word 22 in reverse link
order. Call cp_collect after either outcome and release pattern handles
for which cp_live is false. A trap discards the job with unknown charge.

The Rust adapter converts representations, lends storage, retains Arc
handles, calls the optional dash unit and publishes owned PaintLists. It
projects private counters into the unchanged unit tests. Geometry, paint,
sample evaluation, refusal and rollback run in K. The private dash test
double uses a host mutex for synchronization around its K counter.

There are 2,014 lines of local engine K. Scaffolding consists of 664 lines
under oracle/adapter and 1,127 lines in check.sh and the top-level oracle
Rust, Python, JS and K sources, including the two compiler reproducers.
Counts exclude vectors, mutation data, generated bindings, vendored code
and the separate dash port.
