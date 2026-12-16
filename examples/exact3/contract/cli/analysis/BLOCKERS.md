# Contract CLI analysis

## Friction

The private Rust reducer accepts a borrowed Check and looks up the
region kind in Plan. K takes parallel columns with equal-length guards
and a flags byte. A borrowed typed plan view would avoid packing.
The compiler accepts the numeric schema, so this is producer integration
work. No compiler change requested.

## Original test failures

The offline stock contract ported binary returned 101. Both
a_ported_entry_that_keeps_no_omissions_is_refused and
every_app_compiles_to_the_same_plan_through_the_ported_entry reported
"apps/frame/app.contract: the plan bytes differ". Full output is in
scratch/baseline.log. Compare the per-test sets in the full stock and
adapted suites. Do not replace the expected bytes.

## Stock integration

The original cargo test --offline --locked --no-fail-fast -p contract
-p exact-agent-mcp -- --test-threads=2 exited 101. The it binary reported
"fatal runtime error: stack overflow, aborting" (SIGABRT). Replaying
the unreported suffix isolated stack_depth::deep_whens_fit_a_small_stack.
This explicitly sizes a 2 MiB thread. Keep that limit. See the stock
and stock_recovery logs under scratch/target/cli-analysis.

## Producer availability

Graph has only coverage.csv. The CLI assertions and locations groups and
contract-lower/term are partial. There is no full K source-to-Checked-to-
Plan provider join. Keep the Rust providers in the adapter and claim
only the measured analysis operations. No compiler workaround in Rust.

A repeated advice replay caught the compiler diagnostic
"LSR0202 unused import cli_diagnostic_write from module diagnostics".
This was an unused import in a module building an internal permutation.
Removing the import sufficed. The bridge uses row IDs. No compiler defect.

## Remaining file boundaries

* src/lowered.rs needs the graph loader, typed holes and retained
  expansion, an assertion evaluator with real checked input, profiles
  and map producers. The shared source lease and warning operations
  do not construct a checked program. Rust still applies AST changes,
  resolves diagnostics, owns the admission and capture lifetimes and
  assembles and encodes the final plans.
* src/collection.rs calls that admitted publication. It still needs
  real K plan, envelope, map and canonical directory leases, including
  resolution of a failed app root. The local store publishes handles.
  Rust owns the external documents and materializes the public errors.
* src/build_advice.rs needs the same loaded program for analysis,
  independent findings and lowering, with authored locations and the
  original warning ranks. The profile entry points take projected
  inputs. Rust provides surface declarations, clocks, terminal checks,
  load errors and diagnostic resolution.
* src/termination.rs needs Check, actual coverage visits, a mapped
  compile for warnings and the snapshot entry walker. Rust supplies
  those providers, renders refusal text and moves warning records.
* All five test files depend on these same producers. Every case ran
  with K in the call path. Only projected operations have three-arm
  differential vectors. The two ported failures and the failing stock
  suite prevent the whole-suite gate. The suite also fails outside
  this group's paths. Preserve the original limits and expectations.

## Friction continued

The extent test initially exercised only the predicate. Disabling its
call still survived. A fixed array cannot represent both maximum-length
loans in a small fixture. The native C test uses an anonymous read-only
mapping to pass a genuine u32-length slice. A sparse test loan in the
K test harness would let the same test run under Pilot. This is a test
ergonomics observation. No compiler defect or new language feature is
required to run the port.

Consumer probes must change the scratch library digest in the four
overlay sources. Cargo does not track an externally supplied rlib when
only its contents change behind a wrapper. A build dependency on that
artifact would remove this extra invalidation step.
