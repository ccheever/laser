# Input lane

## Outstanding transfers on 3214567e

The published descriptors and operations are in use. The remaining
calls require live session, plan or snapshot payloads. NOTES.md lists
the missing operations by source file. The probes below illustrate
mixed-language limits, including workarounds already in use.

| File | Rust lines | Retained | Code | Capability still needed |
| --- | ---: | ---: | ---: | --- |
| input.rs | 1,496 | 942 | 880 | Invoke the live session action dispatcher from K |
| submit.rs | 880 | 441 | 407 | Lend the same receiver to the publisher for a revision decision |
| input_scroll.rs | 563 | 269 | 246 | Measure the live window again after a reach action |
| reorder.rs | 563 | 164 | 147 | Commit a pending drop to the session that owns virtual keys |
| host_commands.rs | 326 | 184 | 173 | Drain typed Session overloads and borrow the reader and reveal resolver |

Run `python3 -B oracle/remaining.py` with RUST_TREE set. Retained
counts exact original lines still present in the installed production
bridge using ordered matching blocks. Code excludes blank and line
comment lines. The 144 lines of the embedded reorder test module are
excluded from both. These counts bound the remaining original text,
including signatures, attributes and braces. They exclude newly
written Rust conversion code. They do not estimate how many lines a
particular compiler feature would eliminate.

Run `"$LASER" check FILE.lsrk` in repro for each file below. All five
exit unsuccessfully. The compiler diagnostics below omit the variable
elapsed-time summary.

### input.rs

`dispatch`, `deliver_control_event`, `deliver_action_args` and
`deliver_action` need a caller that can mutate the mounted session
and return changed slots. The probe reduces the call to an event and
a verdict. K currently returns an operation tag, then builds an entire
effect queue from the changed slots. Rust still unpacks payloads, calls
the session, invokes routing::reproject and applies window intents.

```
input.lsrk
  [LSR0105] Error line 2:1 (12..85): function parameters require a private function. Export a wrapper with a concrete target
```

### submit.rs

The K native owner retains the composition map and byte pool across
turns. The separate publisher must accept or refuse a candidate
revision before retirement. The probe passes an owner to a second
function. The adapter instead holds the generated session and calls
its methods at each publication phase. Rust retains ReplyEpoch and publishes the tables. K owns capture,
refused revisions, text and the comparison latch.

```
submit.lsrk
  [LSR0101] Error line 8:1 (97..171): unknown type `CeInputReceiverProbe`
  [LSR0101] Error line 8:1 (97..171): unknown type `CeInputReceiverProbe`
  [LSR0107] Error line 9:2 (173..199): unknown method `accepted` for this receiver
```

### input_scroll.rs

`scroll_window` needs Session::measure_window on the mutated tree
after each live edge callback. The probe reduces the returned frame
to an offset. Rust supplies the measurements, journal::write outputs
and callback results. K chooses the next measurement and retains the
initial serialized values by plan slot across retries. The covered
header set is K's through the lead's CeCoveredSlots; the adapter still
walks the reader to build the ancestor path that K reads.

```
input_scroll.lsrk
  [LSR0105] Error line 2:1 (12..95): function parameters require a private function. Export a wrapper with a concrete target
```

### reorder.rs

`dispatch_native_reorder_drop` needs the live pending-drop operation
before dispatch, including keys outside the mounted projection.
The probe passes a slot and one borrowed key. K now projects raw
property bytes, handles membership decisions and schedules writes.
The carrier calls the live session and inserts the published rows.

```
reorder.lsrk
  [LSR0105] Error line 2:1 (12..109): function parameters require a private function. Export a wrapper with a concrete target
```

### host_commands.rs

`resolve_host_commands` and the separate terminal companion drain
the same window-owned queue. The probe requests an editable arena of
payload handles in an owner method. The persistent K owner now retains both queues.
The bridge converts command variants and payloads at the boundary.
Session.drain_command_overloads, Session.reveal_row, reader access
and the application scheme effect remain in Rust.

```
host_commands.lsrk: K line 4: owner methods take named values, slices or edit slices
```

## Assembly at 03cc742837

The lead's full combined.assemble raised
`ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk`.
The snapshot group declares an owner with the same name as the lead's
record. Both files are outside the input group. The adapter in
../oracle/adapter/landed.py still builds holds.lsrk directly and only
requests six source transforms. The three persistent owners require
the group scratch joins and their storage hooks. See NOTES.md.

## Friction

A direct owner field initialized with the shared CeCommandQueue record
passed checking and failed native owner generation with
`unsupported persistent local __ko15_CeInputCommands_state_q`. The
workaround stores the queue in a one-row arena and writes it back
after each operation. The reduced example in repro/nested.lsrk
checks as portable K. Use a writable scratch directory for TMPDIR.

```
"$LASER" build repro/nested.lsrk --owner CeInputNestedProbe --release --lean --emit-abi "$TMPDIR/probe" --static-lib "$TMPDIR/probe.a"
native K build: unsupported persistent local __ko18_CeInputNestedProbe_state_row
```

I wanted to edit the nested queue field in place.
A unit-returning coverage invalidation method hit the same persistent
boundary diagnostic as release. It now returns the retained length.
The shared directory also needs the scratch join because direct imports
using ../shared/ are outside the sibling filename grammar. The lead
join already resolves those imports.

The first attempt at retaining text used a unit-returning release
method. The native owner build reported
`only scalars and private messages may cross a persistent owner boundary`.
A boolean acknowledgement works. I wanted to call a lower-bound
method from acquire and release. ``unknown K function `lower` `` led to a
private helper borrowing the row arena. Record imports also need a
sibling filename. I moved declarations to input_records.lsrk after
`expected a sibling .lsrk filename. Native K modules cannot import scripts`.
A private named predicate now selects the reorder publication subset.
The LSR0105 cases above require the live session selected by the
caller, beyond this static form of operation selection.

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

```
---- dialog_sheet_heights_and_grabber_follow_closed_bindings stdout ----

thread 'dialog_sheet_heights_and_grabber_follow_closed_bindings' panicked at engine/core-engine/tests/audit_p2p3_regressions.rs:925:56:
called `Result::unwrap()` on an `Err` value: "implement missing format-7 constructs: {\"prop.navigationDetent\": 1, \"prop.navigationGrabber\": 1}"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

A function parameter must be called in its body. ce_input_plan_effects
takes `accept:fn(u32) -> bool` and calls it once, in `if accept(op):`.
kmutate replaced that condition with `false`, and laser rejected the
mutant with `[LSR0105] invoke operation accept in the body`, before any
test ran. The fault sweep had to learn a second compile-refusal class
next to the `..<=` loop token. I wanted the compiler to accept an
unused function parameter the way it accepts an unused value, or
kmutate to skip a fault whose only effect is to remove that call.
