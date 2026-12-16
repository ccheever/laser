# Revision checks

This group owns the checks portion of exact-loop. The table is the interface
plan. See coverage.csv for what is implemented and NOTES.md for call layouts.
The public rows come from ../types.lsrk. The caller lends input tables for a
call and owns the published result buffers until release. No pointer survives
a host request. Operation numbers follow ../PLAN.md.

| Rust item | K counterpart | State and publication |
|---|---|---|
| CheckOptions (root, range, deny) | LoCheckOptions | Invocation lends path and range IDs |
| CheckReport (all fields), CheckFinding (all fields) | LoCheckReport, LoCheckFinding | Revision builds ordered findings, counts and status, transfers completed report |
| Generator (name, command, outputs), validate | LoGenerator, lo_checks_validate | Revision borrows row and checks paths before execution |
| REVISION_TABLE, PRIVACY_EXEMPTIONS, exemptions::FILE | LO_CHECKS_REVISION, LO_CHECKS_EXEMPTIONS | Read-only UTF-8 |
| check_schema | lo_checks_step 1 | Revision validates table before use |
| default_deny | lo_checks_default_deny | Caller supplies environment, receives path |
| check, check_fixture, check_inputs, inspect | lo_checks_step 2 | Revision owns scope, rule set, counters and cache through scan |
| CheckReport::declare, declared::undeclared | lo_checks_declared | Declaration pass owns matching, path stack and misses in input order |
| for_gate, submission_message | lo_checks_gate, lo_checks_message | Revision publishes failures in finding order, before integration |
| format::refusals, refusals_with, SCRIPT, SWIFT_SCRIPT | lo_checks_step 3, lo_checks_format, LO_CHECKS_RUSTFMT, LO_CHECKS_SWIFT | Batch owns ordered additions, change sets and retry policy. Host runs tools |
| exemptions::Table, Count (all fields), apply | lo_checks_step 4, LoExemptionCount | Revision marks removals, counts distinct lines per row, publishes stale rows last |
| file_cache::FileCache, open, contains, packed, read_loose, record, flush, publications | lo_checks_step 5, lo_checks_cache | Scope owns loose, packed and fresh entries. Publish before unlink and keep previous publications after failure |
| substitutes::scan | lo_checks_substitutes | K scans runtime paths and writes each matching line once. Report owner appends findings |

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, LASER_CACHE_DIR
and CARGO_TARGET_DIR set as in PORTING.md. Run `bash check.sh bench` for
paired optimized scans of the same runtime source. Alternate first runner,
check every output and report elapsed times and process peak RSS separately.
This baseline cannot establish performance parity.

## Implemented boundary

The names above describe the intended revision interface. The only effectful
entry implemented is operation 5 for publishing a serialized pack. Operations
1 through 4, the complete report interface and the file-cache open and retire
loops still need implementation. The step does not dispatch those operations.
See NOTES.md for the private state and reply layout.

The table below drops the common lo_checks_ prefix. Entries accept scalar
values and byte or numeric slices. The adapter lends storage, grows it on
capacity returns, and owns each resulting Rust projection. The ABI bindings
are generated in scratch.

| Entries | K ownership | Remaining Rust |
|---|---|---|
| substitutes | Runtime scope, specifiers, Unicode token boundaries and ordered matching lines | Appending a CheckFinding through the caller's report method |
| inspect, validate, gate, drift, reserved | File and cap flags, generator shape, invocation conditions, generated hash comparison and reserved domains | Revision and commit walks, schema and deny list, generator commands, diagnostics and report |
| privacy, author, trailer_start | Internal hosts, private addresses, legal lines, trailer boundaries and identity spans | Other patterns, URL and color masking, user regex compilation and category iteration |
| scope, key, unowned | Scope framing, shared artifact keys, policy lookup and suggested directory length | Owner TOML and input projections, scope context formatting |
| includes, target, declared | Ordered captures, repository normalization and path matching | Package and unit iteration, declaration cache and messages |
| additions, marker, conflicts, format, retry | Added-line triples, paired marker decisions, sparse overlap and retry condition | Grouping by file, git, toolchain TOML, command construction, concurrency, cleanup and diagnostic rendering |
| exemption_path, exemption_row, eligible, line, exemptions, header | Path and row validation, candidates, line selection, distinct matches, removal union and header locations | TOML, regex matching, report rebuilding and stale messages |
| insert, find, entry, digest, hash, pack_valid, cache, step | Ordered key storage and slots, pack names and hashes, flush and compaction decisions, temporary-file publication and cleanup | Report values, JSON, listing, directory paths, reading packs and removing old packs |

The group contains 966 lines of production K including the two-line Unicode
table. The two base snapshot files are separate. Scaffolding at this
checkpoint has 472 lines in oracle/adapter and 1,356 directly in oracle
(Python, Rust, C, K tests and Node), excluding data, sweep logs and generated
bindings. None of the scaffolding counts toward source coverage.

## Reproduction

Set EXACT3_PIN for an archive without Git metadata and K_PIN for the
compiler in addition to the variables above. Use the pinned Rust toolchain.
The default check uses three isolated Cargo targets. It appends test-only
harvesters in one copy and creates an indexed fixture of the tree for
discovery in the other runs. It verifies the originals against the pin and
includes ignored cases. It runs stock before applying the replacements.
It also checks the contract with each adapter entry individually bypassed
and runs selected originals with named bypasses. The driver also reruns failed formatter cases alone. A stock failure stays in
the evidence. The comparison fails if the adapter adds any failing names.

For a Rust-free build and three-arm replay use bash check.sh dev.
Use bash check.sh fault for the Node replay and bash check.sh sweep for
the sampled source faults. Sweep results are reused only with matching
implementation, dependencies, replay harness, vector and compiler hashes.
Use bash check.sh record only to regenerate vectors from the pinned oracle.

Run `bash check.sh joined` for the optional seven-group graph check.
It stages production code with the lead's import resolver, builds the native
and Wasm graph, runs the record probe and compares every checks vector
through the release Wasm exports. It records oracle/combined.json. This
probe uses only the graph stage. The lead still owns the inventory check,
group launches, full adapter and dependent gate. The normal group driver
also compares the same vectors directly against its own release Wasm.
