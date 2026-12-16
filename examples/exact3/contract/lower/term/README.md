# Termination analysis

The interface follows [the lowering plan](../PLAN.md). Rows 94–116 of
[the shared declarations](../types.lsrk) fix tags and field order. The
table specifies the target. See coverage.csv for implemented behavior.

| Rust | K | Owner |
|---|---|---|
| LIST_STEP_LIMIT | CL_TERMINATION_LIST_STEP_LIMIT | immutable VM threshold |
| Input and all variants | ClTermInput tags 0–20 | K provenance leaves, borrowing plan IDs |
| Inputs, Inputs::values | ClInputs, cl_termination_inputs_values | result generation owns shared causes and ordered unique leaves |
| Bound::{AtMost,FromInput,FromInputs} | ClBound tags 0–2 | result generation |
| Site and all variants | ClTermSite tags 0–8 | result generation, borrowing plan IDs |
| Assumptions::AdmittedValues | ClAssumptions tag 0 | constant per result |
| SiteBound and site, steps, instances, assumptions | ClSiteBound and same fields | result generation also retains private remedy masks |
| SiteBound::holds_for_all_admitted_values | cl_termination_site_bound_holds_for_all_admitted_values | pure scalar projection |
| termination_bounds | cl_termination_bounds | K pass publishes ordered bounds |
| Check, Check::new, with_render_bindings | ClCheck, cl_termination_check_new, cl_termination_check_with_render_bindings | cl_termination_check owns pass, evaluation stack, graph and scoped cache |
| Check::coverage, iteration_sites, bounds | cl_termination_check_coverage, cl_termination_check_iteration_sites, cl_termination_check_bounds | borrow published analysis |
| Coverage, Coverage::rows | ClCoverage, cl_termination_coverage_rows | K visited sets and expected counts, static labels |
| Check::has_warnings, warnings | cl_termination_check_has_warnings, cl_termination_check_warnings, cl_termination_emit | K scans bounds, formats step and row diagnostics; the lead's shared cl_emit_warnings delivers them |
| plan_warnings, plan_warnings_mapped, append_warnings | cl_termination_plan_warnings, cl_termination_plan_warnings_mapped, cl_termination_append_warnings | K formats ordered step diagnostics and resolves source spans |

The caller lends an admitted Plan projection for a synchronous call. K
allocates within exclusive scratch, publishes on success and abandons
unpublished storage on capacity refusal. Retry starts a fresh pass. No
loan crosses return. The result owner retains output until its last reader.
Rust supplies the reference, table projection and ABI transport. Run
`./check.sh` with the environment in PORTING.md, or `./check.sh bench`
for paired optimized samples.

## Calling the pass

The synchronous API uses the frozen tag order and a compact private
frame. The Rust table above names the logical records. Callers use IDs,
packed scalars and slices at the boundary. They do not need a second
copy of the record declarations.

* Supply an **admitted** Plan from one generation. The first 54 u32s in
  `p` are pairs of word offset and row count for 27 tables. Words 54–55
  are reserved, 56 is the snapshot entry string, and 57–59 are optional
  router, locale and format slot IDs. The first 26 row formats are in
  tables.lsrk. Table 26 contains byte offset and length in UTF-8 `text`.
  The snapshot entry follows the Plan strings. Optional IDs use u32::MAX.
  Code ranges refer to the original bytecode slice. The projection in
  oracle/adapter/plan.rs is the precise field order. cl_term_valid checks
  table extents, referenced rows, ranges and UTF-8. The producer is still
  responsible for bytecode admission and Plan invariants.
* Give cl_termination_check exclusive u64 scratch `m`. Mode 0 produces
  bounds, 1 adds visits and 2 skips render binding evaluation while
  tracking visits. Seed 0 selects production behavior. Seeds 1–6 are
  for the Rust test harness. Status 0 publishes results, 2 asks for
  more space and 5 refuses invalid input. Discard a failed attempt and
  start again. Keep the same plan alive until all readers are done.
* Word 20 gives used cells, 21 the allocation status, 22 the work count
  and 51 the end of the published analysis. The linked list at 31 has
  33 as its count word. Each row has next, site tag, ID, handler ID,
  steps and instances. Both quantities are offsets. Word 38 counts
  iteration sites and 50 holds has_warnings. Fourteen visited and
  expected counts begin at 64 and 80 respectively.
* A quantity at q holds the estimate at q+5, cause root at q+6 and
  remedy mask at q+7. A zero root means a numeric estimate. For leaf
  roots, m[root] is zero and m[root+2] is the packed input. For joins,
  m[root+4] and m[root+5] give the first cell and length of the unique
  input list materialized by cl_termination_inputs_values. The high 16
  bits store the tag, the next 16 the parameter and the low 32 the ID.
  Assumptions always select AdmittedValues.
* Call cl_termination_check_warnings once on a published analysis with
  disjoint UTF-8 output storage. Retry from the original analysis if
  short of space. Pass empty spans for the default, or the mapped flag,
  root span and nine (offset, count) directories in site order, optionally
  followed by nine checked directories. Each span has line, column,
  end column and source ID. The selected offset preserves the occurrence.
  The adapter returns the corresponding original span. Word 52 counts
  text bytes. The list at 53 has count at 55. Each row starts with next,
  site offset, warning kind, span offset and the message's offset and
  length packed high then low in one u64.
* Delivery (every warning path of the adapter): cl_termination_emit
  hands that list to cl_emit_warnings from
  [shared/term_emit.lsrk](../shared/term_emit.lsrk), which term's join
  includes with [shared/messages.lsrk](../shared/messages.lsrk). Spans
  are six-word rows, root first, then each span of the 18 tables in
  order: handle, source ID, line, column, end column and expression (0;
  Span keeps it private). sites[0] receives the count, then tag, site
  ID, handler ID and span handle per finding; words and text receive
  cl_messages_write's rows and bytes. The adapter maps the handle back
  to its original Span and the ID bytes to the static warning ID.

## Reproduction

Use the environment described in PORTING.md. Set LASER, LASER_LEAN_CHECK,
K_PIN (or LASER_PIN), EXACT3_PIN, RUSTUP_TOOLCHAIN and RUST_TREE (the
pinned Exact3 checkout, defaults to EXACT3_BASE outside the lane).
The harness uses Python 3, Node, kmutate, Cargo and rustc. Set an external
CARGO_TARGET_DIR to retain outputs, otherwise it uses a temporary directory.
LASER_CACHE_DIR may also be supplied separately.

* `./check.sh` writes lower_term/evidence.json under CARGO_TARGET_DIR.
  Copy the result to the group only after reviewing it. The command takes
  its library paths from Cargo artifact messages. Its disposable integrated
  checkout retains the original test files and runs them under Cargo.
  After those suites, a separate integration test exercises the render
  switch and admission predicate through the Rust API. The evidence
  lists its count separately under `supplemental`.
* `unset RUST_TREE` and run `./check.sh library` for native and Wasm
  builds, Lean verification and Wasm replay of committed plans and
  limits without any Exact3 checkout. `python3 -B oracle/join.py` emits
  just the K source. Add `--body` to omit the lead's shared prefix.
* `./check.sh bench` times the admission predicate with a paired Rust
  driver. Peak RSS is bytes on macOS and KiB with GNU time on Linux.
* Mutations: `oracle/mutate.py` runs `kmutate` on each of the 14 K files,
  or only on those named in `TERM_MUTATE` (the others keep their
  committed counts, recorded under `mutations_carried`)
  (`--max 40 --jobs 3 --seed 1254 --timeout 900`). Stage 1
  (`oracle/fault.py`) builds the mutated copy for wasm32, replays
  plans.gz, generated.gz and limits.txt through every exported entry
  point, and runs private.lsrk. Stage 2 rebuilds each survivor natively
  and runs `cargo test -p contract-lower` through the adapter. A fault
  both accept must be listed in mutation-survivors.tsv with the reason
  the program is the same; otherwise the check fails. Wasm assertions run
  with tier-up disabled to avoid a Node 26 shutdown hang. Four more
  executable faults (`oracle/boundaries.py`) test panel resolution,
  schema width, overflow and the inclusive list limit.
* Vectors: plans.gz holds the recorded Rust answers for plan cases,
  contracts that reach otherwise empty tables (`oracle/contracts.rs`),
  every contract in the tree that lowers on its own, and the compiler's
  own termination warnings with the checked span table, mapped and
  unmapped. generated.gz is the first 20,000 of the million generated
  plans that the check compares in one process.

Public comparisons use exact integer, tag, byte, span and order equality.
Private floating-point tests check NaN by class and distinguish both
signed zeros by their bit patterns. No floating-point payload crosses
the results interface.

The adapter projects tables, checks lengths, lends buffers, retries on
status 2 and transports published values through generated bindings. K
owns all internal offsets, caches, traversal, checked arithmetic, input
order, deduplication and diagnostic selection and text. The adapter keeps
Rust signatures, public data declarations and test hooks. No production
termination body from the Rust tree runs there.

The 14 production K files have 2,394 lines and exclude scaffolding.
The lead's shared/messages.lsrk and shared/term_emit.lsrk are joined,
not copied. The two vendored base libm files add 2,163. The adapter has
791 lines that ship: bridge.rs (481) and the part of plan.rs before its first
`#[cfg(oracle)]` (310). The other 59 lines of plan.rs are oracle-only
span tables. The rest of the harness is 3,986 lines across check.sh and
the top-level oracle Rust, Python, K and JS sources. Counts use wc -l
and omit data and generated bindings.
