# Publication data

The interface below maps the Rust surface to its K destination, including
crate-visible items. See coverage.csv for what is implemented. Shared rows
come from ../types.lsrk. Each invocation borrows one immutable plan generation.
Data owns private drafts until success. The caller discards the whole scratch
prefix on a negative length. Strings are UTF-8, lengths and indexes u32,
byte totals u64. Optional handles start at one.

| Rust item (under app_data) | K destination | State and transfer |
|---|---|---|
| MODULE, WASM_DIGEST | WEB_DATA_MODULE, WEB_DATA_WASM_DIGEST | Static byte strings |
| Input::TypeScript, Input::Wasm | WebAppInput tags 0, 1 | Data transfers inputs and module or digest to publication |
| specialize | web_data_specialize | Data selects the carrier and replaces the plan only after validation |
| esm::Inputs | web_data_files and shared WebFile | K builds an ordered map and returns its flat representation |
| esm::AppModule and asset_path, exports, local_imports | WebAppModule source, exports, imports | Data owns paths, export set and linked assets |
| esm::AppModule::attach | web_data_files | K merges assets. Rust extends exports and assigns the module to facts |
| esm::AppModule::enabled, esm::enabled | web_data_enabled | Read path and export presence |
| esm::AppModule::has_source, esm::resource | web_data_has_source, web_data_resource | Query the frozen export set |
| esm::read_module, esm::prepare | web_data_read_module, web_data_prepare | Data owns import queue, input limits, linked bytes and hashes. Host performs file operations |
| esm::encode_arg, esm::source_arguments, esm::arguments | web_data_encode_arg, web_data_source_arguments, web_data_arguments | Data owns argument expression bytes using borrowed type rows |
| esm::page_calls, esm::resource_row | web_data_page_calls, web_data_resource_row | Data selects deferred calls and writes rows |
| esm::runtime, esm::wire, esm::wire_route_gates | web_data_runtime, web_data_wire, web_data_wire_route_gates | Data owns dispatcher and hook bytes |
| esm::admit_resources | web_data_admit_resources | Data sequences checks on source family rows |
| rust::specialize | web_data_rust_specialize, web_data_report | Data owns evaluator protocol and diagnostic. Host owns child process |
| rust_plan::Refusal (RustBakeRefusal), id, detail, source | WebRustBakeRefusal with the same fields | Diagnostic strings belong to the attempt |
| Refusal::new, Refusal::at | web_data_refusal_new, web_data_refusal_at | Create refusal and attach source |
| rust_plan::Entry (RustBakeEntry), Entry::new | WebRustBakeEntry, web_rust_bake_entry_new | Facts lends indexes. Data selects known resources, ordered reads and unique names |
| Entry::names | web_rust_bake_entry_names | Borrow selected source set |
| Entry::evaluate | web_rust_bake_entry_evaluate | Data owns request identity, answer cache, order checks and first failure within one bake |
| Entry::fold | web_rust_bake_entry_fold | Data owns resource remapping and folded code before publication |
| types::SKIPPED, types::check | WEB_DATA_SKIPPED, web_data_types_check, web_data_report | Data owns signature outcome, location and diagnostic. Host runs checker |

Rust test-only Work, HomeAnswers and fixture helpers remain with the tests.
Use the port environment with RUST_TREE pointing to the pinned reference.
Run ./check.sh for verification or ./check.sh bench for paired samples.

## Current boundary

The table above describes destinations. The five source files are partial.
The following interfaces are in the joined production build.

* count.lsrk recognizes the canonical module and counts UTF-16 code units.
  It checks literal resource ownership, signatures, arguments and reads.
  vendor/active/resource_inputs.lsrk collects the argument, gate, each
  and page spans from the borrowed plan. entry.lsrk walks bytecode and selects fixed entries. evaluate.lsrk
  builds the request, maintains the serialized-key cache and checks
  record orders and wire values. The adapter delegates canonical value
  validation to the plan group’s value readers through evaluate.lsrk.
  fold.lsrk maps retained indices and rewrites reads.
  The facts join handles baked guard edits and list-limit diagnostics.
  registry.lsrk builds the selected names and answer type map in an
  arena, emits typed spans, and stores wire answers in request order.
  Rust recreates the public BTreeSet from selected plan loans. The
  adapter still owns the plan view, out-of-wire callback objects,
  settlement calls and builder. The three entry operations consume
  different projections. They do not yet form a complete entry owner.
* selection.lsrk checks resource and page membership. esm.lsrk owns
  forbidden names, the extra-byte read limit, import and path decisions,
  bundling mode, availability and overlapping edits.
  assets.lsrk frames hashes and emits asset paths. arguments.lsrk,
  runtime.lsrk and wire.lsrk encode arguments, rows, JS and hooks. Rust
  keeps source lookup, expression lowering, the OXC graph, file reads,
  local bundling, export sets and plan assignment. files.lsrk borrows
  the shared file map, inserts the source and emitted rows in their
  original order, then merges assets with later entries taking priority.
  The Rust boundary returns the required BTreeMap from K's ordered rows.
* protocol.lsrk selects the evaluator and checks its response frame.
  It consumes object and sequence Refusal fields with the base JSON
  reader. K skips unknown values iteratively, including ignored bytes
  and numbers outside the range of JSON values. Rust renders the
  malformed-input error text. types_check.lsrk selects
  the source plan, names, checker outcomes and byte positions.
  reports.lsrk imports the diagnostic owner's shared types, diagnostic_new
  and diagnostic_none. K builds both reports in a single byte pool. The
  adapter unpacks spans and coordinates, supplies source-map lookups,
  tools, processes, declarations, Plan serialization and the checker.
* requests.lsrk controls the checker, evaluator and module read jobs.
  Each host completion must match the epoch, serial and operation in
  the private job. Rust retains the file, process and checker handles.

The byte writers return a length, -1 for capacity, -2 for bad UTF-8
or -3 for an invalid descriptor. The read decoder instead returns
-2 minus the bad PC. A caller discards scratch on failure. Each entry
attempt owns its K arenas. Inputs and span tables last one call. The
caller lends the destination and cache buffers and retains opaque values.
The host boundary passes scalars and slices. The adapter applies only
to a disposable scratch copy and checks the original test files.

## Checks

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN and the reference's RUSTUP_TOOLCHAIN. Use a clean target
directory and set RUST_TREE to the pinned workspace for Rust checks.
On Linux the offline Cargo tests use the lead's socket restriction.
The harness joins sanitize, facts and data in the lead’s order. The vendor
files are unchanged selections from base snapshot 007, exact-plan and active.
The shared file map is a sibling import. The link vendor/diag/web_diag.lsrk
points at ../../diag/shared/diagnostic.lsrk relative to this directory.
Keep that provider alongside web when exporting the group. The ordinary
web join stages the import. There is no second diagnostic build.
Private tests live under oracle and stay out of the release artifact.

| Command | Work |
| --- | --- |
| ./check.sh k | Build and verify both targets, run three K arms and Node wasm32 using committed vectors without a Rust tree |
| ./check.sh vectors | Add Count extraction, native differential and nine dedicated faults. Writes the scratch vectors.json |
| ./check.sh harvest | Regenerate vectors with the reference in scratch and replay |
| ./check.sh mutations | Sample every production K file with kmutate. Append file names to rerun individual files |
| ./check.sh bench | Run seven optimized Count pairs and write baseline.json |
| ./check.sh | Rebuild, reharvest and compare, replay, audit mutations, run linked tests, write evidence.json and propagate failure |

On Darwin, the native clang driver uses the linker selected by xcrun.
Wasm uses wasm-ld. The comparison builds an example in the disposable
Cargo workspace and runs the executable identified by Cargo's JSON.
It does not assume a dependency directory or choose libraries by glob.

Each mutation run starts with a passing unchanged copy. kmutate uses
oracle/fast.py to run the affected K cases. For a surviving edit
oracle/million.py stages that copy through the web join, builds a
fresh library and runs the generated Rust comparisons. The check
reuses unchanged samples by their replay, compiler, implementation and
dependency hashes. When every edit fails during replay, the generated
control has a separate input record. For edits reaching the second
stage, the key also includes the assembled production K, side modules,
generated harness and its Rust includes. The retained samples from the audited revision name
their original control counts and are marked legacy. The audit matches
each edit to its own complete test report, including the names of failed
tests. The scratch audit directory keeps the tool's raw output in
*.raw.tsv and the checked decisions in *.tsv and audit.json. A build
failure, invalidated run or missing report cannot establish a refusal.

The full check requires the pinned browser and TypeScript tools and
the Rust wasm target. The captured failures are under oracle/failures.
The stock run uses a separate copy of the pinned workspace. The gate
checks all target counts, filtered runs, fixture exports, the dependent
and the exact failing names in each target. Regression checks can pass
with stock failures. The raw Cargo results and the full-pass flag stay
separate in evidence.json. Only a full pass can justify rung 3.

The Rust adapter fragments under oracle/adapter total 702 lines.
The other Rust harness files total 873 lines. The wasm runner is 14
lines. The 1,595 lines of Python in .py files stage inputs, install the adapter, construct
test cases, invoke the tools and collect results. All are scaffolding.
The generated Rust bindings stay in the target directory.

The scratch adapter asks web_data_specialize for the initial route before
reading a module. An unknown length of u64::MAX defers literal selection
until the file is available. The second call uses the actual byte count.
Under cfg(test), a trace after the call records each publication test
thread and its selected route. The literal comparison goes straight to
Count::read and records the successful K parse. The runner compares the
traced names with the test declarations in the original file. It also
records a SHA-256 hash of the library for the integration run.

For separate phases, run python3 -B oracle/harvest.py, ./check.sh vectors,
python3 -B oracle/limits.py, python3 -B oracle/bypass.py,
python3 -B oracle/review.py, ./check.sh mutations,
python3 -B oracle/suite.py --stock and python3 -B oracle/suite.py.
The stock run can also precede the other phases.
./check.sh collect combines the scratch phase reports into evidence.json.
Use one unchanged checkout and one target directory for those phases.
The benchmark has a separate scratch directory to preserve replay inputs.
The --scope option on suite.py runs the lane, library and dependent
tests. It always leaves full integration incomplete. The --resume option
continues the remaining batches from an existing scratch suite.

check.sh adds 27 shell lines and the Darwin driver adds eight Python
lines. The private K tests currently have 755
lines. None of those files count toward source ownership.
