# Module door

The experimental K owner is integrated on lane/modules-door. The crate
directory is examples/exact3/modules/door. See coverage.csv, evidence.json,
research.md and BLOCKERS.md there. The shipping Rust source is unchanged.

## Coverage

All nine files reach rung 3 for the implemented behavior. None stop at
rungs 0, 1 or 2. None have a rung 4 review. Of the 3,991 lines in the brief,
209 are in two complete source files, 2,526 in five partial source files
and 1,256 in two replayed test files. The complete rows are bytes.rs and
reply.rs. The partial rows are handles.rs, lease.rs, lib.rs, streams.rs
and views.rs. This remains a partial crate port.

## Remaining work

* Generic stream T needs a foreign payload binding with borrow, clone
  and destruction. Rust currently owns the objects and calls closures.
* The generated owner interface returns copies. Rust retains references
  and public map and slice projections. The serialized public types
  need generic Serializer and Deserializer bindings. The adapter keeps
  serde derives. Private Debug output, Rust const evaluation and thread
  compatibility are unverified or unavailable. The adapter cannot track
  arbitrary external writes to public fields.
* The schema port lacks ModuleSchema::validate and HostSupportTable.
  K handles the subset of support lookup used by the door. Rust still
  validates the incoming schema. The stand-in omits digest generation.
  SessionGrants public builder maps and admission trace Debug stay Rust.
* The Wasm runtime cannot compile Arena owners. Only the scalar subset
  runs on Wasm. Native state uses append-only storage outside stream
  rings. Retired rows and byte pools need reclamation for long sessions.

Next steps depend on the missing schema port and compiler support for
foreign values, borrowed outputs and Wasm allocation. Recheck against
the full dependent set before considering replacement. The 2,301 lines
of Rust adapter and 1,775 lines of harness are excluded from coverage.

## Evidence

* Native K owner and schema library built and verified with Lean. The
  owner had 989 approved and 580 residual sites. The schema build had
  1258 approved and 641 residual sites. The isolated origin entry had no
  dynamic proof sites. Residual runtime checks stay enabled.
* 86 cases passed in each of native O3, native ASan/UBSan and Pilot.
  The replay covered 1,659 observations. All 37 independent edits were
  refused and 34 portable tests ran on Wasm.
* Cargo passed 15 original door tests and 4 original doubles tests on
  Rust and again through K, with none ignored. All 1,820 vector lines
  matched, including 109 full observations. With the K live-session
  guard inverted, 11 door tests and the dependent durable test failed.
  The first negative control used mismatched bindings. Its linker error
  and the corrections to earlier probes are recorded in research.md.
* The repository checks passed, including 22 budget regression tests.
  The README covers 121 distinct public names from the source files.
* Seven release pairs for five million interactive-auth checks had
  medians of 4.307 ms Rust and 8.627 ms K. Median process peak RSS was
  1,536 KiB for each. The baseline offers no whole-crate speed claim.

Rerun with the lane environment sourced, RUST_TREE pointing at the
pinned reference and ./check.sh in the crate directory. Use ./check.sh
bench for paired samples. No shipping code was replaced.
