# Admission blockers

## Unmodified census

Both stock Rust and the scratch K overlay exit 101 on the same test. The command is `cargo test --locked --offline --no-fail-fast -p exact-core-plan -p exact-engine-origin`. The sole failure is `app_and_declared_fixture_plans` in engine/core-plan/tests/census.rs.

```text
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
error: test failed, to rerun pass `-p exact-core-plan --test census`
error: 1 target failed:
    `-p exact-core-plan --test census`
```

The pin lists 81 apps, 101 plans and 16 fixtures. Each generated ledger lists 83, 103 and 16. The extra plan keys are frame/app and web-fixture/routes/appearance/app. Some common plans also differ from the pinned gaps. Both generated files agree byte for byte. The oracle is unchanged. This blocks rung 3, even for a fully replaced source file.

## Providers and unported bodies

The styles group owns computed.rs, theme.rs and translate.rs. At the local integration head 03cc742837 the group has no K implementation. The shared CpStyleCall supplies a request protocol. It has no binder for the declaration, painted value or guarded alternative, no family and fixed-style resolution, and no wire writer for translate::with_support. These operations occur inside admission_support.rs and inspection.rs. The Rust overlay still performs the plan validation and traversal, resource projections, style and node analysis, site dispatch, solver checks and delivery. An implementation of the remaining traversal and scratch stores is still required when those provider operations are available.

The parent NEEDS.md requests stable exact-core Admission and Counts loans across repeated boots. The copied core census supports ordered counts in borrowed storage. Rust provides pool growth, materializes BTreeMaps for late providers, formats their Debug representations and owns final release. The caller needs a stable accepted loan for mount and repeat boot. A call-local successful token alone cannot provide this. This affects inspection.rs, admission_support.rs and the Links admission methods in lib.rs. There is no change to the shared schema.

## Rust const callers

The source methods selection, admitted_tables_mask, in_column and with_clipboard_writer are const. engine/core-link/tests/unread.rs:146 evaluates LINKS.selection() in a constant. engine/core-products/tests/selection.rs uses the result in const generics. A minimal K export is shown below.

```text
@export_abi
pub fn cp_links_admitted_tables_mask(mask:u32) -> u64:
  return as_u64(mask)
```

The real export builds. Compile this probe beside its generated bindings with `rustc --edition=2021 --crate-type lib const.rs`.

```rust
include!("abi/admission.rs");
const MASK: u64 = match ffi::cp_links_admitted_tables_mask(0) { Ok(v) => v, Err(_) => 0 };
```

```text
error[E0015]: cannot call non-const function `cp_links_admitted_tables_mask` in constants
```

These consumers need a const-compatible translation or a change in how product specializations are selected. Keep their current implementations in Rust. Runtime K queries have differential coverage. This is a Rust const boundary, with no compiler patch proposed here.

## Friction

- Four spaces for the first statement of cp_direct produced `expected a single indent after a block opener and no other increase`. Tabs work in the group graph. The standalone source uses expandtabs(2) to match test fragments. An indent diagnostic giving the width would help.
- Positional calls such as cp_needs_session(0,0,0,0,0,0,0,0) produced `[LSR0108] call to \`cp_needs_session\` requires named arguments`. I used the named form through timers:0. A suggested replacement containing the argument names would save repeated diagnostics.
- `edit ops, calls: Slice[u64]` makes calls read-only. The diagnostic was `[LSR1003] Error line 10:3 (447..461): cannot write to read-only slice parameter \`calls\``. The compiler suggested exactly the needed fix. I used `edit ops: Slice[u64], edit calls: Slice[u64]`. A shared edit on a parameter group would be convenient.
- Passing `b.as_mut_slice().take(1)` to the book writer produced `[LSR0105] argument \`book\` of \`cp_admission_review\`: expected \`MutSlice[u64]\`, found \`Slice[u64]\``. I used a one-element FixedArray for the short-loan test. A mutable prefix operation would express the test directly.
- Rustc initially reported E0463 for exact_plan, then an incompatible panic strategy. Keep every dependency directory from Cargo's artifact stream and use -Cpanic=abort for release probes. The separate leaf build reports `Lean CheckIr (no sites)`, which the runner records as zero approved and zero residual.
- An early scratch build picked up older generated bindings (E0425) and another lost the static library during a rebuild. Freeze each ABI for the duration of its Cargo run. Scratch probes started before their paths were ready were rerun after staging. These failures confer no coverage.

## Resolved integration failures

The first exact_native overlay failed with `error[E0609]: no field \`host\` on type \`&NativeTables\``. A Rust cfg! boolean still type-checks both arguments. The overlay now uses #[cfg] on the field access itself and provides the absent-table sentinel on native. Both native title runs passed. One package build ended with exit 137 before testing and no compiler error. The retry reached the full test suite.

## Repository check budget

The first npm run check stopped during the caps tests. The second completed the caps tests and issue check, then printed the following output.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

Invoking all four checks separately passed the budgets, 22 caps cases, issue validation and reference check. The latter found no errors or unchecked references. The final npm run check passed all four within the unchanged 60-second budget in 58.37 seconds.
