# Contract CLI targets

## Integration

Stock `cargo test --offline --locked --no-fail-fast -p contract -p exact-agent-mcp -- --test-threads=2`
exited 101. Contract passed 2,275 tests, failed 116 and ignored four.
The dependent passed 19. All 22 assigned tests passed. The baseline
and full adapted logs are in `scratch/stock.log` and
`scratch/target/cli-targets/integration.log`. The unmodified suite ended
with the following output.

```text
error: 5 targets failed:
    `-p contract --test it`
    `-p contract --test llp1248_wave1`
    `-p contract --test pages`
    `-p contract --test ported`
    `-p contract --test vnext`
```

For example, `tests/it/alert_parts.rs:38` unwrapped a refusal with
`reason: Table, detail: "regions.container"`. Another assertion at
line 250 expected a keyed row to move. All the failing test files
are outside this group's assignment. The check compares failure names
with multiplicity, so a change cannot hide behind an equal total.
Rung 3 remains open.

## Watcher resource limit

The expanded adapter run passed 2,274 Contract tests, failed 117 and
ignored four. The extra failure was in a different preflight group.
All 22 assigned and 19 dependent tests passed. The two-thread log is
in `scratch/threaded-integration.log`. Repeating all preflight tests
with one test thread produced 76 passes and the same error.

```text
regressions::interrupted_publication_recovers_before_retrying
contract/cli/tests/preflight/regressions.rs:766:9
Too many open files (os error 24)
```

That line checks the return from Linux inotify_init1. A separate
Python process calling just libc.inotify_init1 with O_CLOEXEC and
O_NONBLOCK returned -1 with errno 24 as well. This reproduces the
resource failure outside Contract. No host limits or test assertions
were changed. The full comparison correctly rejected the extra failure.

## Missing owners

At integration commit `aa4e82d684`, the packages, manifest, imports
and graph groups each contained only a coverage ledger. The frozen
records describe layouts. They do not execute the following operations.

* `src/module_targets.rs` needs package resolution and declaration
  identity with ordered consultations, a graph source-location map
  and a manifest owner for saved admissions. The K callbacks can
  choose the next declaration to request. The caller still performs
  resolution, entry validation and digest checks. Sidecar encoding,
  reading, entry roles, compiled call and event attribution, source
  roots, map construction and binding publication remain in Rust.
  Version prereleases, build metadata and parse errors also need the
  remaining semver parser.
* `src/preflight.rs` needs the manifest and package owners for
  inspected declarations, typed requirements and serde rejection
  details, and the loader to run an application from its path.
  K starts from a typed loan for package checking. Rust still decodes
  the raw operation and grant variants, appends local modules and
  resolves source diagnostic file paths.
* `src/sources/preflight.rs` needs the live loader, session, graph,
  import scopes, watch state and syntax tree walk. Raw edge
  enumeration, call collection, source loading, local tag resolution,
  watch admission, saved package records, lookup observation and
  final source ownership remain in Rust. K evaluates the entry decision,
  orders diagnostic rows and walks the supplied component graph.

[NOTES.md](NOTES.md) specifies the leases and inputs requested from
the lead. The Rust stand-ins run only in the comparison overlay.
The two tests remain replayed at the implemented boundaries.

## Friction

The joined spelling dependency uses two spaces per level. The schema
uses tabs. Combining the originals failed with `K line 430: mixed
indentation`. The join uses `expandtabs(2)` on the temporary text and
keeps both vendored files unchanged. I would like to import the two
sets of private helpers with their original indentation.

The path writer first used `cli_package_admission_path(src, edit dst.as_mut_slice())`.
The checker required the destination label. The working form uses
`cli_package_admission_path(path: src, edit dst: dst.as_mut_slice())`.
The compiler also reported `LSR0108` when parameter types matched
in the version comparison. I used `cli_targets_version_order(v:,w:)`.
Short positional arguments would be convenient for local comparisons.

A record constant for the invalid version marker produced
`K line 1659: expected fn or pub fn` with the untyped declaration
`const CLI_TARGETS_BAD=CliTargetsVersion(...)`. A K helper now
constructs the marker. It would be useful to infer the constant's type
from the constructor. No compiler modification or Rust escape was
needed for these issues.
