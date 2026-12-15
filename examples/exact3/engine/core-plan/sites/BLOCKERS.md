# Sites group

## Rung 3

All 1,164 assigned lines have K implementations. No compiler capability
holds back any of the four files. The failing fixture assertion blocks
rung 3 for all four. Run `python3 -B repro/census.py` to isolate the
first line. It reads the directory names, the test's named exclusions
and the stored ledger, and exits 1 on this pin. The Rust test builds
that line from the directory count before calling the site code.

In a disposable copy at the Rust pin, run the following command either
with the four stock modules or with their K adapters. Set
EXACT_CORE_PLAN_CENSUS_OUTPUT to a fresh scratch path.

```
cargo test --offline --locked --no-fail-fast -p exact-core-plan -p exact-core-cost -- --test-threads=2
```

The stock and adapter tests differ from tests/census.tsv at the first
line. Both produce apps 83, plans 103, fixtures 16. The stored values
are 81, 101 and 16. The additional app entries are frame and
web-fixture/routes/appearance. The candidate SHA-256 in both builds is
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The upstream test and the pinned fixture remain unchanged. Resolving
the fixture mismatch requires action in the upstream project.

```
test app_and_declared_fixture_plans ... FAILED

failures:

---- app_and_declared_fixture_plans stdout ----
notebook: not read, an origin collection: the ordinary compile has no collection port and the core no origin engine
notebook-auth: not read, an origin collection: the ordinary compile has no collection port and the core no origin engine

thread '<unnamed>' (3844778) panicked at engine/core-plan/tests/census.rs:344:9:
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'app_and_declared_fixture_plans' (3844777) panicked at engine/core-plan/tests/census.rs:355:10:
called `Result::unwrap()` on an `Err` value: Any { .. }


failures:
    app_and_declared_fixture_plans

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.49s

error: test failed, to rerun pass `-p exact-core-plan --test census`
```

## Dependent choice

At the pin, running Cargo with exact-core-link as the dependent
stopped at its examples in stock and observer builds. No changes were
made to those fixtures. The integration dependent is exact-core-cost,
which declares exact-core-plan in its Cargo dependencies.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/examples/../tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

For more information about this error, try `rustc --explain E0063`.
error: could not compile `exact-core-link` (example "seed_state_source") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/examples/../tests/fixtures/products/calls.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

error: could not compile `exact-core-link` (example "seed_calls_ceil") due to 1 previous error
```

## Combined graph

At aa1a78cb3 the lead requests both common schema declarations in
sites. They are restored in the manifest projection. The current native
projection already omits both, so the shared join's attempt to compare
two copies stops before compilation with

```
ValueError: native/vendor/join0.lsrk: schema disagrees on SC_NONE
```

A supplemental scratch diagnostic supplied the previous native
projection to the comparison. I checked that removing the two shared
declarations leaves the same nonblank lines as the current projection.
That diagnostic reached the next duplicate

```
ValueError: base_Decimal defined in both vendor/base/004/fields.lsrk and links/vendor/base/004/fields.lsrk
```

The current lead recipe supplies the previously missing providers.
See NOTES.md for the two remaining join requests. The following
diagnostics apply to the earlier merge.

At 9a723f226 with compiler 2f0700f0 the root oracle/combined.py
joined the ten groups. The scratch command
`$LASER verify combined.lsrk --lean` exited 1. The sites fragments
span lines 8659 through 9646. The failures are in links, display and
native, outside this assignment. Key diagnostics follow.

```
  combined.motion_property_matches (function 708), declared on K line 11003: Lean cutpoint check failed. Function not proved. See the loop on K line 11006.
  combined.motion_property_from_author_name (function 709), declared on K line 11011: Lean cutpoint check failed. Function not proved. Calls motion_property_matches, whose cutpoint check also failed. See the loop on K line 11013.
  combined.motion_transition_property_from_name (function 712), declared on K line 11040: Lean cutpoint check failed. Function not proved. Calls motion_property_from_author_name, whose cutpoint check also failed.
  combined.motion_parse_selector (function 722), declared on K line 11258: Lean cutpoint check failed. Function not proved. Calls motion_transition_property_from_name, whose cutpoint check also failed. See the loop on K line 11261.
  combined.motion_parse_parts (function 725), declared on K line 11286: Lean cutpoint check failed. Function not proved. Calls motion_parse_selector, whose cutpoint check also failed. See loops on K lines 11291, 11302, 11311.
  combined.motion_transitions_parse (function 726), declared on K line 11346: Lean cutpoint check failed. Function not proved. Calls motion_parse_parts, whose cutpoint check also failed. See the loop on K line 11358.
  combined.cp_command_targets_resolve (function 754), declared on K line 11589: Lean cutpoint check failed. Function not proved. See the loop on K line 11595.
  combined.cp_native_transition (function 758), declared on K line 11650: Lean cutpoint check failed. Function not proved. Calls motion_transitions_parse, whose cutpoint check also failed. See the loop on K line 11660.
  combined.cp_native_guarded (function 759), declared on K line 11677: Lean cutpoint check failed. Function not proved. Calls cp_native_transition, whose cutpoint check also failed. See the loop on K line 11681.
  combined.cp_presentation_style (function 760), declared on K line 11698: Lean cutpoint check failed. Function not proved. Calls cp_native_guarded, whose cutpoint check also failed. Calls cp_native_transition, whose cutpoint check also failed. See the loop on K line 11709.
  [LSR0102] Error line 6730:2 (286334..286375): unknown K function `base_read_decimal`
  [LSR0102] Error line 7527:2 (320834..320923): unknown K function `base_padded`
  [LSR0102] Error line 7564:3 (322293..322336): unknown identifier `PLAN_CODE_LAYOUT`
  [LSR0102] Error line 7566:3 (322348..322388): unknown identifier `PLAN_CODE_LAYOUT`
  [LSR0107] Error line 7566:3 (322348..322388): unsupported call target in K
  [LSR0102] Error line 7568:4 (322414..322451): unknown identifier `PLAN_CODE_LAYOUT`
  [LSR0107] Error line 7568:4 (322414..322451): unsupported call target in K
  [LSR0102] Error line 9755:2 (397021..397060): unknown K function `base_read_decimal`
  [LSR0102] Error line 9842:2 (399341..399419): unknown K function `base_read_decimal`
  [LSR0105] Error line 9845:2 (399479..399537): integer literal 9218868437227405312 does not fit `u32`
  [LSR0105] Error line 9845:2 (399479..399537): integer literal 9218868437227405312 does not fit `u32`
```

## Friction

The first component ancestor traversal had component definition/use,
slot and frame loops inside the stack loop in cp_ancestor_nodes. The
joined build reported

```
Lean certify gate failed on `query` (335 residual site(s)): function 31 failed Lean cutpoint check, function 32 failed Lean cutpoint check
```

Extracting cp_sites_expand with the same stack top and mutable scratch
removed the failure. I wanted to keep expansion at the pop site, and to
get the name of the failing loop. The current compiler reports names.

The first lead join after the native schema landed stopped with

```
ValueError: SC_NONE defined in both sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk
```

I removed SC_NONE and sc_flag from the sites selection for the lead.
The standalone join includes the unchanged prerequisites. Native
imports now work for CpSite. A checked way to select the same private
schema helpers in both graphs would avoid hand-maintained projections.

A refusal key initially used a mutable prefix length followed by
two dependent copy loops. The native build reported

```
Lean certify gate failed on `query` (500 residual site(s)): cp_sites_diagnostic (function 80) failed Lean cutpoint check
```

I wanted to set the length once and copy the two fragments in place.
Passing a prefix slice to cp_sites_message instead made the loop bounds
explicit and removed that failure.

## Shared ledger

At aa1a78cb3 the read-only root command
`python3 -B oracle/ledger.py` exits with

```
coverage.csv differs from the pin or group ledgers
```

Rendering the ledger in memory identifies 19 pending row updates.
All four rendered sites rows agree with the group CSV including
physical lengths and the group prefix on each K path. Only the lead
writes the shared ledger.
