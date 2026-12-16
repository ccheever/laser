# Origin group at fa6a2bcc

The highest verified rung is 2. Rungs 0, 1, 3 and 4 have zero rows at
their highest level. All four assigned files and 1,788 lines are in the
rung 2 ledger. Three partial source files account for 1,550 lines. One
replayed Rust test file accounts for 238. There are no complete source
files. The engine is still a mixed Rust and K build.

## Checks

* With 3214567e49a7, Lean approved 179 sites on each of native64 and
  wasm32 and left 106 checks per target. Both release builds passed.
  The standalone build worked with RUST_TREE pointing to an absent path.
* All 65 trace rows agreed with stock Rust before and after the adapter
  installation. All 20 K tests passed under optimized native code,
  forced checks with sanitizers, Pilot and Wasm. Five text entry points
  matched on one million generated inputs each.
* All 22 deliberate K changes produced test failures. The kmutate sweep
  rejected 199 out of 200 seeded changes with no timeouts. One heap
  comparison is equivalent because each position is unique.
* All 30 runtime bypass controls changed a trace or failed a fixture
  assertion. The other 27 public methods lack individual bypass evidence.
  The expanded controls, text comparisons and native build were run as
  supplemental checks against the same archive.
* The adapted library passed 94 tests with four ignored. These included
  all three origin cases and the three embedded terminal cases. The
  absolute-child case calls core-link directly. The other 19 engine
  integration targets passed 159 with two ignored. The exact-engine-origin
  dependent passed 177 with two ignored. Across these runs 430 passed,
  eight were ignored and no executed case failed.
* The additional native dialog and typography configuration compiled.
  The 189-input engine join passed laser check with zero diagnostics.
  The repository gate passed 22 cap tests and all reference checks.
* The optimized appearance benchmark produced 512001 changes for each
  arm on 1048576 updates and used 10752 KiB peak RSS in the paired run.
  See research.md for raw timings and limitations.

## Blockers and integration

The contract target failed to compile in both stock and adapted copies
with exit 101. The failure is identical.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The check records overall failure and stops credit at rung 2. The
original fixture must be reconciled with its owning crate at the pin.
The separate ownership barriers also prevent a complete port.

* Origin needs the typed core-plan session, callback storage, reader,
  journal and event providers. Exported K functions cannot take an
  arbitrary runtime closure. The adapter holds these values and lends
  data to K decisions.
* Companion needs the typed scene, projection and command providers.
  Rust still materializes strings and the returned map.
* Reload needs typed carry, initializers, route projection and sibling
  construction. Rust holds the candidates and typed errors while K
  controls publication and retry.

The group cannot change these other owners. NOTES.md describes how to
install this bridge after the lead's shell transform. The full joined
Rust adapter still needs that step by the lead. Only the group-specific
bridge ran in this integration test. The next verification after provider
integration and fixture repair is a fresh whole-crate run.
