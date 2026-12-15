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

The development dependent is exact-core-difftest. The unchanged Rust tests
remain the oracle. The host retains all behavior until an implementation
and adapter are recorded here. No scaffolding is counted as ported code.

## Reproduction

Run `./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN, RUST_TREE and CARGO_TARGET_DIR set. Use the pinned
Rust toolchain, Node, Python 3, clang and wasm-ld. Run `./check.sh bench`
for the paired bounded-draw workload. For the mutation sweep run
`kmutate lead/rng.lsrk --root . --run './oracle/mutate.sh rng' --max 65`.
The oracle and check scaffolding currently occupy 49 Rust lines,
143 Python, 33 K, 16 JavaScript and 20 shell. Adapter lines so far are zero.
K owns all seven random operations including advancement. The caller
retains a single state word, the collection and the selected element.
The first harness compiles the original rng.rs directly. Vectors are data.
