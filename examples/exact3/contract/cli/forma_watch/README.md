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
