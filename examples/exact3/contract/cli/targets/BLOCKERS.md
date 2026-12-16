# Contract CLI targets

## Current integration

All three follow-up comparisons matched the stock failure list by
name. The final run on 3214567e passed 2,275 Contract tests, failed
116 and ignored four on both sides. All assigned and dependent tests
passed. The earlier intermittent failures below did not recur in
these runs. The current stock and integration logs live under
scratch/target/cli-targets. The source dependencies and their
affected ranges are listed below the earlier runs.

## Earlier integration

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

## Serial comparison

A second full run with one test thread passed 2,273 Contract tests,
failed 118 and ignored four. The watcher error recurred. The other
extra failure was a five-second timeout in a separate test module.

```text
action_related::action_arguments_cannot_grow_untyped_parameters_through_a_call_chain
contract/cli/tests/it/action_related.rs:47:17
action parameter inference did not terminate: alias
```

All 22 assigned and all 19 dependent tests passed in this run as well.
The full serial log is in `scratch/target/cli-targets/integration.log`.

The isolated watcher test subsequently passed. All 77 preflight
tests then passed together on the adapter without any change to the
tests or the host limits. The isolated action test hit its existing
five-second limit twice on the first input, reporting
`action parameter inference did not terminate: a{i}`.

The isolated stock Cargo action test passed in 0.35 s. A paired
run then used the same unchanged Rust test executable with each CLI
at its compiled-in path in scratch. Stock timed out on `[a{i}]` and
the adapted CLI passed all four inputs in 0.28 s. The comparison
records both outcomes and the CLI and test binary hashes. The timeout
is intermittent on both sides. These retries do not erase either
full-suite result.

## Missing owners

At integration commit `aa4e82d684`, the packages, manifest, imports
and graph groups each contained only a coverage ledger. The frozen
records describe layouts. They do not execute the following operations.

* `src/module_targets.rs` needs package resolution and declaration
  identity with ordered consultations, a graph source-location map
  and a manifest owner for saved admissions. The K callbacks can
  choose the next declaration to request. The caller still performs
  resolution, entry validation and digest checks. Sidecar reading,
  re-encoding an admitted primary record, entry roles, compiled call
  and event extraction, map construction and binding publication
  remain in Rust. Initial encoding and source roots are now in K.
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
  enumeration, call collection, source loading, tag enumeration,
  watch admission, saved package records, lookup observation and
  final source ownership remain in Rust. K evaluates the entry decision,
  orders diagnostic rows and walks the supplied component graph.

[NOTES.md](NOTES.md) specifies the leases and inputs requested from
the lead. The Rust stand-ins run only in the comparison overlay.
The two tests remain replayed at the implemented boundaries.

## Admission dependency and line accounting

The missing capability for module_targets.rs is a live package
resolution and declaration lease. The frozen layout cannot answer
a lookup or retain a selected package through manifest and map reads.
[declaration.lsrk](repro/declaration.lsrk) shows the same digest with
an absent and a supplied reply. Stage shared.lsrk beside it to run it.
The directly affected spans at the pin are lines 43–85, 456–513,
528–1074, 1140–1160 and 1295–1330, or 705 physical lines including
their declarations and comments. These are spans touched by the
missing dependency, not an estimate of all unported lines. The
decoder still uses serde for SavedAdmission, SavedPackage, PackageStep
and ProviderIdentity. The reader calls std::fs::read. Rust still
extracts clipboard and compiled-plan facts, handles semver errors
and publishes bindings. The initial writer uses the shared records,
base JSON quoting and the snapshot 007 SHA-256 implementation.

[loan.lsrk](repro/loan.lsrk) exposes the single-transaction ABI limit
on the admission boundary. A byte count of 2^32 cannot cross that
boundary as one slice. The existing growth policy caps at u32::MAX,
but transport framing, the writer and arbitrarily large individual
fields still need a segmented protocol. This is a port limitation.
The file does not establish a compiler bug.

## Source loader dependency

The missing capability for src/sources/preflight.rs is the live graph
loader with scoped source and observation leases. The directly affected
spans are lines 16–58, 66–161, 230–530, 537–670 and 732–863,
or 706 physical lines including comments. This includes mixed functions
whose individual decisions already run in K. The existing shared
source_graph operations seal a tail and track package icons. They cannot
read a source, walk its syntax, or resume a suspended loader session.
Rust still calls read_entry_source, contract_lower::module_tags and
contract_syntax::scope, resolves spans and observes paths.
[graph.lsrk](repro/graph.lsrk) isolates the graph ID and the missing
source loan. Stage shared.lsrk beside it. This is a dependency example,
not a compiler rejection.

## Inspected manifest dependency

The missing capability for src/preflight.rs is an inspected manifest
loan with raw declaration values, typed document errors and resolved
file identities. This affects lines 52–66, 68–136 and 154–254,
or 185 physical lines including mixed declarations and methods.
The tool-entry batch in shared/manifest_tools handles tool membership.
It cannot recover an inspection's original failures from a Value root.
[manifest.lsrk](repro/manifest.lsrk) illustrates this distinction with
the frozen CliManifest. Stage shared.lsrk beside it. Rust still calls
Path::canonicalize and can deserialize ModuleRequirements, Requirements,
InterfaceRequirements, ModuleOperation, Operation, GrantSpec and
LegacySetting when K asks for the original decoder. The fallback also removes
provider settings in Rust.

## Friction

[arena_view.lsrk](repro/arena_view.lsrk) produces LSR0107 on 3214567e
at rows.as_slice(). The K sidecar writer passes Arena[CliSavedPackage]
to its private helper. I would like to borrow a Slice[CliSavedPackage]
from that arena without copying it. This workaround holds back zero
lines.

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
