# contract-difftest in Laser K

This is an experimental port. [PLAN.md](PLAN.md) defines the store and
request protocols. [GROUPS.tsv](GROUPS.tsv) maps every Rust path to its
writer. The interface below includes planned work. Only coverage.csv
and evidence.json in a writer's directory measure delivered behavior.

## Interface and ownership

Rust paths start at contract_difftest. Each public module maps to the
dt_ prefix followed by its module name and an underscore, except rng
which uses dt_rng_. In each row with a prefix, append the listed method
or function name unchanged unless explicitly mapped. Record fields
follow [shared.lsrk](shared.lsrk). A string or collection field holds an
ID in its owner's store. Optional values, tags and borrowed data follow
the plan. Clone retains shared holds or copies ordinary values. Default
initializes fresh state. Equality and ordering use the represented values.

| Rust public surface | K counterpart | Owner and publication |
|---|---|---|
| Verdict (Agree, Refused, Emit, Diverge, Expectation, Unsupported), Outcome (case, verdict, observations), Prepared (rust, has_component_defs, lean) | DtVerdict, DtOutcome, DtPrepared | Comparison batch keeps raw lines, projected lines and first difference, transfers results in input order |
| seed_of, compile, prepare, work_dir, check, clone_case | dt_ | Comparison session pins plan and source, retains copied Lean inputs through batch |
| refusal_class, omitted_at, expectations, expectations_on | dt_ | Borrow one reason or script and observation, publish class or first error |
| corpus, stored_variants, prerendered_variants, explore, collect, shrink | dt_ | Corpus owns ordered paths, variants and errors. Shrinker retains original seed and best case |
| rng::Rng, new, next_u64, below, chance, pick, range, weighted | DtRng, dt_rng_ | One mutable u64 per stream. K selects the borrowed element by index |
| gen::Size (states, derives, actions, depth, events, schedule), Default, case | DtSize, dt_gen_default, dt_gen_case | Generator transfers source and script as one case |
| script::Event (Tap, Type, Clock, TestClock, Land, InputLand), label, lean | DtEvent, dt_event_label, dt_event_lean | Script holds payloads, writer emits label or term |
| script::Expect (State, Text, Tree), Item (Event, Expect, Observe, Settle, Until) | DtExpect, DtItem | Authored item retains span and payload |
| script::Case (name, seed, source, events, path, stored, prerendered, launch), Scripted (case, items, delivery) | DtCase, DtScripted | Script store publishes complete rows and retains launch |
| script::Delivery (stopped, taken, events, settle_events, settle_bounds, until_met, mutation_events, mutation_bounds, expansion), Default, scripted, test_case | DtDelivery, dt_script_default, dt_script_scripted, dt_script_test_case | Delivery owns locations, clocks and stopped prefix |
| oracle::Call (source, args, answer), Oracle (transcript, facts, stored, prerendered, launch, grants) | DtCall, DtOracle | Shared transcript and facts live through last handle. Store snapshot stays immutable |
| Oracle::new, for_case, with_store, snapshot, handle, host_sources, text, DataSource::grants, query, oracle::text_value | dt_oracle_ | Oracle retains plan, seed and first-call order. Snapshot consumer owns encoded bytes |
| observe::number, quote, value, run, site, MODULE_MOVED, OMITTED_KINDS, OMITTED_COMMIT | dt_observe_ and DT_OBSERVE_ | Observation writer owns canonical text and ordered output. Markers are immutable |
| observe::ObserveError (all 16 variants in shared declaration order), Stepped (receipts, error, needs_apply), CoreRunner | DtObserveError, DtStepped, DtCoreRunner | Runner owns pending work, error payloads and receipts |
| CoreRunner::plan, data, now_ms, timer_due_ms, slot, derive, resource, persisted, target, site_of, mutation_requests, journal | dt_runner_ | Borrow live runner for lookup, copy persisted result |
| CoreRunner::act, trace_commits, dispatch_at, advance_timed, advance_one_timed, land_then | dt_runner_ | Runner advances state and publishes receipts. Trace brackets one explicit operation |
| observe::Driver, Control (id, press, input), Driver::new, live, step, controls | DtDriver, DtControl, dt_driver_ | Driver retains plan, oracle and optional live runner until drop |
| leanrun::LeanCase (name, program, oracle, events), CACHE | DtLeanCase, dt_leanrun_cache | Job owns module inputs and session cache switch |
| leanrun::project, lake, build, build_targets, module, memo, run, run_module, run_module_uncached, numbers | dt_leanrun_ | Job owns process requests and cache publication, resumes memo computation on miss |
| expansion::Verdict (Agree, Refused, Emit, ExpandError, Structure, Diverge), Outcome (case, verdict, types), check, run | DtExpansionVerdict, DtExpansionOutcome, dt_expansion_ | Expansion batch retains both projections and type differences |
| types::Kind (Literal, Field, ArgDrop, ArgAdd, ArgType, Eq, Cond), run, build_checker | DtKind, dt_types_ | Checker job owns changed syntax and original types |
| arith::run, lowering::run, gate::run, quick::run | dt_arith_run, dt_lowering_run, dt_gate_run, dt_quick_run | One job per invocation publishes matched counts, discrepancies and status |
| verify::Options (types, runner_only, prove, walks, steps, walk_seed, confirm), Default, run | DtOptions, dt_verify_default, dt_verify_run | Verification owns search, confirmation and final receipt |
| difftest binary | dt_main | Command owns argv, stdout, stderr and exit status |

The following methods are public within private Rust modules. The group
that owns the type also owns its backing storage and releases it after
the last listed use.

| Rust methods | K counterpart | Owner and publication |
|---|---|---|
| Census::observe, passed | dt_census_observe, dt_census_passed | Verification retains the ordered census until its receipt |
| Predicate::holds | dt_predicate_holds | Shrinker borrows the predicate and candidate trace for one decision |
| Report::new, merge, passed | dt_report_new, dt_report_merge, dt_report_passed | Property session accumulates counts and transfers failures in observation order |
| MutationClock::resume, advance | dt_mutation_clock_resume, dt_mutation_clock_advance | Script session owns deadlines and emits events until land or bound |
| Suggestions::new, observe, print | dt_suggestions_new, dt_suggestions_observe, dt_suggestions_print | Property session owns observed sets and publishes checked suggestions |
| Inputs::new | dt_walk_inputs_new | Walk owns the authored inputs and literals for its sequence of probes |
| Identity::new, Receipt::print | dt_identity_new, dt_receipt_print | Verification job owns input digests and releases the final receipt after output |

## Shared K modules

The [inventory](SEAMS.tsv) ranks 94 dependencies by the physical size
of the rows they initially held back. [Exports](EXPORTS.md) and the
[interface](shared/interface.tsv) describe the public operations.
[Group notes](LEAD-NOTES.md) map them to specific Rust calls.
[Provider requests](NEEDS.md) list the types owned by other crates.

The new modules borrow arenas or slices from the caller. A record can
cross a module boundary without flattening. Stage `shared.lsrk` and the
implementation files from `shared/` as siblings. Import each record
from its defining file. The 42 original layouts remain unchanged.
Use [the module checks](shared/checks.tsv) to trace each publication
and [the current probes](shared/probes.tsv) for isolated rebuilds.
A tested K API can still have Rust callers waiting to migrate.

## Implemented boundary

The lead owns all ten groups. The [aggregate](aggregate.csv) covers
all 41 files and keeps the paths relative to the owning group's table.
Seven sources are complete at rung 2, covering 1,076 physical lines. They
are rng, state_path, census, mirror, shrink, gen/reads and gen/nav. The other
27 source files have partial implementations. The Rust suite
still requires the compiler, execution engine, host and Lean providers.
[REPORT.md](REPORT.md) records the suites that fail in both implementations. See the [lead ledger](coverage.csv), [evidence](evidence.json)
and [study](research.md) for the initial group.

| Group | K behavior available to callers | Remaining Rust work |
|---|---|---|
| [Generate](generate/README.md) | Weighted choices, read tracking, snapshots and navigation generation | Recursive generator state, printing and compilation retries |
| [Driver](driver/README.md) | Canonical value and string rendering and source hash | Session, events, host answers and transcript |
| [Scripts](scripts/README.md) | Launch key, step tests and mutation clock | Bun and JSON, test expansion and live settlement |
| [Properties](properties/README.md) | Step fields, predicate actions and eligible frames | Formula evaluation, histories, syntax checks and printing |
| [Semantics](semantics/README.md) | Arithmetic inputs, type edits, digest and Lean output grouping | AST edits, expected outputs, Lean process and cache |
| [Compare](compare/README.md) | Shrinking, projections, verdicts, scheduler, corpus and gate | Compiler, observation and property providers, host operations and JSON reading |
| [Validation](validation/README.md) | Expansion verdicts, bytecode hex and streaming lowering categories | Plan preparation, module generation, comparison runs and reports |
| [Verification](verification/README.md) | Walk choices, sidecars, number display and receipt commands | Driver state, mapped compilation, proofs, identity and reports |
| [Commands](commands/README.md) | Routing, verify and trial options, show seeds, quick revisions, targets and rerun arguments | Corpus and explore paths, git, sorting, execution and diagnostics |

| Rust implementation | Runtime K entry points | Storage and lifetime |
|---|---|---|
| rng.rs | dt_rng_new, next_u64, below, chance, pick, range, weighted under the same prefix | Keep the returned u64 per stream. The stream owner drops it. Pick returns an index into the caller's collection. |
| state_path.rs | dt_state_value, dt_state_item | Lend plan columns and observations for one lookup. K parses with a fixed stack at the plan limit. A result borrows the observation bytes. |
| census.rs and the shared classifier from lib.rs | dt_census_capacity, dt_census_observe, dt_census_passed, dt_refusal_class | Retain the twelve totals and the published key and byte prefixes. Findings borrow the current lines. Drop all storage at verification end. |
| mirror.rs | dt_mirror_capacity, dt_mirror_apply, dt_mirror_test_id, dt_mirror_preorder, dt_mirror_message | Retain the header, sorted nodes, ordered edges and byte prefixes across apply calls. The next apply invalidates text loans. The runner releases all four buffers on drop. |

The root adapter uses Contract's `cli_string` to quote Lean literals in
script, leanrun, expansion and lowering. A short loan is retried with
a larger output buffer. The checked proof writer has a separate replay
using the owner's typed documents.

The lead builds from [these sources](lead/) and the frozen
[shared records](shared.lsrk). Stage sibling imports using
[assemble.py](oracle/assemble.py). All exports take scalars and slices.
Use disjoint initialized storage and lengths representable in u32.
Treat retained headers, indices, row data and plan projections as
private. Only the owning K operations may change them. Ordinary refusal
reports the committed prefix. An unexpected trap discards the job and
leaves its charge unknown.

- Start observations with concatenated UTF-8 bytes and one cumulative
  u32 end per line, including empty lines. State roots are five words
  per candidate in plan order, holding type, name offset, name length,
  category (slot 0, derive 1, resource 2) and component ownership.
  Types and fields follow the seven and three word projections in
  [columns.rs](oracle/adapter/columns.rs). Read a span as start in the
  high half of u64 and length in the low half. All ones means absent.
- Start census totals at zero. Request kinds 0, 1 and 2 for byte, key
  and finding storage. The first seven totals are unclassified, world,
  limit, cycle, value, app and type. Steps, multi-commit steps, omitted
  steps, key count and bytes used follow. Sorted keys hold start, length
  and membership bits for attempted, committed and task. Findings hold
  class, compared index, line index, reason offset and length. A short
  loan returns -1 before publication. Bad lines return -2.
- Start the mirror with three zero counts for nodes, bytes and edges.
  Capacity kinds 0, 1 and 2 return required elements for these stores.
  The apply result packs an error code above a detail word. Zero means
  success. All ones means grow the loan and retry before any change.
  Use dt_mirror_message for codes 1 through 6. Code 7 corresponds to
  the original panic on root insertion beyond the end. Failed records
  can still change a test ID. Keep the published state. Preorder uses
  capacity kind 3 starting at zero, with the previous capacity for each
  retry on -1. Supply four output words per row and two stack words per
  frame including the root. Rows hold slot, generation, start and length.

Rust lends physical buffers, packs fields and projects spans, strings
and sets for Rust consumers. For these stores K decides membership,
order, traversal, publication, size requests and refusal.
The [comparison group](compare/README.md) implements shrink.rs,
case-name seeds, step boundaries, lifted component projection and
verdict selection. It shares the lead's refusal decoder. It also covers
property companions, preparation and batch scheduling, corpus ordering,
expectation steps, variants, exploration and the gate's input selection,
directory traversal, framing, streaming SHA-256, record encoding and publication.
Rust still runs the compiler,
providers, thread primitives, OS handles and gate JSON decoding. See
[comparison coverage](compare/coverage.csv) and [evidence](compare/evidence.json).

## Reproduction

Run from this directory after sourcing the port environment.
For the fleet's joined build, use `./check.sh build`. It needs Python,
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and the native and Wasm build
tools. It assembles the production files once and builds the native
static library and wasm32 module with Lean. It runs no tests or Rust
commands. Temporary output goes under CARGO_TARGET_DIR/dt/tmp when
set, with LASER_CACHE_DIR/dt/tmp as the fallback. The build returns
nonzero if either target fails and leaves the checkout unchanged.

For the full comparison supply LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, K_PIN, EXACT3_PIN,
CARGO_TARGET_DIR and RUST_TREE pointing to the pinned Exact3 tree.
Use the pinned Rust toolchain, the populated offline registry, Python 3.9 or later,
clang, wasm-ld, Node, Bun and the semantics project's Lean toolchain.
Build outputs and the disposable copy go under CARGO_TARGET_DIR/dt.
Run commands sequentially when sharing that directory.

```bash
./check.sh
./check.sh joined
./check.sh seam cases
./check.sh k
./check.sh bench
```

The joined command checks 42 original layouts, all 101 shared and provider
tests, and the staged group code on native and Wasm. The focused
`seam` command rebuilds a named module and its tests. It reuses the joined
build only for the same compiler, verifier, flags and transitive source
hashes. The full and joined commands always rebuild. The joined result
is saved as `$CARGO_TARGET_DIR/dt/tmp/dt-joined.json`. The portable
result is saved in the same directory as `dt-portable.json`.

A separate Contract check consumes five rows of the proof group's own
checked-program data and exercises its path and error protocol. The
integrated Rust adapter uses the provider's K literal writer. The
[driver check](oracle/contract_driver_tests.lsrk) separately exercises
four Contract request traces and three Core Plan due decisions. It
supplies synthetic producer completions. The live checked-document
producer, compiler and Session remain in Rust. See [the requests](NEEDS.md) for missing interfaces. The full
command runs every group independently, saving the lead integration
for last. It writes exit codes to combined.json even after a failure.
It regenerates aggregate.csv from the per-writer coverage ledgers.

Laser test reports must contain a complete entry for the requested
file. Every listed test must run, and its status must agree with the
summary counts. Seeded faults must fail an actual test. An invalidated
entry or compilation error fails the check.

The lead check compiles the original Rust bodies, re-harvests cases,
checks byte identity, runs generated comparisons, builds the K libraries
with Lean, tests native optimized, sanitizer and Pilot arms, executes
the Wasm replays, and requires rejection of the selected mutations.
It runs both unmodified Cargo suites, records completed K calls and
checks the live Lean state-path and fresh gate refusal tests. It also
compares the full fresh gate derivation with the committed recording.
It runs the full opt-in suite separately, checks all seven public RNG
methods on the captured streams, compares both real command binaries,
and runs the default and opt-in suites against stock Rust. Both copies
must finish with the same exit status, names, pass counts, ignored tests
and failures by name. A difference, incomplete run or failed independent
check gives a nonzero exit. The raw Cargo failures remain in evidence.json.
Only a green suite qualifies for rung 3.

The k command builds all groups
and replays saved data without the Rust tree. The bench command prints
paired samples for a million changing bounded draws.

Use `./check.sh verification` or another group name for a joined build,
that group's check and the crate integration. Each solo group also has
its own `./check.sh` and `./check.sh k`. The latter accepts no fresh
reference answers. The focused run saves its integration log under
`$CARGO_TARGET_DIR/dt/tmp`. A file lock serializes changes to the scratch
Cargo tree. Never run the script against an edited copy of the Rust pin.

The dependent, exact-core-difftest, uses rng::Rng in its operator fixtures.
Its private-project setup requests a local offline installation. To
honor the no-install fence [the fixture helper](oracle/fixture_bun.py)
checks the exact two file dependencies, copies them in scratch and
forwards other invocations to Bun. The dependent's missing-package test
still exercises resolution and removal. No test source, fixture content,
Lean answer or gate digest is changed.

The [original samples](oracle/mutations.tsv) and
[survivor notes](mutation-survivors.tsv) record exploratory faults.
The current check verifies [19 saved sweeps](oracle/seeded) against
the assembled K, imported files, scripts, vectors and pins. Each
failed test has a Wasm witness. A changed input triggers a fresh
sweep. The [category](validation/research.md), [gate record](compare/research.md),
[observation](driver/research.md), [command](commands/research.md) and
[gate digest](compare/research.md) samples run the fixed Wasm stage
before the full replay on surviving changes.

For the coordinated freeze, rebuild the records once from this
directory. Each file has at most 40 changes per sweep.

```bash
DT_REFRESH_SWEEPS=1 ./check.sh k
```

The ten groups have 3,674 K implementation lines. The shared modules
add 2,616 implementation lines, 2,249 K test lines and the unchanged
292-line schema. The unchanged vendor sources total 11,301 K lines.
Excluded root scaffolding includes 425 Rust adapter and control lines, another
946 Rust lines under oracle, 2,417 Python, 343 K, 32 JavaScript
and 38 shell lines.
The Python scripts handle staging, oracle extraction, comparisons,
publication checks and accounting. See the [generator](generate/README.md)
for the read and navigation harnesses. Generated bindings and vector data are excluded.
