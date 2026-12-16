# Region, expression and evaluation cases

This group owns seven test paths in [the plan](../PLAN.md). They export
no production API. Rust keeps the test programs, fixtures and assertions.
The replay borrows the same inputs and calls the provider that owns each
operation. The table includes crate-visible helpers and the private Scope
implementation. A mapping identifies an intended call site. See coverage.csv
for the evidence actually obtained.

| Rust item | K boundary | State owner |
|---|---|---|
| src/tests.rs DYNAMIC | CpAdmitted and cp_run_resolve | The fixture supplies a link table. Admission selects capabilities and the session retains accepted loans. |
| src/tests.rs admit | cp_admitted_new, cp_admitted_answer | Rust inspection supplies findings. K selects admission requests and refusal. |
| src/tests.rs boot | cp_admitted_boot, CpSession | Session owns mounted state and releases its stores. Core publishes the view. |
| fixtures/row_slots.rs KINDS, VALUES, PLACES, SHAPES | Compiled row initializers, keys and plan tables at session mount | The Rust fixture owns the four axes and their order. |
| fixtures/row_slots.rs source | Compiled plan at admission, cp_mounted_member | Contract owns compilation. The mounted session holds the live row provider. |
| fixtures/row_slots.rs presses | Action requests to CpSession | The fixture supplies the count. The session accepts or discards each candidate. |
| fixtures/row_slots.rs cases | Ordered sequence of mounts and turns | Rust expands and names the Cartesian product. Each boot starts an independent session. |
| traps.rs Inputs executable, cut, slot, param, item | ce_drive scope requests | The fixture lends parameters and frames. The evaluator owns lowered instructions, work and traps. |

The oracle checks expression text through the linked reader, slot bits and
derive refusals through the session, and retained NaN payloads through
core-eval. A failed turn must leave the previous published values readable.
The region and unit cases include admission without boot. A boot-only
adapter cannot cover those calls.

## Running the checks

Use the environment in [PORTING.md](../../../PORTING.md). Point RUST_TREE
at the pinned checkout. `./check.sh` harvests fresh vectors, tests the
portable K, links each provider in a disposable Cargo tree, runs both
original suites and compares observer streams. A failed suite keeps the
exit nonzero. The command writes evidence.json and retains the build
directory on failure. Give concurrent runs separate CARGO_TARGET_DIR
values to keep Cargo artifacts separate through rustdoc.

- `./check.sh vectors` checks the committed portable inputs.
- `./check.sh build` also builds the native providers without RUST_TREE.
- `./check.sh bench` runs nine optimized pairs after warmup, alternating
  order. The first measured pair starts with K. See [the first
  series](baseline.tsv) and [the command run](bench-evidence.json).

The portable entry points use the session implementation of operation
25 for quotient settlement, ce_held_bits for retained numbers and
ce_lower for plan and trap instructions. Check the returned error,
root bits and last writes on all 18 actions, including retries. The
checker also has negative tests with one damaged expected field.
Laser runs native O3, native ASan and UBSan, and Pilot. Node runs
the same tests in wasm32.

## Native scope

For the seven rows, oracle/cases.json indexes the original cases and
their observations in oracle/observations.gz. The linked tests call
the K evaluator, session stores, catalogue, mounted region table,
geometry index and native reader selector. The run records returns
from the evaluator, catalogue, selector and session. The ordinal test
uses the original constant ROLES, generated from the K catalogue.
The Rust tests keep their literal inputs and reference comparisons.
The observer also captures compiled plans, source, actual outcomes
and step and trap data. Each macOS test binary runs single-threaded.

Rust still supplies contract compilation, inspection, much of admission,
session orchestration, row matching, rendering, scene access, and host
value and scope loans. A case reaching a provider does not establish
that K owns the whole operation. Only the portable projections have
three-arm evidence. The tests in this group contribute no production
fragment to the parent join.

## Scaffolding

The three Rust harvest and observer files total 195 lines. The Python
harness has 730 lines and its adapter builders have 248 lines. The
three K test fragments total 63 lines. The copied evaluator oracle has
2,028 Rust lines, including the full harvest file from which the adapter
uses selected helpers. Generated bindings and the lead's shared
providers are outside those counts. No scaffolding earns source lines.

Reproduce the sampled checker mutations from this directory with
CP_REGION_PLAN set to the absolute parent directory. For each stem
division, nan and steps, run the following with STEM set in the shell.

```sh
export CP_REGION_PLAN="$(cd .. && pwd)"
kmutate "oracle/$STEM.lsrk" --root oracle --max 4 --timeout 1200 --seed 1 \
  --out "$CARGO_TARGET_DIR/$STEM.tsv" --run "python3 -B mutation.py $STEM"
```
