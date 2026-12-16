# Windows audit response

Both reviews confirmed the portable dispatcher, startup and integration
coverage. Neither found an incorrect unmodified result. The following
checks run in `./check.sh`.

* **W-1, hidden window.** `test_win_expose` exercises all four combinations
  of stale and visible at 100 × 100. A clean window without a previous
  frame returns 10, a clean visible frame requests 12 and a stale window
  requests 13 in both cases. Removing the visibility guard must fail the
  K replay. The private probe can construct the clean, never-presented
  state directly, before any possible unwrap of a missing frame.
* **W-3, signed coordinates.** The extra Rust `signed_pointer` trace
  includes Down(-1, 5), zero, a positive x with negative y, and the two
  signed extrema. Each is followed by Cancel. The replay compares both
  f32 bit patterns with Rust casts. An unsigned conversion must fail.
* **W-2, stock fallback.** The stock tests demonstrate that all the
  expected answers are possible with no ABI returns. In a separate
  run the checker inserts markers into the temporary generated bindings
  after the native call and status check. Each original test must record
  dispatch. The three pointer tests must record coordinate conversion,
  and the editor refusal must record the message. Each startup process
  must return from the expected ordered series of start, message and
  problem calls. Substituting stock dispatch, even with an unused match
  on the event, leaves the required markers absent. The early-return
  tests remain independent. Evidence records both controls, every
  observed return set and each startup sequence.
* **Portability and base.** The harness checks vector lengths before
  zipping on Python 3.9. No shared base files are vendored here.
  The K-only build runs with RUST_TREE unset. Mutation samples from
  both implementation files are in `oracle/km/update5`.

The four original window tests use the host display implementation.
The simulated startup paths replace only the native launch. The
pinned workspace has no dependent. At the time of this review the
platform file was untouched. Update 7 moves its decisions into K.
The system procedure now forwards to win_event, with native calls
in the Windows adapter. See README.md for the platform controls.
`repro/window_callback.lsrk` still fails with LSR0102 when used as
a procedure pointer. No live Windows execution is claimed.

In a separate scratch substitution I kept the event match, replaced
the rest of dispatch with the stock body and left startup adapted.
All four original tests still passed. The marker check rejected the
empty dispatch trace. This exercises the specific W-2 fallback.

## Audit at aa4e82d684

* **W-4.** The stock process must exit exactly 1. The driver saves
  combined stdout and stderr before checking the status, reports the
  actual code and path on failure and validates the effects record
  before reading its count. A fault injection with exit 101 preserved
  the diagnostic and stopped in the process runner. The original
  sporadic panic did not recur here. Its cause is still unknown.
* **W-5.** The existing 0x80010106 case remains. The new
  test_win32_hresult and a scripted OLE failure both exercise
  0x8007000E. The original procedure returns
  `OleInitialize failed (0x8007000e)`. The uppercase digit mutation
  now fails in the K replay and is an explicit negative seed.
* **W-6.** The platform harness changes the successful return of each
  of the nine K bindings in a separate process. The Close probe forces
  an immediate result of one and requires an empty call trace and
  no posted input. The negative procedure calls win_event once and
  then delegates to the original Rust callback. The gate rejects that
  exact substitution. Other probes check the observable results of
  drawing, initialization, engine, frame, clock, wait, error text and
  unwind replies. All nine discard controls failed as required. Separate
  controls force a Close dispatch to continue and change the startup,
  message and path diagnostic replies. Normal marker checks remain.
* **DPI extremes.** The checked-build probe failed before the change.
  K now detects signed overflow on both dimensions. The checked
  procedure posts quit(1) and the wrapping one submits (-1, 1) with
  flags 20. Both builds compare four rectangles with the unmodified
  Rust procedure and invert the debug assertion setting. No live
  desktop is required.
* Both existing portable samples retain their pins. The new Win32
  sweep refused 40 of 40 mutations in the fast stage. The input
  manifest is checked against the joined sources, tests, scripts,
  vectors, compiler and sample. The four coverage rows remain at rung 2.
