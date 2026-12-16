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
| inherited_target, shared_build_directory, native_cache, reserve_caches | cache | K classifies resources. Rust retains fields and sets the environment. |
| prebuilt, publishes, shared_products, simulator, simctl_trace | Guard fields | Rust retains the product and trace paths. |
| Guard::is_private_workspace_build, prepare | plan bit 32 | K decides private preparation and emits the tools JSON. Rust invokes the plan or shell and publishes the result. |
| Guard::counts, shell_command, shell, finish, Drop | counts, step (6, 4) | K reads audit lines, constructs shell argv and requests spawn and drain. Rust implements the separate shell_command entry, applies environment, supplies process results and owns the Drop latch. |
| Step, joined, assignments, words, steps | steps | K builds an ordered token table including nested shell assignments. Rust materializes Step values. |
| chained_bun_steps | chain | K quotes the commands and returns end offsets. |
| Targets, Default, new, add | workspace, lookup | Rust projects raw target metadata. K resolves members, target names, kind conflicts and header fallbacks on demand. |
| TestEvidence, Default, required, satisfied | rules, judge, evidence | K owns per-filter and per-harness progress, including exact matches, ignored runs and Bun summaries. |
| needs_test_evidence, refuse_empty_tests | evidence, refusal | K decides evidence requirements and the verdict and emits the diagnostic. Rust preserves previous failure and applies the code and message. |
| libtest_count | count | K checks UTF-8, parses decimal summaries and supports checked and wrapping addition. |
| Workspaces, check, shell_prepare, mismatched, Clone, Default, Debug, PartialEq | identify | K decides mismatch and field updates. Rust stores, displays and compares the optional roots. |
| relative_manifest | relative | K folds path components into loaned bytes. |
| identify | step (3), identify | Rust supplies commands, sorted unique candidates and Git's listing. K normalizes, checks tracking and canonical paths, issues locate-project, decodes JSON and selects roots. |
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
a separate contract test. A clean check runs both full group suites.
The local core and summarize modes split that work when running the
two suites separately. Summarize checks the installed adapter files,
test sources, vectors, compiler and K hashes before reading the logs.
Neither mode alone gives a clean run. The graph probe is separate from
the lead's combined check. See NOTES.md for staging details.

Use bash check.sh bench for paired release measurements of libtest_count.
Keep shipping Rust. There is no dependent of exact-loop at this pin.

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
run after building, use bash check.sh generate 2000. The first 128
product answers also feed a Wasm replay. The contract probe checks
missing calls, changed successful returns and substitution of the
unchallenged return sequence. A named-thread trace records direct
calls in each original test. A worker without that name gives the
test no credit.

The historical sample is bound to oracle/sweep/order and original.json.
For a changed products file run python3 -B oracle/change.py sweep products
with TMPDIR in scratch. Review the raw TSV, run oracle/edges.py and
oracle/late.py, and refresh oracle/changed/ from the target. The ledger
checks signatures and replays the unchanged program. Run the separate
joined graph with python3 -B oracle/graph.py.

## Source accounting

The 15 K files contain 1,917 lines before vendoring. The adapter uses
512 Rust lines including controls and observation, plus 149 Python
lines for installation. The oracle has 421 Rust lines, 1,171 Python
lines, 425 JavaScript lines and 95 K lines. Counts exclude fixtures,
vendored files, reproducers and generated bindings.
