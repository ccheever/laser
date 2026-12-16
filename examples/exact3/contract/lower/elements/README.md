# Element preparation

This group owns the single crate-private entry point and return type in
`contract/lower/src/nodes.rs`. There are no externally public items.
The table specifies the target interface. See coverage.csv for what runs.

| Rust | K | State and lifetime |
|---|---|---|
| `Lowerer::prepare_element(n, parent, arm, order, scope, locals, parent_tag)` | `cl_nodes` | One synchronous visit borrows the checked node, occurrence, parent path, scope and builder. K orders the requests to the groups in PLAN.md. A fatal refusal ends the visit before node publication. Recoverable errors stay ordered in the job. |
| `ElementStep<'n>` | `ClElementStep` from types.lsrk, returned by `cl_element_step` | The builder owns id. The generation owns tag, authored children and any replacement list. The step selects the list and carries enters, positioned, button_context, menu_parent, bounded, stacks, horizontal_flex, nav_place and rows until the caller restores its ancestors. |
| local `percent`, `run`, `has_image` | `cl_elements_percent`, `cl_elements_children` | Temporary expression and region walks borrow the generation. The first bad child belongs to the outer list. A column refusal precedes it. |
| binding and origin assembly | `cl_elements_resolve` | K owns the winning code and origin rows, choice handles, competing styles and route flags. The Rust producer lends the source rows and storage for the compacted result. |
| text warnings and context | `cl_elements_style_rows` | K selects the final font, ordered layout list, position and class context from borrowed attribute IDs. |
| site and pending choices | `cl_elements_attach` | After the builder admits the node, K fills ClNodeSite metadata and edits ClPending rows. Choice payloads live until the site writer consumes them. |

The recursive caller and ancestor restoration in lib.rs belong to entry.
The job lends generation-local handles, with 0xffffffff for absence.
No pointer survives a call. A trap discards the private job.
The standalone check uses the lead's sibling record imports and joins
production files in sources.txt order. Run `./check.sh` with RUST_TREE,
LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR set.

## What runs

The group is partial. In the Rust test overlay, K chooses the tag
fallback, class merge and recovery order, diagnostics, inline child
rules, state targets, defaults, gesture pairings, binding winners and
competing styles, origins and site choices. K schedules the checks and
publication steps, selects the returned body and computes child context.
The typed row, ordinal and bit projections are synchronous. Rust keeps the objects
they name alive until it has applied each result.

The K stack in walk.lsrk works against sealed lists, checked regions
and live generation IDs. Its tests drive admission, nested and empty
arms, restored parents, stale replies, budget exhaustion, retry and
cancellation. The Cargo suites use the existing Rust caller in lib.rs.
They exercise K through the preparation entry only. The overlay still
retains Rust orchestration, typed syntax and class payloads, expression
and attribute services, error accumulation, the Plan builder and site
writers. See NOTES.md for the integration gap. No standalone K lowering
of a complete file is claimed.

## Reproduction

Run `./check.sh` from this group in the lower tree. The check needs the
pinned tools on PATH, the variables above, Cargo's offline dependencies,
Python, Node and kmutate. Its scratch directory is
`$CARGO_TARGET_DIR/elements`. It copies the crate into a temporary
workspace for instrumentation. It never writes to the reference.
The driver checks the original nodes.rs hash before applying the
line-addressed overlay. Keep sibling sources at the same revision.

* `./check.sh library` builds the release static library without Rust.
* `./check.sh quick` exercises committed vectors and private state.
* `./check.sh generate` compares 2,000 generated cases per projection.
  The full command runs a million per projection.
* `./check.sh observe` compares the two Cargo builds and checks result use.
* `./check.sh mutate` refreshes changed campaigns only. The full command
  checks every recorded exception against mutation-survivors.tsv.
* `./check.sh bench` prints nine alternating pairs in nanoseconds,
  the result checksum and the combined process memory peak. It isolates
  stable binding selection on identical input rows.

## Accounting

The eleven production sources total 1,058 lines. The independent scaffolding
has 578 lines of adapter code, a 45-line call list, 1,648 other oracle driver and test lines
and four lines in check.sh. These counts exclude vectors, logs, campaign
reports, generated joins and generated ABI code. All remain outside
the ported Rust line count.
