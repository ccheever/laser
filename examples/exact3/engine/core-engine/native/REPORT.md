# Core engine native group

All five assigned files reached differential rung 2. The integrated
gate remains blocked. This report covers the native group only.

| Highest evidence | Status | Rust files | Rust lines |
| --- | --- | ---: | ---: |
| 2 | complete, native_menus.rs and tab_bar.rs | 2 | 615 |
| 2 | partial, native.rs | 1 | 1,439 |
| 2 | replayed, native_dialog_tests.rs and native_menu_tests.rs | 2 | 263 |
| Total | | 5 | 2,317 |

No row stops at rung 1 or reaches rung 3 or 4. The partial file has K
implementations for the navigation, dialog, transfer, input hint and
presentation decisions. K allocates and recycles payload slots in the
lent index. The adapter still retains typed property, text and child
values, preserves omitted child lists, converts lift pixels, and writes
the foreign scene. Replacing those loans on the live engine requires
the projection, reader and scene owners. The local adapter calls the
other groups' Rust effects. The K builds have no Rust imports.

## Checks

* Rust replay harvested 107 calls from five tests, including every
  case in both assigned test files. A second harvest reproduced every
  byte. A separate probe compares both original private formatters
  on 32 inputs.
* On native64 and wasm32, Lean approved 1,748 sites in the joined
  native group and left 1,215 runtime checks. The focused encoder
  build had 78 approved and 44 residual on each target.
* All 33 encoder and 97 joined tests passed on optimized native,
  sanitizer, Pilot and WebAssembly. The 97 include six vendor tests
  and 13 private checks. The 42-file lead assembly with paint and
  engine also built and passed 17 three-arm tests.
* One kmutate seed per implementation file plus two targeted encoder
  faults gave 13 refusals. The first samples missed AppKit invocation,
  descriptor alignment and malformed entry loans. Regression tests
  now reject all three. This is a sample of the mutation space.
* The adapter passed 81 engine library tests, 14 native view tests
  and 41 exact-engine-worker tests. The worker was the dependent.
* The repository check passed all four parts including 22 budget
  tests. The seven pairs in baseline.txt report 50,000 encodes per
  sample and capacities of 64 bytes in Rust and 36 in K. No end-to-end
  time or memory comparison is claimed.

## Failures

The package command and stock contract test exit 101 at the pin.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

A separate diagnostic rebuilt that external fixture with the pinned
generator in scratch. It ran the integration targets, including the
14 native view tests. There were 277 passes, 5 failures and 2 ignored.
The original tests ignored a microbenchmark and the iOS target check.
All five failures also occurred on the reference oracle target, which
passed its other ten cases. Three panic at mirror.rs line 176 and two
cannot start lake. The lane does not allow installing Lean. The Laser
Lean checker was available. See evidence.json for the case names,
commands and complete failure blocks.

```text
insertion index (is 278848) should be <= len (is 0)
insertion index (is 3670016) should be <= len (is 0)
insertion index (is 1094713344) should be <= len (is 0)
lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)
```

The full group manifest at 95645d51d also failed verification with 32
distinct messages. Removing native produced the same set, including
`unknown type EaReplyEpoch` and `unknown K function route_hinge`.
The lead join uses the older common schema. The short-write tests pass
in both joins. NOTES.md records the eventual common schema update.

The evidence was collected by running the k, oracle, mutations, join
and integrated stages of check.sh separately. Both implementation
files affected by the shared-schema adjustment were mutated again.
The default command runs those stages and returns failure after writing
the evidence when the integrated gate fails. The reference checkout and
other groups' source files remain unchanged.
