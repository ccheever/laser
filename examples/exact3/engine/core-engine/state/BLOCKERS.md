# State lane

## Scope

No K capability holds back source lines in these four files. The remaining
rung 3 failures affect all 1,434 assigned lines as an integration gate.
No K reproducer can reproduce a missing Rust struct field or supply an
absent external process. The commands and the exact diagnostics are below.
The small K files demonstrate the compiler issues I worked around.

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

Run `laser check repro/edit-group.lsrk` to see the diagnostic.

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

The literal diagnostic can be reproduced with
`laser check repro/wide-literal.lsrk`. Passing the raw value in a typed
u64 position works.

The command table test originally used one loop followed by many calls
with mutable slices. Native parity passed but the wasm build failed its
Lean cutpoint check. I expanded the first seven cases. I'd prefer to
keep the bounded loop. Run `laser test repro/cutpoint.lsrk` and then
`laser verify repro/cutpoint.lsrk --lean --target=wasm32 --json`.
On the installed compiler, 30 repeated capacity refusals after the loop
reproduce the failure. Reducing the count to 29 clears it.

```text
cutpoint.function 1 failed Lean cutpoint check
```

Cross-file imports handle the frozen integer records. Record-valued
functions still require the joined source. Clock and hook loans use
scalar and slice ABI rows. Both solution forms passed on the two targets.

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

The same missing field stops the integrated command
`cargo test --offline --locked -p exact-core-engine`. The diagnostic
contract invocation uses the pinned emitter in scratch. Only a run on
unchanged fixtures can advance these rows to rung 3.

## Lean reference interpreter unavailable

Four Rust oracle tests invoke Lake from
`engine/core-difftest/tests/subject.rs:392`. The Exact3 semantics library
pins `leanprover/lean4:v4.36.0`. The standalone Laser Lean checker
works. Lake and the Lean reference toolchain are unavailable on the
lane's paths. The brief forbids installations and network downloads.
Cargo exits 101. The same four cases fail with the original fixtures
in the engine integration targets. The separate contract diagnostic does not run them.

```text
called `Result::unwrap()` on an `Err` value: "lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)"
```

The affected cases are `a_direct_action_matches_lean_after_commit_and_after_refusal`,
`programs_match_ledger`, `seeded_observation` and
`switching_arms_reordering_and_repeating_keys_match_lean_turns`.
The test driver keeps these failures and runs all other targets.

## Shared build prerequisites

At 57ddbe47c, `./check.sh combined` cannot open the source named by
the window group's first manifest entry. Substituting the identical
vendored text exposes a duplicate BASE_HEX. The selected diagnostic
join builds all 1,147 functions and passes the worker tests through
the lead FIFO. See [NOTES.md](NOTES.md) for the precise paths,
dependency changes for the lead adapter, and the aggregate ledger.
The group does not change shared sources or grant itself rung 3.
