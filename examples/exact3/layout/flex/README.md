# Experimental Exact3 flex layout

The [plan](PLAN.md) fixes the interfaces and sole writer of each source file.
The [core table](coverage.csv) and the per-group tables named by
[GROUPS.tsv](GROUPS.tsv) partition the 22 original files. See the
[item mapping](item/README.md), its [comparison](item/research.md),
the [fast-path mapping](fast/README.md) and [timings](fast/research.md),
the [intrinsic frame](measure/README.md) and [study](measure/research.md),
the [layout group](layout/README.md) and [study](layout/research.md),
[inline support](support/README.md) with its [costs](support/research.md),
[incremental patches](patch/README.md) with their [costs](patch/research.md),
[synchronous layout](simple/README.md) with its [costs](simple/research.md),
and [frame dispatch and the edge example](frame/README.md) with their
[study](frame/research.md). The table maps the public API to the
implemented K operations. Paths are relative to layout/flex.

| Public Rust surface | K counterpart | Owner |
|---|---|---|
| geometry::cross_alignment re-export | fx_cross_alignment(LaBoxStyle, LaBoxStyle, u32) → FxAlignment {alignment, stretch} | Geometry borrows both styles. Caller owns the answer. |
| FastPathExitReason {node, property}, Copy, Clone, Debug, PartialEq, Eq | FxExit {node, property, diagnostic}, field copy/equality, fx_property_text | Fast returns node generation and static property ID. Text belongs to K constant storage. |
| diagnose_fast_path_exit(tree, node, space) | fx_diagnose_fast_path_exit → FxExit | Fast owns admission and bases. It borrows the tree and returns diagnostic or optional reason. |
| FlexFrame | FxFrame | The job holds the payload handles. K owns the frame tag, recycle generation and scratch and resume transfers. |
| flex_factory(node, kind) | fx_f_open(0, question) → FxFrame | Frame initializes fast dispatch and ordinary children. |
| measured_flex_factory | fx_f_open(1, question) | Frame uses measured text children. |
| row_factory | fx_f_open(2, question) | Frame disables saved children and resume. |
| measured_row_factory | fx_f_open(3, question) | Frame combines measured text and whole layout. |
| general_flex_factory | fx_f_open(4, question) | Frame disables fast dispatch. |
| register_flex | fx_f_run operation 0, selector 5 | Registry owns the default flex selector. |
| SolverFrame::prepare_for_pool, recycle | fx_f_run 1 and 2, fx_f_commit | Frame retires drafts and retains bounded empty scratch. |
| SolverFrame::finished_children, resume | fx_f_run 3 and 4, fx_f_commit, fx_f_take_resume | API owns saved children. Frame owns its private placement draft. |
| SolverFrame::allows_cold_inline_dispatch, try_answer_cold_inline | fx_f_run 5 and fx_i_gate | Simple owns speculative child holds and restores observations on decline. |
| SolverFrame::step | fx_f_run 6–9 and fx_f_commit | Active driver charges the job and transfers one completed answer. |
| examples/share_edges.rs TABLE, differing, moved | fx_edges_table, fx_edges_read, fx_edges_differing, fx_edges_moved | Example owns input bytes and edited row. |

The private no_std prelude re-exports alloc conveniences inside Rust only.
The solver exports no other public module. Job and graph publication stay
with layout/api. See PLAN.md for retirement, cancellation and trap rules.
No shipping Rust replacement is authorized by these experiments.

## Implemented core

| Rust private implementation | K implementation | Storage and decisions |
|---|---|---|
| Packing, justify, lines, cross_packing | fx_justify, fx_lines, fx_cross_packing | K owns rule and reversal tags, including baseline fallback. |
| before, spaced_offset, share_prefix | fx_before, fx_share_prefix, fx_prefix | K reflects logical indices and rounds signed prefixes without a wide product. |
| static_alignment, cross_offset | fx_static_alignment, fx_cross_offset | K decides placement. The adapter translates between enum and integer tags. |
| factor, PhaseShares::{default, new, next} | fx_factor, fx_shares, fx_next, fx_share | K holds remaining space, widens factors and rounds shares. Default starts with zero. |
| Target::{new, hypothetical} | FxTarget, fx_target, fx_hypothetical, fx_clamp | K owns target state. The caller supplies CSS words and lends row storage for each call. |
| Pass, Resolution::{new, round, step} | FxResolution, fx_start, fx_boundary, fx_advance, fx_run | K owns the cursor, pass order, freeze decisions, arithmetic refusal and progress. A credit visits one row or crosses one boundary. |

The lead also owns [geometry](core/geometry.lsrk), [box and container
sizing](core/metrics.lsrk), [length views for the API resolver](core/lengths.lsrk)
and [API style projections](core/style.lsrk). See [the group guide](LEAD-NOTES.md#core-geometry)
for storage and calls. The frame lends source-order storage and allocates
capacity on a K request. The geometry observer uses three read-only
accessors added to a scratch API copy. No test body is changed.

Initialize isolated rows with fx_target and a pass with fx_start.
The complete solver initializes the [shared table](shared/targets.lsrk)
with fx_targets_new and appends rows with fx_targets_append. It lends
a live line to fx_run for each credit. Only the owning caller may edit
CSS before starting a line. Keep the line's length, order and inputs fixed
through completion. Reborrow on each call. See [the status and charge
contract](PLAN.md#ownership-and-refusal). Never publish a rejected draft.
There is no kernel allocation. Raw IEEE words preserve the input bits.
K calls the vendored base_round on the binary64 product bits before
converting the result to a saturated integer.

The core-only adapter borrows one row at the K cursor or calls the boundary entry.
It preserves the existing frame charge and propagates the K refusal at
one call site in a scratch copy. In this isolated comparison Rust still owns the frame, storage,
the style table, child jobs, publication and cleanup. The fast group
links admission, stack and diagnosis over K item and core code. The Rust test files stay with their designated writers. Calling
core during a test does not establish that its entire solver ran in K.

The frame group links all eight earlier groups together. It routes
the job's sideways-writing preflight through the published K API,
then uses the K frame and K implementation of the example. The
adapter retains Rust trait objects, backing allocations and API
tree and arena access. K owns the target and pending spans, their
growth requests, and the choice of child cursor. The ABI converts
the returned walk for the layout API. See the [inventory](SEAMS.tsv),
[stable exports](EXPORTS.md), [dependencies](NEEDS.md) and
[per-change results](shared/checks.tsv).
The original tests and the real block dependent run unchanged.
Each linked suite must match the corresponding Rust suite on this
host, including ignored counts. Shipping Rust stays in place.

## Running the lead checks

From this directory use the sourced lane environment. Elsewhere set
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and
`RUST_TREE` pointing at the pinned Exact3 checkout. Set `LASER_PIN`
when using a compiler other than the recorded pin. Use the pinned Cargo
toolchain with wasm32-unknown-unknown, offline dependencies, Python 3,
Clang, llvm-ar, Node and Bun.

* `./check.sh build` needs only the K sources and tools. It builds the
  native arithmetic with an imported schema and the joined native64 and wasm32
  versions with Lean. Both build and check also compile the current
  [dependency snapshot](vendor/SOURCES) with all landed groups. Only the full check
  publishes the [link results](vendor/link.json). The schema probe reads all 287
  fields. The Wasm link omits three unused
  arena-backed source files listed in [the study](research.md#dependencies).
* `./check.sh` writes [evidence](evidence.json). It checks the inventory
  and schema, tests the nested K projections, runs each landed group
  check, regenerates the compressed vector sets, checks all
  three Laser test arms and Wasm, refuses seeded mutations and runs the
  flex and block suites. Cargo uses --offline --locked. ABI C builds use
  -ffp-contract=off. Only the observation copy contains input taps.
  The reference builds distribution twice, with platform rounding and
  with libm 0.2.16. A separate bit comparison covers both round and
  trunc and records platform ULP histograms.
* `./check.sh mutate` repeats the extra kmutate audit. It tries 40
  faults per implementation file with seed 1 and compares the changed
  K against the committed vectors on Wasm. It requires a reason in
  [mutation-survivors.tsv](mutation-survivors.tsv) for each surviving
  change. See [the samples](oracle/kmutate.tsv).
* Use `python3 -B oracle/seam_audit.py pending` to repeat just the
  pending module's sweep. The other arguments are `targets` and
  `factory`. See [samples](shared/kmutate.tsv) and the [one
  equivalence](shared/mutation-survivors.tsv). Each module has a
  sibling test with separate native and Wasm callers.
* `python3 -Bu oracle/bench_shared.py` compares queue and child
  operations with optimized Rust using the full frame binding.
* `./check.sh bench` prints paired times and memory costs. See
  [the study](research.md) for workloads, uncertainty and limitations.
  Each group has its own check, mutate and bench commands. Use
  `./frame/check.sh bench` for the complete linked example.

Scratch outputs live under CARGO_TARGET_DIR/layout-flex. A second
integration run rejects calls skipped in the generated native binding
for each group. The guard is absent from benchmarks and shipping code.
The base check prints matching upstream snapshots for each dependency
and rejects any private change.

## Scaffolding

Line counts include handwritten source and exclude fixtures, generated
bindings, shell launchers and recorded results. The adapter column
counts the files in each oracle/adapter directory. The first column
also includes scripts that insert wrappers into scratch copies. None
of these lines count as ported code. The shared row counts the
sibling test modules, C probes and Node callers.

| Directory | Harness and replay | Adapter |
| --- | ---: | ---: |
| oracle | 4,748 | 946 |
| item/oracle | 970 | 406 |
| fast/oracle | 644 | 263 |
| measure/oracle | 720 | 142 |
| layout/oracle | 3,745 | 1,883 |
| support/oracle | 1,822 | 844 |
| patch/oracle | 1,679 | 731 |
| simple/oracle | 936 | 612 |
| frame/oracle | 711 | 194 |
| shared | 300 | 0 |
