# Contract driver

## Provider gaps

The analysis group has no implementation of lowered.rs, termination.rs
or collection.rs. Real compilation of source to plan, map and account
envelope needs these producers. Use pass completions for isolated work.

## Friction

The native archive command must pass the name after --static-lib.
With --static-lib -o libdriver.a the archiver reported
`ar: illegal option combination for -r`. Passing the output directly
worked. The release oracle link needed -Cpanic=abort to match Cargo.
The first link said `requires panic strategy \`abort\` which is incompatible
with this crate's strategy of \`unwind\``.

## Wasm arena export

A joined native root can include the lead's public cli_compile_warnings.
The Wasm build of the same file reports

    error: driver.cli_compile_warnings: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.

The minimal form is a public function accepting an arena

    pub fn pass(edit a: Arena[u32]) -> bool:
        return a.push(1)

The Rust caller is compile_path_all_warned_in in src/lib.rs. A local
join changes only the export visibility of the arena function and uses
a caller slice for the ordered result. A way to distinguish crate public
and foreign exports at the Wasm boundary would avoid this join change.

### Display writer

The first display writer made line formatting part of the row loop.
The release gate reported `Lean certify gate failed on driver (234
residual site(s)): cli_format_compile_errors (function 68) failed Lean
cutpoint check`. Separating the row writer into cli_driver_line gave
the verifier a smaller control flow graph. This is resolved locally.
I would like the failure to identify the unproved edge or loop invariant.

### Journal parsing

A truncated site caused Pilot to report
`slice.eq_at(21, len=6) out of bounds (slice len=24)` on the call
`line.eq_at(i,b"(site ")`. The remaining length must be checked before
the comparison. A starts_with operation on the remaining tail could
give false for a short prefix directly.

### Loan scope

The text profile test initially stored a shared slice in a local, passed
it to four alternative readers, then appended the next completion.
The checker reported `[LSR1003] aliasing conflict on log: cannot acquire
Exclusive access while Shared lock ... is active (Law 1)`. Inline loans
at each call let the exclusive borrow follow. Ending the local borrow
at its last use would allow naming the common history slice once.

## Reproducer and build boundary

With the minimal issue.lsrk above and the pinned compiler run

    "$LASER" build issue.lsrk --release --lean --target=wasm32 -o issue.wasm

The output on 3214567e is

    error: issue.pass: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.

The scalar and slice exports build on both targets. This is a resolved
join issue. It does not account for the missing end-to-end compiler.

## Source owners

* lib.rs needs graph::sources::load, graph_base_in, import candidates,
  the typed CLI lowerer, edit fixes, manifest and target producers and
  the complete session lease. The analysis, graph, edits and targets
  groups list those files as untouched. Diagnostic JSON requires fixes
  and hole rows. Source maps and publication depend on a real checked
  plan. The bake group has resource helpers but explicitly lacks
  callable cli_boot and cli_compute_layout. The driver can choose
  passes, validate fact tables and select initial values today.
* properties.rs needs complete syntax parsing and expansion for
  standalone and program returns, plus graph load and source resolution
  for suggestions and reads. The analyzer has property checks on its
  own document format. Producing that document from the loaded graph
  and returning the actual declarations still needs the frontend.
* testing.rs depends on full syntax, params and var rewrites, strings,
  collection, type checking, read analysis, lowering and layout. A
  lease cannot replace a generated plan or the complete warning rows.
  The retained snapshot adapter uses Rust for those objects.

## Test owners

* account_work.rs invokes compile_path_collection_mapped from the
  missing analysis group directly. The three Rust passes do not
  demonstrate a K collection envelope.
* compile_cost.rs requires full compilation and an instruction budget.
  Even the unchanged notes app exceeds 33,762,858 instructions here.
* growth.rs calls the Rust parser and resource clock analyzer directly
  in some cases. Its other cases still include the Rust lowerer.
* it/properties.rs needs parser, command and analysis integration for
  the ten cases. Several invoke Rust APIs outside this group.
* plan_bytes.rs exercises the driver in all four cases. Plan creation,
  omission maps, encoding and the digest are foreign work.

## Suite baseline

The stock suite and the adapter both exit 101, including a stack
overflow in the it target. Named failures and excerpts for every
completed failing target are in driver/evidence.json. The other failing
targets are compile_cost, llp1248_wave1, pages, ported, preflight and
vnext. No failure was suppressed and no test was edited. The dependent
is exact-agent-mcp. The abandoned exact-session-verify run also hit
`path must be shorter than SUN_LEN` in the lane scratch directory.

## Follow-up on compiler 3214567e

The table counts full Rust rows withheld from completion or end-to-end
replay. Partial K work within those rows is in driver/coverage.csv.
These are integration dependencies. A missing producer in the driver
join does not demonstrate a compiler defect. Each probe names the
first required operation at one blocked boundary. Its signature is a
minimal illustration using live lease IDs where producer APIs are
still pending. The lead owns the final signature.

| Rust path | Lines | Capability needed | Minimal K file |
|---|---:|---|---|
| src/lib.rs | 1,466 | Session-aware path lowering with the plan, map and diagnostics from the same call | repro/lib.lsrk |
| tests/it/properties.rs | 476 | Full syntax expansion for direct suggestion walks on a parsed file | repro/it_properties.lsrk |
| tests/growth.rs | 473 | Whole-file syntax parsing for the direct provider-section growth cases | repro/growth.lsrk |
| src/properties.rs | 205 | Graph loading with the source resolver needed after expansion | repro/properties.lsrk |
| tests/plan_bytes.rs | 142 | Mapped path compilation with the caller's development omissions | repro/plan_bytes.lsrk |
| tests/compile_cost.rs | 120 | Complete path lowering inside the process instruction counter | repro/compile_cost.lsrk |
| src/testing.rs | 74 | Lower a checked file to a plan and ordered lower warnings | repro/testing.lsrk |
| tests/account_work.rs | 26 | Compile a collection and materialize its account envelope | repro/account_work.lsrk |

All four plan_bytes cases already reach K dispatch. Its 142 lines
are counted here only for full plan production. The other seven
rows cover 2,840 lines. The direct growth cases include two calls to
contract_analyze::resource_clock_warnings. The analysis port has
ca_resource_clock_warnings and ca_check_suggestions on its private
projection. Neither supplies a parsed file or expansion. See
contract/syntax/EXPORTS.md and contract/analyze/README.md. The CLI
analysis and graph coverage tables still list lowered.rs, collection.rs
and sources/load.rs as untouched.

From the driver directory, after staging with ./check.sh, run the
following with the lane environment sourced. Each of the eight joined
probes reports LSR0102, unknown K function, for the call at the end.
The additional issue.lsrk in repro is the separate Wasm reproducer.

    work="$CARGO_TARGET_DIR/driver"
    for file in repro/*.lsrk
    do
        case "$file" in */issue.lsrk) continue ;; esac
        cat "$work/driver.lsrk" "$file" > "$work/probe.lsrk"
        "$LASER" check "$work/probe.lsrk"
    done

## Friction during the follow-up

Importing cli_diagnostics and cli_diagnostic_push alone in testing.lsrk
reported LSR0203 for CliDiagnosticBatch. Importing the record explicitly
from diagnostics.lsrk alongside those functions fixed it. A suggestion
including the origin of the missing record at the import would make
these joins easier to diagnose. The output parameter named out was
also rejected with LSR0002. The working spelling is dst.

## Open limits and observations

The first rerun on 3214567e had an extra adapted compile_cost failure.
The full path run then had matching failures. On the property run only
stock failed regressions::retry_rolls_back_an_interrupted_install_even_if_the_new_writer_is_refused.
It read uncommitted bytes at preflight/regressions.rs:894. The comparison
still requires identical named failures. Full counts and the last run
are in REPORT.md and evidence.json.

A host loan must fit the u32 slice ABI. Packed ID and message bytes,
launch row words, the total published step indices and diagnostic
output words must each fit one loan. The growable launch and shape
writers stop at u32::MAX. The current conversion of oversized aggregate
loans or an allocation failure is not a Rust-equivalent diagnostic.
The tests do not establish behavior beyond these bounds. No source
file is claimed complete.
