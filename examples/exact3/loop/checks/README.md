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
