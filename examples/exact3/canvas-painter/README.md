# Canvas painter

This is the experimental K port of exact-canvas-painter at fa6a2bcc.
The Rust crate remains the reference. See [coverage.csv](coverage.csv),
[evidence.json](evidence.json), [research.md](research.md) and the [audit response](AUDIT-RESPONSE.md).

## Run

Use the pinned compiler and Lean checker in LASER and LASER_LEAN_CHECK.
Set LASER_CACHE_DIR and CARGO_TARGET_DIR to writable absolute directories.
For the oracle set RUST_TREE to the root of the pinned Exact3 checkout.
Use RUSTUP_TOOLCHAIN=1.100.1 and supply the full K and Exact3 commit
hashes in K_PIN and EXACT3_PIN. The checker reads those values from the environment on every run.
It also records the compiler binary digest and the output of rustc --version.
Cargo runs offline and locked with release LTO disabled so standalone Rust
programs can link the libraries on either host. Keep the repository's
sibling base/snapshot directory in the checkout. Each build compares every
vendored base file byte for byte with the latest snapshot.

- `./check.sh build` verifies and builds K without reading a Rust tree.
- `./check.sh` builds, records and replays vectors, rejects mutations, runs
  the original and integrated test suites, and writes evidence.json in scratch. It
  requires the solid and full Wasm modules to build and runs both in Node.
  Each Laser test invocation checks the version 2 report against the names
  in its file. CP_TEST_JOBS defaults to one and controls concurrency only
  for the independent fixed engine mutations, capped at two jobs.
- `./check.sh bench` prints nine raw paired batches for solid source-over
  after one warmup. It writes bench.csv in scratch.

The script writes its joined sources, libraries, generated bindings and
disposable test trees under `$CARGO_TARGET_DIR/canvas-painter-run` (S in
the evidence). The tracked evidence and benchmark are snapshots. No
checkout files need to be writable. CRATE denotes this directory. The separate dash subdirectory
is another port. The integration uses the original Rust dependent.

## Reference answers

Cargo identifies the Rust libraries through its JSON artifact messages.
The original Rust tests run against the pinned Rust tree and a disposable
copy with the K binding. A separate scratch copy uses Rust libm 0.2.16
for the painter math behind the vectors. The math probe compares each K
result with libm and reports differences from platform std separately.
NaNs compare by class. All other float words, including signed zeros,
compare by bits. Paint lists use ordered command signatures and sampled
shader outputs, so different lists can in principle have the same signature.

The check regenerates the committed Unicode escape table with the pinned
Rust toolchain and checks K string quoting on every Unicode scalar.
Seeded recordings, callbacks and image names pass through the binding
and the Rust reference. A second generator installs real images, exercises
drawImage, transformed patterns and all three gradient kinds, and compares
the ordered paths and sampled shader output. One in 32 inputs also gets a
full 8 by 8 sample grid when it paints a shader. The drawImage regression
checks point exhaustion in one callback with 1,100,000 draws.
The [float comparison](oracle/float.rs) goes through two consecutive
callbacks on each of one million fresh contexts. It compares command
fields and paths directly, plus every shader channel over the 7 by 9
canvas and at four distant coordinates. The [input generator](oracle/float_inputs.rs)
sweeps every operand of each fixed record and each slot of representative
variable-length records through both signed zeros, both infinities, NaN,
the smallest subnormal and the largest finite value of each sign.
The [private comparison](oracle/parameters.rs) checks a further million
gradient offsets, colors, angles and dither values. It checks final samples
for valid color inputs. The [revision comparison](oracle/revisions.rs)
checks K against the original Rust definition for one million paints,
including cache reuse, refusals, duplicate stops and removals.

The observation build discovers nine public functions and trait methods,
two Shade implementations and the internal publication and collection
steps. For each it compares the ordinary result to stock Rust, counts
completed K calls, then changes one result at the binding boundary and
checks that the observation changes. Each of the 13 probes must reject
both an early bypass and a wrapper that calls K but returns the correct
answer for the fixed input. These substitutions exist only in a scratch
copy. The collection probe also checks live storage, the empty command
chain and stable capacity after warmup on successful and failed callbacks.

## Independent fault checks

The last change added two gradient recordings. `./check.sh` checks the
[recorded inputs](oracle/gradient-sweep.json) and [40 results](oracle/gradient-sweep.tsv)
without seeding new faults. After changing the gradient or its vectors,
run the following from this directory with kmutate on PATH and the same
K and scratch environment. The fast stage runs ten gradient tests and
35 sessions with gradient or stop records. Both stages read recorded
Rust answers. Only the faults that survive the fast stage require the
full native driver. Resolve survivors before recording a new result.

```sh
kmutate gradient.lsrk --root . --seed 7 --max 40 --jobs 2 --timeout 600 \
    --fast 'python3 oracle/mutate.py --gradient' \
    --run 'python3 oracle/mutate.py' --out "$CARGO_TARGET_DIR/gradient.tsv"
cp "$CARGO_TARGET_DIR/gradient.tsv" oracle/gradient-sweep.tsv
python3 oracle/sweep.py
```

This native check joins the implementation, loads the committed vectors
and uses a C driver to call K. The full check also runs three-arm replay
and requires the fixed negative tests to compile and fail as expected.
[The first ledger](oracle/faults.tsv), [the first audit](oracle/audit-faults.tsv),
[the second audit](oracle/second-audit-faults.tsv) and
[the third review](oracle/third-audit-faults.tsv)
map each initial survivor to a test or to [the equivalence notes](mutation-survivors.tsv).

[The update 7 rerun](oracle/update7-faults.tsv) covers the two files
edited after the third review. Use --seed 7 with --max 40 on gradient.lsrk
and --max 16 on store.lsrk. The other twelve implementation files retain
the third review results measured on 335a4d45 with seed 6.

## Interface and ownership

| Public Rust item | K counterpart | Owner |
|---|---|---|
| canvas_list | cp_new, cp_begin and cp_translate without a unit | One fresh generation per call |
| Context, Context::new, size, with_dashes | cp_new, cp_size, cp_with_dashes | K initializes the generation and its roots. Caller lends raw words and supplies the unit |
| Context::add_image | cp_add_image | K validates source, dimensions and count, binds the handle and charges once |
| Context::translate | cp_begin, cp_translate, cp_publish, cp_abort, cp_collect | K accepts or rolls back all lists together and sets point and blur credit |
| RECORDING_POINTS | cp_POINTS | K charges held and newly generated geometry |
| CanvasError::{Malformed, Unsupported, Exhausted, Over}, Display, Error | status, detail words, cp_label, cp_error and cp_display | K selects and formats the diagnostic, including Op names and Debug quoting. Rust interns static reasons and writes the resulting text |
| IMAGE_BYTES | cp_IMAGE_BYTES | K enforces the generation limit |
| Image { width, height, pixels } | dimensions and premultiplied RGBA8 loan, cp_sample_image | Host retains the decoded allocation for accepted handles and published shades |
| dashes, dashes::Stroke { path, shift, rectangle, caps, matrix, offset } | cp_cut packet | K provides mapped verbs and metadata until completion |
| dashes::Centreline { runs, dots }, Default, again | empty or populated contour and dot ranges, cp_duplicate, cp_again | K charges a second outline before reusing the immutable cut |
| dashes::Refusal::{Transitions, Exhausted}, From<Exhausted> | cp_exhausted, cut reply 1 or 2, cp_dashed | Unit reports refusal and K selects the corresponding callback error |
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
reply. A zero capacity means the request exceeds u32 indexing. Reject
loans, lists, sources and reply packets above the cp_fits limit before
forming slices. For a growth request from cp_begin, call cp_abort with retry set
before growing and restarting. On 1001 supply an accept reply, on 1002
supply a cut reply, and on 1003 clear the consumed reply and resume.
The packet layouts are in dashes.lsrk. These are internal typed exchanges
with a trusted binding. Recordings and image source bytes are untrusted.

For an ordinary error, read the diagnostic and call cp_abort with retry
clear. On success call cp_publish exactly once. Follow the returned
head in link order. For draws, word 23 of the command specifies the
path handle and word 24 the gradient stop handle, when applicable.
Zero requests a new handle in the corresponding sequence. Positive
values reuse a one-based index in that sequence. Word 25 gives the
number of stop words. Both sequences start empty for each publication.
Call cp_collect after either outcome and release pattern handles
for which cp_live is false. A trap discards the job with unknown charge.

The Rust adapter converts representations, lends storage, retains Arc
handles, calls the optional dash unit and publishes owned PaintLists. It
projects private counters into the unchanged unit tests. Geometry, paint,
sample evaluation, refusal and rollback run in K. The private dash test
double uses a host mutex for synchronization around its K counter.

There are 2,192 lines of local engine K. Scaffolding consists of 746 lines
under oracle/adapter and 4,637 lines in check.sh, oracle/math/main.rs and the
top-level oracle Rust, Python, JS and K sources, including the two compiler
reproducers. The generated K table in tables/debug.lsrk is separate.
Counts exclude vectors, mutation data, generated bindings, vendored code
and the separate dash port.
