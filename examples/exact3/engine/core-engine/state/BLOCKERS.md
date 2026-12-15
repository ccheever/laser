# State lane

## Friction

The pinned compiler needs wasm-ld on PATH. check.sh selects the local rustc
toolchain linker under scratch. Generated binding headers identify the working
checkout, so evidence reads the installed compiler pin and hashes the executable.

The names CeSpan and ce_valid have different meanings in the evaluator
and the engine or paint. The family's assembler rejects duplicate
declarations. I used `CeEvalSpan` and `ce_state_utf8` when selecting the
reachable evaluator declarations for this group. I wanted explicit
module qualification like `eval.ce_valid` and the ability to import
record-valued helpers for both targets. The snapshots remain byte-identical.

The turn log needs six mutable slice loans. A grouped type applies edit
only to the first name. This came up while porting `TurnLog::forget`.
I wrote `edit a: Slice[u32], edit b: Slice[u32]` and expected
`edit a, b: Slice[u32]` to give two edit loans.

```text
fn ce_clear(edit a, b: Slice[u32]) -> unit:
	a[0]=0
	b[0]=0
	return
```

The minimal example produces this diagnostic.

```text
[LSR1003] Error line 3:2 (53..59): cannot `.set(...)` on read-only `in Slice`
```

The clock retirement helper needs an explicit binding for a unit result.
I wrote `let _=ce_retire_clock_arm(edit arm:)` and wanted a bare
`ce_retire_clock_arm(edit arm:)` as in Rust's `ClockArm::retire`.
The joined source produced `K line 605: use an explicit return, binding or assignment`.
Wide clock bits also need a typed context. I passed the literal directly
to the u64 argument and wanted `as_u64(4621819117588971520)` to work.

```text
pub fn test_ce_width() -> bool:
	return as_u64(4621819117588971520)!=0

  [LSR0105] Error line 2:2 (33..70): integer literal 4621819117588971520 does not fit `u32`
    hint: Use a wider integer type or an explicit conversion.
```

## Rust fixture blocks rung 3

Stock `cargo test --offline --locked -p exact-core-engine --test contract`
on the reference exits 101 before running any tests.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The fixture belongs to core-link. Regeneration is a separate diagnostic in
scratch only. The reference and the tests remain unchanged.

## Integration boundaries

* Clock policy and carrier transfers use K rows. The shared engine now has
  the physical ring. Connecting payload ownership requires the live input
  queue and the data owner's issued deadlines, due actions and retries.
  Those implementations are outside this group. The stand-alone adapter
  retains Rust payloads and calls `drive_due_with_live`, `queue_shown`,
  replay and dispatch. It cannot replace the whole clock owner yet.
* State descriptors use handles for the host driver, app, scene, measured
  text and projection. The live pools, text hook, reader and keyed stacking
  callbacks have no integrated K owner in this checkout. Rust still
  constructs the API containers and invokes those services. The publisher
  must honor the stacking request returned by `ce_pending_projection`.
* Refusals still borrow Debug for external EventError and CoreVerdict
  payloads. The adapter in `oracle/adapter/fault.rs` projects those nested
  values and reader names. Their complete K Debug and static string pool
  interfaces are missing. The available core-eval formatter covers the
  trap chain and selected string escapes. Don't assume every possible
  Rust Debug escape was checked.
* The stock contract suite cannot compile any of the four paths through
  the adapter until the external links fixture agrees with its plan.
  Only the coordinator can change the reference. No test file is assigned
  to state. A passing sample of private cases is insufficient to mark
  the engine's test files replayed.

## Lean reference interpreter unavailable

Four Rust oracle tests invoke Lake from
`engine/core-difftest/tests/subject.rs:392`. The Exact3 semantics library
pins `leanprover/lean4:v4.36.0`. The standalone Laser Lean checker
works. Lake and the Lean reference toolchain are unavailable on the
lane's paths. The brief forbids installations and network downloads.
Cargo exits 101. The same four cases fail with the original fixtures
and in the scratch regeneration run.

```text
called `Result::unwrap()` on an `Err` value: "lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)"
```

The affected cases are `a_direct_action_matches_lean_after_commit_and_after_refusal`,
`programs_match_ledger`, `seeded_observation` and
`switching_arms_reordering_and_repeating_keys_match_lean_turns`.
The test driver keeps these failures and runs all other targets.

## Shared build prerequisites

The lead assembly at 95645d51d omits the dependencies listed in NOTES.md.
The plain combined build reports 14 LSR0102 errors. Adding the reachable
declarations from windows, fields and native in a diagnostic scratch join
clears all 14 without changing their sources. The group owning each
dependency must supply its join list to the lead.
