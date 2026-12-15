# Input lane

## Friction

The event map in gesture_commit.rs matches a numbered NativeEvent. I wanted
a direct integer match for the scene wire representation.

```
fn ce_input_kind(kind:u32) -> u32:
	match kind:
		9: return 11
		_: return 0
```

`laser check match.lsrk` gives
`match.lsrk: K line 3: handle each variant explicitly with Type.Variant: or Type.Variant(name):`.
I used `if kind==9: return 11` and an explicit fallthrough. This costs
readability but does not prevent porting the match.

The operand of a private predicate often crosses from a reader or
a row into the binding. I used slices of fixed-width words with a
checked size and explicit tags, for example
`ce_input_overlay(edit rows:Slice[u32], ...)`. The useful extension
would be a persistent, validated `Arena[CeInputHold]` accessible to
the session over multiple calls. Update 6 already handles an arena
loan between K files inside a call. It does not preserve a caller's
session between public Rust ABI calls. Today K owns indexing, byte
placement and release. The carrier supplies backing space and lifetime.
This follows the cross-call ownership rule in PLAN.md.

## Contract fixture

The unmodified tree with cargo test --offline --locked -p exact-core-engine
--test contract returns exit 101.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The brief forbids changing this fixture. Run all remaining targets
separately. No rung 3 until the pinned tests can build.

## Native scene fixture

With RUSTFLAGS="--cfg exact_native --cfg exact_typography --cfg exact_tier2_text --cfg exact_host_appkit"
run cargo test --offline --locked -p exact-core-engine --test audit_p2p3_regressions.
Both stock and the joined input archive pass 16 and fail one.

```
---- dialog_sheet_heights_and_grabber_follow_closed_bindings stdout ----

thread 'dialog_sheet_heights_and_grabber_follow_closed_bindings' panicked at engine/core-engine/tests/audit_p2p3_regressions.rs:925:56:
called `Result::unwrap()` on an `Err` value: "implement missing format-7 constructs: {\"prop.navigationDetent\": 1, \"prop.navigationGrabber\": 1}"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

## Owner interfaces at the integration revision

The local merge of 549c1a092f contains the state, viewport, native,
fields, snapshot, windows, engine and paint groups. Data, routes,
projection and publish have entries in GROUPS.tsv but no source
directories in this checkout. The lead supplies the common descriptors.
The 136-source join checks. It does not yet expose the following
session transfers to a K caller.

| Input module | Missing transfer | Current test bridge |
| --- | --- | --- |
| input | An action invocation returning changed slots, route reprojection, typed back and modal effects, and committed surface messages | The real session receives operations in K cursor order. Rust retains event-specific unpacking and the queue |
| input_scroll | Per-frame measure and settle with the live window, dirty projection and callbacks for reached edges | Rust asks the session for frames, performs callbacks and remembers the returned position |
| submit | Typed authority and shown-base access through the engine plus acceptance or refusal of the candidate text table | The publisher lends and reclaims the two K-managed buffers. Epoch and refusal storage stay with the carrier |
| host_commands | Plan command and argument values, projected root iteration and command queue transfer with the publisher stamp | Rust marshals values, walks the reader and retains the command objects |
| reorder | Live projected reader including virtual keys and a pending-drop transfer to the route and session owners | Rust collects read-only facts, applies returned side rows and submits the typed drop |

These are ownership gaps on the five partial rows. Direct tests use
reader loans and explicit decisions. Integration remains below rung 3 even for gesture
until the two stock failures above are resolved.
