# Contract view and test projection

This group implements the four paths in [coverage.csv](coverage.csv).
The table is the interface commitment. Coverage records what runs.

| Rust item | K counterpart | State owner |
|---|---|---|
| Frame { region, item, bound }, Clone, Default | CliUseFrame, copy and absent fields | K evaluator frame stack |
| UseViews | CliUseViews as plan loan and temporary index | Resolver borrows one pinned plan |
| EnclosingArm { id, use_id }, Copy, Clone | CliEnclosingArm | Resolved node's ordered arm list |
| ResolvedNode { node, use_id } | CliResolvedNode as a borrowed node recording | K resolution result, borrowing views |
| UseViews::new | cli_use_views_new | K validates plan boundaries |
| UseViews::resolve | cli_use_views_resolve, cli_resolve | K joins caller and declaration arms |
| UseViews::nodes | cli_use_views_nodes | K indexes and enumerates in plan order |
| ResolvedNode::arms | cli_resolved_node_arms | Resolved node lends the scope chain |
| ResolvedNode::use_source | cli_resolved_node_use_source | Map owns path bytes and spans |
| ResolvedNode::bindings | cli_resolved_node_bindings | Plan owns binding rows |
| ResolvedNode::id_binding | cli_resolved_node_id_binding | K selects the first test ID property |
| ResolvedNode::test_id | cli_resolved_node_test_id | K extracts string values |
| ResolvedNode::argument | cli_resolved_node_argument | Plan lends name and code |
| ResolvedNode::argument_alias | cli_resolved_node_argument_alias | K selects the innermost body scope |
| ResolvedNode::argument_alias_in | cli_resolved_node_argument_alias_in | K owns constructor and owner walk |
| ResolvedNode::caller_frames | cli_resolved_node_caller_frames | K selects a borrowed prefix |
| ResolvedNode::literal_value | cli_resolved_node_literal_value | K owns scope, fuel and constant evaluation |
| tests_json | cli_tests_json | K owns test and step ordering and byte writer |
| authored_json | cli_authored_json | K owns test and property projection |

## Loans and publication

Follow [the CLI plan](../PLAN.md). Each call borrows one immutable
input and disjoint initialized output slices. K allocates and drops
its work stacks. Only a successful prefix is published. Discard scratch
on short space and retry with a larger loan. Discard the attempt on a
trap. No callback or global state holds loans beyond return.

* The two writers take root IDs, UTF-8 or binary bytes, list edges,
  four-word rows and 64-bit cells. The layouts follow the syntax tags
  in [the pinned schema](vendor/syntax/shared.lsrk). K validates the
  rows it consumes. It returns an i64 byte count, -1 on short space or
  -2 on bad input. The stack stores the current row, role and next
  format instruction. It emits nested JSON and Rust expression debug
  strings, including the second escaping layer.
* [The plan loan](resolved_use.lsrk) starts with 12 word offsets for
  eleven tables and their end. Its byte loan contains code followed
  by string data. Use a valid compiled plan. The header check covers
  extents and widths, without redoing the compiler's plan admission.
  The query ABI passes a borrowed plan directly for kind 97. The use
  index lives for one enumeration. Kind 99 travels as node, optional
  use, arm count and ordered pairs of arm and optional use. The plan
  loan is implicit. Missing IDs use 0xffffffff. Resolution returns the
  word count, zero for no view, -1 for space and -2 for malformed data.
* Literal evaluation borrows separate instruction, word and value
  buffers. It packs length above byte offset in a u64, with zero for
  unknown and all ones for short space. K owns lowering, frame cuts,
  budgets, alias following, evaluation and final value encoding. The
  adapter rebuilds owned Rust values from successful results. Its
  reader preserves infinities, which data admission would reject.
* The Rust adapter packs upstream plans and syntax, lends buffers,
  retries short writes and translates returned ranges to borrowed
  names, bindings and source sites. The locations group owns the
  source map lookup. Rust still owns grammar parsing, validation,
  launch inheritance and compilation. The
  original resolver, evaluator and writers are absent from the scratch
  module graph. The check leaves the pinned Rust tree untouched.

## Reproduce

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR`, `K_PIN`, `EXACT3_PIN` and `RUST_TREE` set. A lane
shell supplies these or their defaults. Use the pinned Rust toolchain,
Cargo's offline cache, Node, Python 3 and kmutate. A fresh checkout
may set `RUST_TREE` directly. The launcher takes its compiler, caches
and pins from the environment. [Native test linking](oracle/linker.py)
probes clang first. Only the specific lld error reading the SDK's
libSystem.tbd selects clang's default linker for the same three arms.
Each named entry must complete with every test passed. Outputs and complete
logs go under `$CARGO_TARGET_DIR/cli-projection`. [The join](oracle/join.py)
builds the production K graph without the Rust tree. It copies the CLI
schema unchanged, imports the shared records and joins private helpers
in dependency order. The check builds both release targets with Lean.

The Rust harness links the pinned library. It calls all declaration
test bodies with capture around the parser and checks the committed
vectors. On all 173 sources [the second parser](oracle/decl.rs) consumes
tokens from the syntax group's K lexer. It compares launch and test
syntax on success and the ordered diagnostics with spans on refusal.
All 59 successes also reach both K writers. The Rust grammar produces
the 114 refusals. The replay status covers the test inputs only.
[Writer checks](oracle/writers.rs) compare each result twice. The
adapter must return the destination and byte count of a successful
K call recorded in a harness-only binding. A second call to each K
entry writes to an exact-sized buffer for direct comparison. Negative
controls substitute the Rust answer for each adapter separately in
both the fixed and generated runs. The Cargo adapter has no observer.

The generator compares calculated NaNs by class and other numbers
bit for bit, including signed zero. The integration pass
uses the original test files verbatim. A private workspace adds a
bindings crate so the contract library can retain its unsafe-code ban.
The full check records [evidence](evidence.json) and exits nonzero on
suite failures. After an abort it also runs the remaining cases by
exact name. The final stage tests the derive and alias limits on three
builds and runs the unmodified declaration target with the lexer and
writers linked together. Run `./check.sh joint` after the main check
to repeat [that stage](oracle/joint.py) using the staged syntax adapter.
See [research](research.md) for failures and limits and [the small-stack
control](repro/README.md) for its separate fixture check.

`./check.sh bench` runs the differential checks and writes
[separate samples](oracle/bench.json). It omits the mutation sweep and Cargo
test suites. Only use `--record` to refresh the Rust vectors deliberately.
The two workloads are the login declaration in tests_decl.rs and test
IDs for two Badge mounts in compiled_components/reviewed.rs. Time 20
pairs of 512 calls after two warmups. The first and third columns are
optimized shipping Rust measurements in alternating order around K.
Every call returns owned output and drops it. Prepared measurements
reuse each side's input representation. Integrated measurements include
packing. Rust allocation requests include growth, excluding K stack
storage and any runtime spills.

The [audit response](AUDIT-RESPONSE.md) maps each finding to a
regression case. `python3 oracle/faults.py` runs just the control and
eight targeted wasm faults after the initial check. The default sweep
rebuilds the three modules with new plans and limits. It checks the
saved hashes and pin for the five unchanged writer modules.

## Scaffolding

The eight local K sources total 1,107 lines. Excluded from port counts
are the Rust adapter (1,477 lines including 1,162 lines of syntax
marshalling), Rust harness (1,546), Python drivers (749), JavaScript
wasm harness (247) and K replay helpers (244). Generated bindings and
test functions live only in scratch. The [syntax lexer](vendor/syntax/lex),
its adapter (392 Rust lines), its oracle and other vendored dependencies
earn no projection coverage. The stack reproducer is separate.
