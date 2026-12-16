# Origin group

## Friction

The action hook and the one-shot fallback are Rust closures with captured
state. Workaround 17 applies to stored operations. Use a K request and resume
with a typed result. A borrowed callback for an opaque session would avoid
the repeated Rust matches. No compiler modification requested.

## Joining the shared journal

For origin_hooks.rs call_turns, a joined export of a borrowed arena gave
`error: origin.ce_turn_append: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.`
A minimal example of the shape is

```
pub fn append(edit rows:Arena[u32],x:u32) -> bool:
    return rows.push(x)
```

As in the lead join, strip pub on internal loans and export the slice-free
ce_turn_suffix result. The public Rust ABI needs no arena handle here.

## Exported clock callback

For the sampler in origin_hooks.rs lend_uncaptured_clock, the following
is a smaller example for `laser check callback.lsrk` with 3214567e49a7.

```
pub fn with_clock(sample:fn() -> f64) -> f64:
    return sample()
```

`[LSR0105] Error line 1:1 (0..45): function parameters require a private function. Export a wrapper with a concrete target`

The desired interface would let the engine record and invoke an erased
host callback later. The same issue applies to the captured write fallback
and ActionHook. The bridge keeps the captured values alive and answers
K requests for their results. Private K functions alone do not retain
arbitrary Rust closures across calls.

## Shared engine providers

* origin_hooks.rs needs core-plan Session and ActionHook, reader epochs
  and numbers, typed Value transactions, event and observation payloads
  and the calls owner's live log. The lead supplies descriptors and a
  journal suffix. Those do not supply borrowed Rust payloads.
* terminal_companion.rs needs scene rows and their carried columns,
  reader and projection state, typed window commands, action dispatch
  and the published TerminalCompanion map. The adapter still constructs
  the returned strings, map and command payloads.
* terminal_reload.rs needs core-plan TerminalCarry, CarryReport, PlanRef,
  typed boot initializers, route projection and the engine's sibling
  constructor with real host and window loans. The adapter still holds
  the two candidates and their failure text.

The group cannot change those providers or the lead's adapter. Replacing
their values with dummy handles would break the original API. Each
affected source row remains partial. The declaration and staging
instructions for integration are in origin/NOTES.md.

## Stock contract

`cargo test --offline --locked -p exact-core-engine --test contract`
on the unchanged fa6a2bcc fixture exits 101.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The fixture belongs to core-link. Fixing or skipping it in the adapter
would change the oracle. Rung 3 requires a passing full suite.

### Additional friction from the adapter and join

* K takes a CeEngine record by value. For `ce_session`, `ce_is_open`
  and `ce_plan` the generated Rust ABI reported
  `error[E0308]: mismatched types` and
  `expected &CeEngine, found CeEngine`. I used
  `k::ce_session(&self.origin_shell())`. I wanted the same call form
  for large and small record arguments. The generated signature is
  authoritative.
* Carried TabIndex and AccessibilityBusy column access first gave
  `error[E0515]: cannot return value referencing function parameter s`.
  Keeping the columns in a local variable lets the bridge pass the
  discriminant and value separately to K. A K-owned column reader
  would make this temporary Rust borrow unnecessary.
* Combining all groups failed with
  `ValueError: PLAN_HAPTIC_KINDS declared in data/support/haptic.lsrk and origin/vendor/plan/sources.lsrk`.
  I selected the source predicate and its dependencies verbatim into
  support/sources.lsrk. I wanted to import just plan_host_owned_source
  into the joined library without exposing unrelated private constants.
  The combined check now passes with all 189 inputs.
