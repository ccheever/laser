# Launch set

Port of `plan/src/launch_set.rs`: what a launch URL decides of each root
resource's gate and arguments, as rows to fetch at launch and refusals.

| Rust | K | Notes |
|---|---|---|
| `Launch`, `LaunchBody`, `LaunchRow`, `LaunchSet`, `LAUNCH_ROWS`, `Reads` | `PlanLaunch`, `PlanLaunchBody`, `PlanLaunchRow`, `PlanLaunchSet`, `PLAN_LAUNCH_ROWS`, `PlanReads` (types.lsrk) | A term is a node in `Arena[PlanLaunch]`. Its children and record field names are ranges of `children` and `names`. A literal is a `PlanValue` in `vslots`/`vcells`. Copied text lives in `text`. |
| `Reads::source`, `::headers`, `::token` | `plan_reads_source`, `plan_reads_headers`, `plan_reads_token` | Each counts its read in `PlanReads`. |
| `Index::new`, `Lookup::source`, `Lookup::token` | `plan_index_new`, `plan_lookup_source`, `plan_lookup_token` | The index is an open-addressed table of fetch ids. Each token has one word in a caller store. The first fetch of a name is kept. |
| `Lookup` (trait) | `seeds` flags of `plan_launch_set_derive_by` | K has no trait objects. 0 is `Index`. `PLAN_LAUNCH_SCAN_SOURCES` (1), `PLAN_LAUNCH_EARLY_HEADERS` (2) and `PLAN_LAUNCH_SCAN_THEME` (4) are the test's `Unindexed` seeds. |
| `LaunchSet::derive`, `::derive_by` | `plan_launch_set_derive`, `plan_launch_set_derive_by` | It returns 0, or `PLAN_LAUNCH_BROKEN` for a plan outside its tables, or `PLAN_LAUNCH_CAPACITY`. A refusal is not a failure. |
| `is_readonly_graphql_document` | `plan_is_readonly_graphql_document` | Lexical, as Rust's. |
| `Debug` of `(rows, refused)` | `plan_launch_debug` | Byte-identical to Rust's derived Debug. |

## Joining

Decode the plan with `plan_codec_read`. Pass its tables, cells, the data
and spans. Also pass `PlanLaunchPlan(router: view.header.router, code:
view.code)` and eleven empty arenas the caller owns. The set's ranges index
`rows` and `refused`. A row's `headers` index `headers`, its `args` index
`children`/`names`, and its strings index `text`. The input plan is
only read. The index, the frame stacks and the per-resource scratch are
the call's own. A failure leaves partial arena contents that the caller
discards. A ninth row discards the built rows, as Rust does.

## Structure

`terms.lsrk` holds kinds, reasons and node helpers. `body.lsrk` holds
`decided`: an explicit frame machine for derives and branch ways, which
Rust handles by recursion. `derive.lsrk` holds the index, the lookups and
the per-resource pass. Each loop sits in its own helper, because larger
functions with several loops failed Lean's cutpoint check without naming
a cause (see LEAD-NOTES). `debug.lsrk` holds the rendering.

## Check

`./check.sh` runs the 20 stock tests. It then reruns them with every
derivation recorded (`oracle/format_inputs.py launch`) and pins the
capture's hash. It replays 144 derivations and 8 read-only checks on
native-o3, ASan/UBSan and the pilot. It refuses 16 seeded edits and has
Lean verify the code the public names reach. `oracle/seeds.py` adds one
case the lead wrote. Rust derives 22 plans that reach the 1,024-step
bound without nodes, declare their own Accept and Content-Type headers,
or ask one source through two fetches. The stock tests reach none of
these, and three mutations survived without them.

`oracle/diag.lsrk` and `oracle/diag.rs` form a native driver. It prints K's
and Rust's counters and Debug text side by side for one captured plan.

## Baseline

`oracle/bench.py`, `bench.lsrk` and `bench.rs` time K against Rust's
`LaunchSet::derive` on three named plans in one binary. The raw paired
logs are in `oracle/bench-*-rounds.log`, and research.md "Launch set
port" has the table. On the largest plan (1,024 resources) K was slower
in every round, with a median of 1.82× Rust. The two small plans were
inconclusive on a loaded host. Rust stays the shipping path.
