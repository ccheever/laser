# Component fixture interface

The seven assigned files are test targets. They export no library API.
The following names are visible within those targets. The tests, fixtures
and assertions stay in Rust. Each replay starts with fresh storage.

| Rust name | K consumer or counterpart | State and release |
|---|---|---|
| compiled_components::exact_runner (crate-visible support module) | `test_cli_component_cases_*` | The runner owns kernel, data, commands and snapshots. Replay borrows observations for one comparison. |
| reviewed::PROGRAMS | `test_cli_component_cases_parity_*` and `cli_component_request` | Static name and source pairs in the Rust oracle. A case keeps its source alive through both lowering attempts. |
| reviewed::alias_chain | cli_component_alias_chain | K writes into a synchronous byte loan. The caller releases it after comparison. |

## Test dependencies and join

| Rust input or operation | K path | Owner |
|---|---|---|
| compiled_components::fixture_source and growth checks | cli_component_growth | Replay owns encoded size comparisons. Driver owns plans. |
| compiled_components::compare and generated_styles candidate search | cli_component_pair and cli_component_style | Replay selects parity checks and decides whether to advance to another candidate. The runner owns the two trees. |
| compile and compile_at_tier, lower and lower_inline | cli_compile_begin, cli_compile_resume and pending cli_compile_at_tier | Driver owns checked source, plan and diagnostic leases. Each tier gets a separate turn. |
| it::compose and it::unused_components | cli_diagnostics and cli_diagnostic_push | Replay owns a fresh diagnostic suffix. A refusal preserves order. |
| it::child_state_lifetime | cli_component_turn | K counter rows keep their values for a committed mount or press. The runner supplies identity, visibility, events and replies. |
| it::child_derive_costs | cli_source_map_component_code_costs | Locations owns name grouping, expansion charges and residual code. The map and plan remain pinned through each read. |

The driver directory currently contains only its assignment ledger. No
end-to-end compilation claim is possible until its producers land.
A recorded completion can exercise the consumer independently.
Use the physical line counts from the lane brief in coverage.csv.

## Measurement plan

Measure the 50-to-400-use growth predicate over identical recorded
sizes in optimized Rust and K. Alternate first position, retain raw
samples and compare outputs. Report process memory separately.
This measures only the comparison, excluding compilation and encoding.

## Running

Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `K_PIN`,
`EXACT3_PIN`, `RUSTUP_TOOLCHAIN` and `CARGO_TARGET_DIR` using the
port environment. Set `RUST_TREE` to the pinned Exact3 checkout.
Use dedicated cache and build directories outside the checkout.
From here run `./check.sh`. This builds with
`cargo test --offline --locked`, checks the test inventory and
compares the captured inputs with the linked Rust library. It then
tests the joined K on all three native arms, executes the same
replays on wasm32, validates mutation evidence and compares the
stock and adapted suites. The output directory is
`$CARGO_TARGET_DIR/component/results`. It contains the new
`evidence.json` and the compressed logs under `oracle/`.
The check leaves the checkout unchanged. To refresh a record, review
the generated file and explicitly copy it into this directory.

* `./check.sh replay` uses the committed vectors with no Rust checkout.
* `./check.sh differential` also checks Rust capture and the five
  known failing verdicts against the current unmodified test binaries.
* `./check.sh bench` measures the predicate in the table above.
* `./check.sh capture` generates only Rust observations, in the same
  scratch results directory. Review changes before accepting new data.
* `python3 -B oracle/sweep.py lifetime` refreshes the named file's
  stale mutation results in `$CARGO_TARGET_DIR/component/sweep.json`.
  Pass just the implementation names that changed or whose vectors
  changed. Reconcile each survivor with the ledger, then copy the
  reviewed record into `oracle/`. The ordinary check verifies the
  input hashes and matching pin without launching more sweeps.

The test copies record source strings, lowered outcomes, paired
decisions, style observations, counter traces and cost answers.
The reference is `oracle/trace.jsonl.gz`. The original test binaries run separately.
The five failed assertions stop the affected tests at the original
point of failure. See `evidence.json` for output. Each observation
is scoped to one case. No test state is shared between turns.

For the supplemental library comparison each standalone compiler input
uses the same public entry point. The sources of the paired lowerings
also run as explicit Defs and Inline text. These extra tier calls test
the schedule on the source bytes. They cannot reconstruct the package,
font or design context of a path compile. Compare every byte of the
encoded plans, refusals and ordered cost tuples before crediting the
adapter. The full suite additionally runs the original path compiles.
The two suites use the same disposable tree. The last recorded
outputs are `oracle/stock.log.gz` and `oracle/adapted.log.gz`.
Test files are checked against the pin before each run. The main
check compares test inventories and rejects new named failures. A matching stock failure does not earn rung 3.

## Ownership limits

K chooses the pass order and terminal state and publishes the diagnostic
prefix. Rust performs parsing, analysis, rewrites, lowering and file I/O.
The component comparison in K chooses between refusal, byte comparison,
exploration and authored replay. Rust runs the selected scene workload
and supplies the observations. K tracks a single integer child counter
per caller-provided identity. Rust still determines which child owns a
row and which events are delivered. The cost implementation belongs to
locations. This group borrows its K file unchanged at the join, along
with the shared compile and diagnostic records. The external base files
in vendor/base are verified against the newest published snapshot.

## Boundary checks

The comparison takes opaque ID bytes. Empty means acceptance. A seeded
native check compares one million pairs against Rust slice equality
and branch selection, including different lengths, embedded zeros and
invalid UTF-8. No source parser or decoder is claimed here. The
`alias_chain` oracle is extracted unchanged into a Rust test program.
The K writer accepts a 64-bit count, refuses counts above u32 and
distinguishes zero under checked and wrapping subtraction. The Rust
test converts the checked refusal back to the original panic. A short
loan exposes no successful prefix. An output larger than a u32 loan
remains unsupported. On the two 64-bit hosts the wrapped last index
for zero links is u64::MAX.

The slot check rejects invalid indices before updating the row and
refuses a press beyond i64::MAX. Counter rows are private to one
trace. The cost query requires each packed column and result to fit
one u32 loan. The scratch forwarding adapter checks name offsets,
lengths and result capacity before narrowing. The diagnostic adapter
splits long batches at the six-word row limit.

## Scaffolding

The Rust oracle and supplemental tests occupy 368 lines including
the 40-line benchmark. The text adapter uses 118 Rust lines and
76 lines of Python installation code. The other Python harness files
total 780 lines, alongside the 5-line launcher, 8-line Wasm host and
73 lines of K control tests. It reuses the sibling locations
forwarder in scratch. The remaining capture, replay and verification
scripts and private K controls are scaffolding. None of those lines,
the generated bindings or the vendored base count toward Rust coverage.
