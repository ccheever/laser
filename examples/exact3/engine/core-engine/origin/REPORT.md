# Origin group at fa6a2bcc

The highest verified rung is 2. Rungs 0, 1, 3 and 4 have zero rows at
their highest level. All four assigned files and 1,788 lines are in the
rung 2 ledger. Three partial source files account for 1,550 lines. One
replayed Rust test file accounts for 238. No source file is complete.
The port still requires Rust providers.

## Ownership changes and remaining blockers

All four findings are addressed in AUDIT-RESPONSE.md. The shared provider requirements remain open.

| Rust file | Lines | Moved into K | Still held in Rust |
|---|---:|---|---|
| origin_hooks.rs | 716 | Persistent CeEngine, CeTurnStore, ordered traversal with active path links and in-place geometry | Contiguous API Turn values, runtime callbacks, live session, reader and event payloads |
| terminal_companion.rs | 684 | Reader grants, command queue selection, fallback dispatch and sorted label packing across UTF-8 windows | Scene column loans and lifetime of published map and owned strings |
| terminal_reload.rs | 150 | Shell publication, failed projection release, URL admission, error text and work_events selection | Sibling construction and session loans across boot and projection, typed carry and provider Debug text |
| origin_hooks_tests.rs | 238 | All three original cases still run through the bridge | Original tests remain unchanged |

BLOCKERS.md gives one capability per source file and the diagnostics
from repro/. NOTES.md describes the shared loans and the order in which
the lead can install this bridge. The local K implementations of stack
traversal, sorted row lookup and packing have no new crate dependency.

## Checks on 3214567e49a7

* Both release targets passed with 306 Lean approvals and 187 residual
  checks each on the current shared graph. With no Rust tree the
  native archive and Wasm module were byte-identical.
* All 66 trace rows and 11 additional observation lines matched stock
  and adapted Rust. Both native observation runs passed. All 34 K tests
  passed on optimized native, forced checks with sanitizers, Pilot and Wasm.
* Nine text entry points ran on one million iterations each. A separate
  million iterations exercised numerical operations with 13 f64 and
  seven f32 edge patterns. R4 compares arithmetic NaNs by class and
  all other results by bits. Two NaN payload differences in a stricter
  experiment are in research.md. Raw opacity bits matched exactly.
* A fresh clone with an absent Rust tree also passed the 34 tests on
  three test arms. The ABI checks include a stale root over an empty
  reader, a 100,000-deep native chain and the reviewer's stale children.
  The separate traversal probe matched 40,000 Rust stack walks, including
  16,731 cases with more outputs than rows.
* The stock and adapted engines passed 512 generated append and forget
  cycles, the no-data terminal lifecycle and the new published action
  that reads a frame and drains a host command.
* All 40 targeted changes failed named K tests. The four fresh sweeps
  refused 158 of 160 faults. The mounted search and the unused service
  argument have equivalent mutations. The four archived tables contain
  159 refusals and one equivalent staging mutation. They are retained
  separately and have retrospective hashes. There were no timeouts.
* The proof build checked 57 public methods, 13 shared calls and 23
  secondary calls. It rejected 57 stock substitutions, 30 independent
  wrong returns and three seeded secondary bypasses.
* The repository gate passed 22 cap tests, issue formatting and 2,371
  reference checks. The combined K graph passed with 253 inputs.
* For 1,048,576 updates both benchmark arms reported 512,001 changes.
  The combined peak RSS was 9,984 KiB. Median times were 2,784,260 ns
  through K and 1,419,391 ns in Rust. See research.md for raw pairs.

## Integration

The development library passed 94 cases including all six in the two
assigned test modules. Four cases were ignored. One of the three
terminal cases exercises core-link admission directly. The other 19
engine integration targets passed 159 with two ignored. The dependent
exact-engine-origin passed 177 with two ignored. These suites total
430 passes, eight ignored and zero executed failures. The native
development build with dialogs and typography also passed.

Stock and adapted builds both exited 101 on the original contract
fixture. With only the external Links expression regenerated, the same
78 tests passed on both sides. The fixture and test roster hashes
matched. The driver restored the original bytes after each diagnostic.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The driver completed and classified the matching stock failure.
evidence.json records passed=false overall and for rung 3. Rung 3 requires the original fixture. Full
ownership also needs the session, typed scene and retained callback
interfaces above.

At aa4e82d684 the lead's full production graph passed laser check with
253 inputs and zero diagnostics. The engine, state and origin source
transforms also ran in sequence on scratch sources. Runtime counts refer
to the origin bridge on the stock engine, without other group adapters.


## Next steps

The core-link owner needs to refresh the pinned fixture before a
rung 3 rerun on unmodified inputs. The engine providers listed in
NOTES.md must expose retained payloads and callbacks before the source
files can be counted as complete. No row gained a rung in this pass.
