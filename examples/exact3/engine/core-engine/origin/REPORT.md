# Origin group at fa6a2bcc

The highest verified rung is 2. Rungs 0, 1, 3 and 4 have zero rows at
their highest level. All four assigned files and 1,788 lines are in the
rung 2 ledger. Three partial source files account for 1,550 lines. One
replayed Rust test file accounts for 238. No source file is complete.
The port still requires Rust providers.

## Ownership changes and remaining blockers

None of the four rows changed status. Each source row gained K work.

| Rust file | Lines | Moved into K | Still held in Rust |
|---|---:|---|---|
| origin_hooks.rs | 716 | Persistent CeEngine, CeTurnStore, handle append and compaction, absolute watermark and borrowed spans | Contiguous API Turn values, runtime callbacks, live session, reader and event payloads |
| terminal_companion.rs | 684 | Reader and modal grants, command queue selection and metadata revision eligibility from the live shell | Scene column loans and lifetime of published map and owned strings |
| terminal_reload.rs | 150 | Shell publication and failed projection exchange, shared DataPath selection of work_events | Sibling construction and session loans across boot and projection, typed carry and provider Debug text |
| origin_hooks_tests.rs | 238 | All three original cases still run through the bridge | Original tests remain unchanged |

BLOCKERS.md gives one capability per source file and the diagnostics
from repro/. NOTES.md describes the shared loans and the order in which
the lead can install this bridge. The local K implementations of stack
traversal, sorted row lookup and packing have no new crate dependency.

## Checks on 3214567e49a7

* Both release targets passed with 299 Lean approvals and 182 residual
  checks each on the current shared graph. With no Rust tree the
  native archive and Wasm module were byte-identical.
* All 65 trace rows and 11 additional observation lines matched stock
  and adapted Rust. Both native observation runs passed. All 30 K tests
  passed on optimized native, forced checks with sanitizers, Pilot and Wasm.
* Nine text entry points ran on one million iterations each. A separate
  million iterations exercised numerical operations with 13 f64 and
  seven f32 edge patterns. R4 compares arithmetic NaNs by class and
  all other results by bits. Two NaN payload differences in a stricter
  experiment are in research.md. Raw opacity bits matched exactly.
* Stock and adapted engines exercised the same 512 generated append and
  forget cycles and the same no-data terminal open, reload and retirement.
  The instrumented run requires 13 additional binding returns.
* All 38 targeted changes failed K tests. Across eight kmutate tables
  318 of 320 changes were refused with no timeouts. One only computes
  URL equality on additional paths that ignore it. The second changes
  a flag used only by operation 2 while work_events uses operation 11.
  Three tables were regenerated and five retained from the same pin.
* The instrumented adapter rejected original Rust substitutions in all
  57 public methods. All 30 separate wrong returns either changed the
  trace or failed a fixture assertion. These checks show runtime calls.
  They do not prove all work has moved to K.
* The development library passed 94 cases with four ignored, including
  all three origin cases and the three embedded terminal cases. The
  absolute-child case calls core-link directly. The other 19 engine
  integration targets passed 159 with two ignored. The exact-engine-origin
  dependent passed 177 with two ignored. Across these runs 430 passed,
  eight were ignored and no executed case failed.
* The native dialog and typography configuration compiled. The repository
  gate passed 22 cap tests, issue checks and 2,371 reference checks.
* The appearance benchmark gave 512001 changes for each arm on 1048576
  updates and used 10752 KiB peak RSS in the paired run. K took a median
  5508700 ns and Rust took 1168925 ns. Raw timings are in research.md.

## Integration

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
core-link fixture is unchanged. The ownership barriers also prevent
a complete port.

At aa4e82d684 the lead's full production graph passed laser check with
253 inputs and zero diagnostics. The earlier CeProjection conflict was
resolved in the lead assembler. Its driver now selects origin. The
engine, state and origin source transforms also ran in sequence on
scratch sources. The Rust suite counts above concern the origin bridge
against the stock engine, without the other group adapters.
