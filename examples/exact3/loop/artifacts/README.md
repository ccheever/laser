# Hourly artifacts

This experimental group covers the eight paths in coverage.csv. The
production fragments in order form one artifacts.lsrk module. The
following table omits the lo_artifacts_ prefix on K functions. A Rust
entry in the owner column is still required on the adapter path.

| Rust interface | K entry or projection | Ownership and remaining Rust |
|---|---|---|
| planned_private_targets | private_targets | K expands early-target slots and sorts and deduplicates unit IDs. Rust loads Units, enumerates tiers and supplies Dispatch layouts. |
| Plan, Default, Clone, runs, build_cpu | plan, accumulate | K chooses build and documentation argv and folds execution statistics. Rust retains the plan, tools, executable snapshots, CPU charge and per-run environment. |
| Plan::key, check_key | key | K parses, sorts assignments and serializes JSON. Rust suppresses the key on workspace mismatch. |
| Plan::cacheable, for_command | parse | Rust checks documentation, clones snapshots, replaces args from K and zeros CPU. |
| Plan::build | plan, metadata, products, diagnostic, script | K decodes Cargo JSON, selects packages and executables, writes headers, package variables and sorted tool JSON. Rust supplies commands, path lists, toolchain lookup and snapshot acquisition. |
| Plan::execute | accumulate, documentation | K folds shared LoOutput rows, stops at timeout and filters JSON. Rust launches the snapshots, applies deadlines, retains the log and appends headers. |
| option_values | option | K returns the subspan, next-word marker or absence. Rust steps through the caller's borrowed words. |
| undeclared, shared_writer, guard_declared | policy | K decides three bits. Rust projects facts about the unit and its commands. |
| Guard, new, directory, own_target | script, step (4) | K writes the private Cargo, wrapper and simulator programs and orders release. Rust owns the temporary directory, modes, PATH and target leases. |
| inherited_target, shared_build_directory, native_cache, reserve_caches | cache | K classifies resources. K emits guard variable settings and removals. Rust passes field values and calls Command. |
| prebuilt, publishes, shared_products, simulator, simctl_trace | environment | K consumes LoGuard and joins lists and relative paths. Rust owns the OS objects. |
| Guard::is_private_workspace_build, prepare | plan bit 32 | K decides private preparation and emits the tools JSON. Rust invokes the plan or shell and publishes the result. |
| Guard::counts, shell_command, shell, finish, Drop | counts, environment, step (6, 4) | K reads audit lines, constructs shell argv and requests spawn and drain. Rust implements the separate shell_command entry, applies environment, supplies process results and owns the Drop latch. |
| Step, joined, assignments, words, steps | steps | K builds an ordered token table including nested shell assignments. Rust materializes Step values. |
| chained_bun_steps | chain | K quotes the commands and returns end offsets. |
| Targets, Default, new, add | workspace, lookup | Rust transports length-prefixed package rows. K indexes typed targets and resolves members, target names, kind conflicts and header fallbacks on demand. |
| TestEvidence, Default, required, satisfied | rules, judge, evidence | K owns per-filter and per-harness progress, including exact matches, ignored runs and Bun summaries. |
| needs_test_evidence, refuse_empty_tests | evidence, publish | K preserves prior failure and emits the code, success and appended log. Rust copies bytes and fields to Output. |
| libtest_count | count | K checks UTF-8, parses decimal summaries and supports checked and wrapping addition. |
| Workspaces, check, shell_prepare, mismatched, Clone, Default, Debug, PartialEq | identify, assign | K resolves sorted project IDs and decides mismatch and field updates. Rust stores, displays and compares the optional roots. |
| relative_manifest | relative | K folds path components into loaned bytes. |
| identify | candidates, assign, step (3), extend | Rust supplies unit fields and Git's listing. K parses, sorts and deduplicates candidates, normalizes, checks tracking and canonical paths, issues locate-project, decodes JSON and selects roots. |
| directory, reexported as workspace_directory | directory | K lends workspace and path spans to the shared lo_digest implementation. |

## Running the checks

Use bash check.sh from this directory with LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set to the compiler,
checker, writable caches and pinned Exact3 workspace respectively. Use
the pinned Rust toolchain. Set EXACT3_PIN when using a Git-free snapshot.
The driver uses Cargo offline and locked. It copies the workspace to a
disposable directory, adds an index for tracked-file tests and uses a
different Cargo target for the second copy with adapters installed.
The stock and adapted commands include ignored cases. A new failure
name fails the check. Existing stock failures remain in evidence.json.

The check regenerates Rust answers and compares the committed vectors.
It builds native and Wasm with Lean, replays optimized, sanitizer and
Pilot tests, runs the Wasm ABI, rejects seeded faults, checks a cached
kmutate sample and substitutes an error at each generated binding in
a separate contract test. A final Rust probe checks count and time
overflow under all four independent debug and overflow settings. A clean check runs both full group suites.
The local core and summarize modes split that work when running the
two suites separately. Summarize checks the installed adapter files,
test sources, vectors, compiler and K hashes before reading the logs.
Neither mode alone gives a clean run.
Both the full check and summarize repeat the worker and toolchain
child cases with the observation variable restored. A separate set of
12 three-arm cases uses the landed dispatch, process, storage and
schedule modules. It reads processor and worker fixtures from the
pinned test, tests recorded outputs and checks that each of the 14
original cases reached the artifact bindings directly or in its child. The graph probe is separate from
the lead's combined check. See NOTES.md for staging details.

Use bash check.sh bench for paired release measurements of libtest_count.
After a build, export RUST_TREE and run python3 -B oracle/guard_bench/run.py
for the 400-pass Command timing and allocation comparison. Pass 40 as an
argument for the shorter baseline. Keep shipping Rust. There is no dependent of exact-loop at this pin.

## Projection details

All input bytes remain live through a synchronous call. Commands use
UTF-8. A span stores its byte offset in bits 32 through 63 and its
length in bits 0 through 31. The all-ones word marks absence and the
preceding word requests a larger loan where specified. Scratch is
unpublished until success. The effect protocol is in NOTES.md.

* steps emits the preceding separator span, assignment count, word
  count, assignments and words per simple command. The returned high
  word counts table words and the low word counts bytes.
* parse writes counts of compilation words, runtime args and environment
  pairs, manifest span, build-only, run, workspace-test, target-selector
  and explicit-doc flags. Then come sorted key/value pairs, compilation
  words and runtime args. key returns a JSON length, zero for no key
  and u32::MAX for a short loan.
* evidence takes five spans per target for manifest, member directory,
  source, name and first kind. Its bits mean required and satisfied.
  Four requests more space. The caller keeps the output log.
* plan writes argv as u32 little-endian byte lengths and byte strings.
  See plan.lsrk for its decision bits. private_targets consumes the
  tier rows in targets.lsrk and emits sorted name/ID pairs with an
  absent ID introducing each name, even when no unit uses it.

* metadata reads Cargo JSON and framed specs. Values 0, 1 and 2 mean
  empty, selected and selected with doctests. A JSON error stores
  its cursor in the high word and code in the low word. diagnostic
  renders its public message. products emits run count, binary count
  and byte count. Each run has framed executable, working directory
  and header fields, then key/value frames and an empty key. Sorted
  binary pairs and one framed tools JSON object finish the output.

## Generated comparisons and mutation records

The default check runs a seeded million iterations against the pinned
crate. The private Rust harness includes original Plan expressions
from the scratch copy. JSON test construction and environment
canonicalization belong only to the oracle. For a short development
run after building, use bash check.sh generate 2000. The additional three-arm and Wasm checks cover
128 products, 78 published outcomes, seven test-path calls, 90 catalog
cases and 48 guard environments. For a shorter test of this group use
bash check.sh ownership. The inventory mode compares every text input
read by the tool audit and runs its three rejection fixtures.
The contract probe derives entries from generated Rust bindings.
The stock harness supplies scalar answers and the protocol supplies
transport statuses. Omitting each call must fail, and returning a
different successful value must also fail. A Rust answer substituted
after the challenge passes ordinary equality and therefore fails the
required sensitivity condition. A named-thread trace records direct
calls in each original test. A worker without that name gives the
test no credit.

The historical sample is bound to oracle/sweep/order and original.json.
For a changed file run python3 -B oracle/change.py sweep NAME
with TMPDIR in scratch. Review the raw TSV and refresh oracle/changed/
from the target. Products has follow-ups in edges.py and late.py.
Use retest.py for verdict and environment_retest.py for environment.
The latter checks all possible columns of the ambiguous operator. The ledger
checks signatures and replays the unchanged program. The earlier seven-group
probe is in oracle/graph.py. At 2eb275736a the lead's assembly lacks
the JSON import mapping. Run python3 -B oracle/children/join.py for
the separate 16-group probe with the six temporary import changes.
The original rejected ownership run and isolated simulator retries
are retained in oracle/timeout.

## Additional projections

* publish consumes a stream of package and target frames. The target
  table stays private to K. The caller supplies the six LoOutput words,
  unpublished text storage and scratch. Return 4 requests a larger
  loan and 5 indicates invalid input. Success returns the suffix size.
* candidates reads the shared unit catalog in batches, with a 28-word
  projection per unit. It returns the sorted manifest spans and three
  words per unit. assign takes the requested workspace resolutions in
  that order and publishes the check and shell root IDs and flags.
  extend loans a larger reply buffer before resumption.
* environment reads the 19 fields in LoGuard order. Path fields may
  contain arbitrary OS bytes. Text fields use spans and lists use
  little-endian u32 lengths. Each returned operation is a key frame
  followed by a value frame. An all-ones value length removes a key.
* paths filters ordered regex spans using the source line, suffix and
  fixture marker. The regex and filesystem inventory are test-local
  Rust. The isolated examples, refusal fixtures and full inventory
  comparison use the same Rust pattern.

## Source accounting

The 19 K files contain 2,308 lines before vendoring. The adapter uses
638 Rust lines including controls and observation, plus 135 Python
lines for installation. The oracle has 861 Rust lines, 1,723 Python
lines, 629 JavaScript lines and 132 K lines. Counts exclude fixtures,
vendored files, reproducers and generated bindings.
