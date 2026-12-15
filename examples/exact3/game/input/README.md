# exact-game-input in Laser K

Experimental interface for Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The file ledger in [coverage.csv](coverage.csv) records implementation status.
Join the sources to share private types (LLP 0040.001.000). Names below
omit the `gi_` prefix. Control and device tags use declaration order.
Player and index values use u32, with an extra sentinel for None. Tick and
connection identities use all 64 bits.

| Rust surface, including lib.rs reexports | K counterpart and owner |
|---|---|
| ConnectionId, DeviceKind (Keyboard, Gamepad, Pointer), Device { kind, name }, new, keyboard, gamepad, pointer | id, kind and UTF-8 name parameters to join. The hub retains its own device copy. |
| GamepadButton, PointerButton, GamepadAxis, AxisSource, Wheel, RelativeAxis, each variant, ALL, as_str, parse | control table, name, parse_control, range by class. K owns immutable spellings and ordinals. |
| Control (Key, GamepadButton, PointerButton, Wheel), ALL, kind, as_str, parse, POINTER_MOTION | all, kind, name, digital, motion. Unlisted raw keys keep their bytes in hub storage. |
| CompositeKeys, Composite::wasd | Four control numbers in up/down/left/right order, wasd |
| RawEvent (Key, GamepadButton, GamepadAxis, PointerButton, Pointer, Motion, Wheel, WheelTravel) | raw accepts a tag and payload, including the complete pointer and optional ray. The caller owns the arguments until return. |
| Prompt { kind, control } | prompt returns the chosen row for kind and label lookup |
| AXIS_STEP, quantize | axis_step, quantize. Pure binary32 computation. |
| AxisConfig { dead_zone, scale }, default, new | config and config_error. Preserve failure bits. |
| Bindings::new, default, parse, parse_seeded, BindingsFault (AcceptUnknown, AcceptAmbiguous) | init, parse with explicit test fault. K builds a sorted table with owned target names. |
| Bindings::to_text, Display, each | text and indexed row iteration over the canonical order. Caller lends an output buffer. |
| bind_action, bind_axis, bind_composite, axis_config | bind with tag and controls, axis_config. Validate before publishing each edit. |
| wants_gamepad, wants_wheel_travel, wants_wheel, wants_pointer | wants mask by player |
| unbind_player, validate | unbind, validate. K reclaims removed rows. |
| BindingError (UnknownControl, Ambiguous, InvalidAxis, InvalidTarget, Parse), HubError (Bindings, DuplicateConnection, UnknownConnection, OutOfOrder), Error, Display, into_fragment, into_fragment_seeded, RefusalFault (Sentence, Arguments) | status with typed arguments, fragment and display. K owns codes E0400–E0407 and E0410–E0412, suggestions and ordered arguments. Delivery and stale raw/lost refusals are values. |
| Hub::new, default, bindings, binding_visits, inject_fault, HubFault | init, rebind, table access, visits and fault selector. K owns the clock, binding index, player state, connections and contacts. |
| LeakToOtherPlayer, SwapKeepsHeld, LostDropsReleases, LostDoubleRelease, SkipQuantize, SkipDeadZone, TagActionWithDevice, AcceptPast, RefusalMovesClock, RebindAll, WrongStep, ScanAll, RebindKeepsKind, ShareContact, DropLatch | test fault numbers 1 through 15 respectively, zero for normal operation |
| Hub::join, reassign, leave, rebind, lost | join, lifecycle, rebind. Check ordering first. Cancel contacts before syncing held targets. |
| raw, raw_into, holding | raw, holding and clear_events. K publishes ordered event batches and owns their storage until cleared. |
| player_of, down, axis, has_contact, prompt | player_of, down, axis, contact lookup and prompt |
| let_go, let_go_contact | let_go, let_go_contact. Silent cancellation. |

The caller lends contiguous word storage to each opaque K owner. K allocates
and releases rows within it. Keep the words private between calls. Discard
unpublished work on a trap. The host supplies raw input and consumes logical
events. No simulation state is part of this crate. Rust under `oracle/` is
test scaffolding only.

Planned baseline after correctness checks uses paired median elapsed time
and peak memory for repeated deterministic raw input on an already joined
hub. Check the same event stream in both builds and alternate order.

## Reproduce the scalar slice

From this directory in a lane with the pinned tools, in Bash

```bash
source "$LANE_ROOT/lane-env.sh"
source oracle/env.sh
(cd "$R" && cargo test --offline --locked --release -p exact-game-input)
cat quantize.lsrk tests/finite.lsrk > "$W/q.lsrk"
"$LASER" test "$W/q.lsrk" --target=native64
"$LASER" build quantize.lsrk --target=native64 --release --lean --emit-abi "$W/q" --static-lib "$W/libq.a"
compile_oracle "$D/oracle/quantize.rs" -lstatic=q -o "$W/quantize"
"$W/quantize"
"$LASER" build "$W/q.lsrk" --target=wasm32 --lean --release -o "$W/q.wasm"
node oracle/run.js "$W/q.wasm"
```
