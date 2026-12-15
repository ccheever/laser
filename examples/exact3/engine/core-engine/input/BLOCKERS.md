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
---- dialog_sheet_heights_and_grabber_follow_closed_bindings stdout ----

thread 'dialog_sheet_heights_and_grabber_follow_closed_bindings' panicked at engine/core-engine/tests/audit_p2p3_regressions.rs:925:56:
called `Result::unwrap()` on an `Err` value: "implement missing format-7 constructs: {\"prop.navigationDetent\": 1, \"prop.navigationGrabber\": 1}"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


