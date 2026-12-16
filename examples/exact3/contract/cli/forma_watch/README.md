# Forma watch

The group joins the files in sources.txt in order after the frozen CLI schema.
The server owns the session. A path, string, job, graph or snapshot ID
denotes an immutable value pinned for the lifetime of its last reference.
Use the same ID for equal values, except for params where identity matters.
Drop every lease on close. Never transfer a slice into the worker.
A short destination is unpublished and can be retried with more backing.

## Interface and intended ownership

| Rust item | K entry or schema | Owner and lifetime |
|---|---|---|
| check::Job (root, dir, key, inputs, manifests, print) | CliJob | Immutable build request held through completion |
| check::Checker | CliChecker | Session owns worker, latest send, key verdicts and 64 ordered completions |
| fingerprint, fingerprint_read | cli_fingerprint, cli_fingerprint_read | Build attempt owns traversal stack, seen directories and sorted lines |
| Checker::made | cli_checker_made | Session resets successful keys, retains failures |
| Checker::poll | cli_checker_poll | Consumes completed jobs in channel order, clears disconnected worker |
| Checker::known | cli_checker_known | Session asks for a fingerprint lazily, then issues at most one send |
| Checker::failed, seen_failed, seen_passed, busy | cli_checker_failed, cli_checker_seen_failed, cli_checker_seen_passed, cli_checker_busy | Borrow last poll, refreshing first for failed and busy |
| walk::Walk (key, design, owned, graph) | CliWalk | Server pins graph, Contract base, file reads and checks per request |
| digest_of, facts | cli_digest_of, cli_facts | Read attempt owns digests, manifest and module observations |
| Walk::params_design, inputs, facts | cli_params_design, cli_walk_inputs, cli_walk_facts | Walk lends the ordered reads and parameter dependencies |
| Server::recheck, walk | cli_recheck, cli_walk | Server invalidates checked request or publishes fresh graph |
| Server::sources_key, app_params, slot_chains | cli_sources_key, cli_app_params, cli_slot_chains | Session pins params by source and design facts, slots by params identity |
| retention_key | cli_retention_key | Attempt owns folded name set, references and output |
| scrub::Base | CliBase | Server holds files, snapshot, expressions, retention, key and params until reopen or close |
| Server::scrub_fold | cli_scrub_fold | Gesture owns base, frame owns operations and reply, no writes |
| Server::write_checks | cli_write_checks | Proposal owns role, package, slot, row and param checks. Session keeps reusable compilation |

Names describe the target. See coverage.csv and NOTES.md for implemented
boundaries. All unported operations remain with Rust. The five integration
files stay unchanged in Rust. Use RUST_TREE pointing at the pinned workspace
and run ./check.sh with the lane tools and caches exported.

## Running and current limits

From the group directory run `./check.sh` for the full gate. The script
uses LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN,
EXACT3_PIN and RUST_TREE. In this lane it defaults RUST_TREE to the
disposable reference. All builds go in scratch, including the isolated
copy of Contract used for stock and adapter measurements. The original
test inputs, assertions and filters are unchanged. A comparison runs the
nine private tests and all five assigned integration files, then the
full Contract and exact-agent-mcp suites. New failures are errors. An
existing stock failure still prevents a claim that the suite passes.

* `./check.sh --k-only` builds the joined library, replays fixed vectors
  and checks Wasm without reading the Rust workspace.
* `./check.sh core` also compares the original Rust methods with K,
  writing core.json in the forma-watch build directory.
* `./check.sh bench` prints optimized Rust, K and repeated Rust times in
  nanoseconds for each rotated triple. See research.md for interpretation.
* `python3 -Bu oracle/sweep.py checker names walk scrub retention fingerprint`
  runs only the mutation stage with the lane environment active. The
  compiler, staged code, tests and replay command determine cache reuse.

K implements the interned verdict cache, file observation decisions,
SHA-256, fact and fingerprint lines, directory identity and order, slot
name scanning, retention classification, stale and touched sets, and
write-check dispatch. Rust still owns the server, channels, job payloads,
value interning, filesystem calls and path conversions, graph and
compilation, structured design serialization, the actual plans, retained
snapshot values and reply JSON. The local experiment leaves shipping
Rust in place. The status of each row and the last completed gates are
in coverage.csv and REPORT.md.

Scaffolding comprises 294 Rust oracle lines, 285 Rust adapter lines
under oracle/adapter, 651 Python staging and check lines, 431 K test
lines and eight lines of Wasm driver code. It receives no port credit. The producer's request shims are
read from forma_edit at build time. Generated FFI and test files are
build output. The standalone private-method probes use verbatim source
ranges because the CLI methods are private to a binary. The Cargo suites
are the crate-level oracle. The reference and adapters run sequentially.

## How to read the comparisons

The probe in oracle/observations.rs supplies controlled canonical targets,
stamp observations, graph presence, manifest reads and module values
to the original private freshness method. It records both the decision
and the retained stamp. The slot probe uses the original change filter
and deletion logic on absent, valid and failed parse results. The K
replay reads their committed observations from oracle/observations.tsv.
The filesystem comparison in oracle/fingerprint.rs uses real directories.

A separate native control exercises each scalar or slice watch binding
referenced by the adapter. For each one the control first calls K, then
has the binding return the same scalar from Rust without entering K.
The call witness must reject the second run. This tests the witness at
the binding boundary. It cannot prove that a caller uses the answer.
The integration trace records successful entries per test in separate
processes. Treat these as evidence about which inputs reached K. They
do not establish ownership of a whole module.

The fixed-vector sweeps record the actual command and the hash of the
staged files. A survivor is an error unless the exact file, line, source
and operator substitution appear in mutation-survivors.tsv along with
an equivalence argument. Read oracle/initial-evidence.json for prior
runs and their invalidations.
