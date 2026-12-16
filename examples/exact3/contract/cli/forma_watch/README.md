# Forma watch

The group joins the files in sources.txt in order after the frozen CLI schema.
The server owns the session. A path, string, job, graph or snapshot ID
denotes an immutable value pinned for the lifetime of its last reference.
The K store interns equal byte sequences. Params use lease identity.
Drop every lease on close. Never transfer a slice into the worker.
A short destination is unpublished and can be retried with more backing.

## Interface and intended ownership

| Rust item | K entry or schema | Owner and lifetime |
|---|---|---|
| check::Job (root, dir, key, inputs, manifests, print) | CliJob | Immutable build request held through completion |
| check::Checker | cli_fw_session, cli_fw_read, CliFwStore | Session owns worker, latest send, key verdicts and 64 ordered completions |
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
| retention_key | cli_fw_render, cli_retention_key, CliFwField | Attempt owns folded name set, references and output |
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
* `python3 -Bu oracle/new_sweep.py keybytes symbols session` checks
  the three new storage and rendering modules. Run
  `python3 -Bu oracle/ordering.py` for path ordering and the params key.
  The unchanged sweeps keep their compiler and vector hashes. Run
  `python3 -Bu oracle/try.py session` after a full build for an isolated
  4,096-event iteration.
* `./check.sh collect` replays the core and checks existing Cargo logs.
  Use it only with the matching stock, adapted, trace and input-replay
  runs in the scratch directory.

K owns the verdict cache, byte interning, pending job equality and live
storage, file observation decisions, SHA-256, fact and fingerprint
lines, directory identity, stable path sorting and deduplication, slot
name scanning, retention classification and serialization, stale and touched sets, and write-check dispatch.
Rust still supplies parser leaves, OS calls and channel messages, live
graphs and params, compilation, the planner, retained snapshots and
reply JSON. See NOTES.md for the join and BLOCKERS.md for the three
producer handoffs. The shipping Rust tree stays unchanged.

The group has 1,135 lines of K including its private records.
Scaffolding has 446 lines of Rust oracle code,
426 Rust adapter lines including order_adapter.rs,
951 Python staging and check lines, 736 K test lines,
34 lines of K reproducers and 8 Wasm driver lines.
These counts exclude generated files and vendored code. Scaffolding
receives no port credit.

The producer's request shims are read from forma_edit at build time. Generated FFI and test files are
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

The native controls discover calls in the adapter. Each binding gets a
successful probe, a probe with a perturbed return, a skipped call and
a successful call followed by a substituted Rust answer. Both faulty
variants must be rejected. The instrumented Cargo binaries log the
first successful call to each binding per process. The assigned and
private case traces must jointly cover every watch entry. Five cases
only reach watch through the separate setup replay in oracle/capture.py.
See oracle/input-replay.json for their file and key hashes. None of
these checks establishes complete ownership of a Rust source file.

The fixed-vector sweeps record the actual command and the hash of the
staged files. A survivor is an error unless the exact file, line, source
and operator substitution appear in mutation-survivors.tsv along with
an equivalence argument. Read oracle/initial-evidence.json for prior
runs and their invalidations.
