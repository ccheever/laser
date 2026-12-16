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
exit nonzero when its results differ from stock. Fresh reports go under
`$CARGO_TARGET_DIR/region_cases` whenever a baseline is present. The
lead's disposable copy has no baseline and receives a new evidence.json
in the group directory. The check preserves failed build directories. Give concurrent
runs separate CARGO_TARGET_DIR values to keep Cargo artifacts separate through rustdoc.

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

The full check also links the original evaluator and the K evaluator
into a Rust stress driver, oracle/wire.rs. Its fixed seed covers a
million byte strings per entry for instruction decoding, lowering
and linked text. Compare emitted names, pc, operand bits and public
errors. A computed arithmetic NaN is compared by class. Retention
has its own canonical encoding contract, so those vectors check
the normalized u64 bits. All non-NaN numeric bits include the sign
of zero.

## Native scope

For the seven rows, oracle/cases.json indexes the original cases and
their observations in oracle/observations.gz. The linked tests call
the K evaluator, session stores, catalogue, mounted region table,
geometry index and native reader selector. The run records returns
after successful calls in the generated bindings. The ordinal test
uses the original constant ROLES, generated from the K catalogue.
For each reached entry, the runner starts a separate test process with
one binding forced to return early. It also removes that entry from
a successful trace and requires the missing return to be detected.
The original 92 witnesses in oracle/entries.json remain mandatory if
the adapter changes. Additional entries get a witness from this run.
The Rust tests keep their literal inputs and reference comparisons.
The observer also captures compiled plans, source, actual outcomes
and step and trap data. Each test binary runs single-threaded.

Rust still supplies contract compilation, inspection, much of admission,
session orchestration, row matching, rendering, scene access, and host
value and scope loans. A case reaching a provider does not establish
that K owns the whole operation. Only the portable projections have
three-arm evidence. The tests in this group contribute no production
fragment to the parent join.

## Scaffolding

The four Rust harness files total 347 lines. The Python harness has
869 lines and its adapter builders have 297 lines. The
three K test fragments total 63 lines. The copied evaluator oracle has
2,028 Rust lines, including the full harvest file from which the adapter
uses selected helpers. Generated bindings and the lead's shared
providers are outside those counts. No scaffolding earns source lines.

Reproduce a sweep from this directory with STEM set to division or
steps. The copied oracle reads its own mutated fragment and vectors.
The parent supplies the unchanged providers. See mutation-evidence.json
and mutation-survivors.tsv for the results and limits of this evidence.

```sh
export CP_REGION_PLAN="$(cd .. && pwd)"
kmutate "oracle/$STEM.lsrk" --root oracle --max 1000 --timeout 300 --seed 1 \
  --out "$CARGO_TARGET_DIR/$STEM.tsv" --run "python3 -B mutation.py $STEM"
```

The nan sample is unchanged. Its joined source matched the saved
three-arm run byte for byte. The audit retained its four recorded
mutations and their compiler pin. None of these checker sweeps claims
production coverage for providers owned by the other groups.

The sweep and integration inventories in mutation-evidence.json use
a SHA-256 over sorted lines of the form `digest  path` with a final
newline. Each path starts at the core-plan root and belongs to
vendor or region_cases/vendor. The two inventories span an integration
merge. All three joined test modules kept the same SHA-256.
