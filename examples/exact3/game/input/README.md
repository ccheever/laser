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
| GamepadButton, PointerButton, GamepadAxis, AxisSource, Wheel, RelativeAxis, each variant, ALL, as_str, parse | GI_NAMES, name, parse_control, member and ordinal by class. K owns immutable spellings and ordinals. |
| Control (Key, GamepadButton, PointerButton, Wheel), ALL, kind, as_str, parse, POINTER_MOTION | GI_ALL, kind, name, control, GI_MOTION. Unlisted raw keys keep their bytes in hub storage. |
| CompositeKeys, Composite::wasd | Four control numbers in up/down/left/right order, wasd |
| RawEvent (Key, GamepadButton, GamepadAxis, PointerButton, Pointer, Motion, Wheel, WheelTravel) | raw accepts a tag and payload, including the complete pointer and optional ray. The caller owns the arguments until return. |
| Prompt { kind, control } | prompt returns the chosen row for kind and label lookup |
| AXIS_STEP, quantize | GI_AXIS_STEP, quantize. Pure binary32 computation. |
| AxisConfig { dead_zone, scale }, default, new | default, config, configure and config_error. Preserve failure bits. |
| Bindings::new, default, parse, parse_seeded, BindingsFault (AcceptUnknown, AcceptAmbiguous) | init, parse with explicit test fault. K builds a sorted table with owned target names. |
| Bindings::to_text, Display, each | text and indexed row iteration over the canonical order. Caller lends an output buffer. |
| bind_action, bind_axis, bind_composite, axis_config | bind with tag and controls, axis_config. Validate before publishing each edit. |
| wants_gamepad, wants_wheel_travel, wants_wheel, wants_pointer | wants mask by player |
| unbind_player, validate | unbind, validate. K reclaims removed rows. |
| BindingError (UnknownControl, Ambiguous, InvalidAxis, InvalidTarget, Parse), HubError (Bindings, DuplicateConnection, UnknownConnection, OutOfOrder), Error, Display, into_fragment, into_fragment_seeded, RefusalFault (Sentence, Arguments) | status with typed arguments, fragment and display. K owns codes E0400–E0407 and E0410–E0412, suggestions and ordered arguments. Delivery and stale raw/lost refusals are values. |
| Hub::new, default, bindings, binding_visits, inject_fault, HubFault | init, index, rebind, row, GI_VISITS and fault. K owns the clock, binding index, player state, connections and contacts. |
| LeakToOtherPlayer, SwapKeepsHeld, LostDropsReleases, LostDoubleRelease, SkipQuantize, SkipDeadZone, TagActionWithDevice, AcceptPast, RefusalMovesClock, RebindAll, WrongStep, ScanAll, RebindKeepsKind, ShareContact, DropLatch | test fault numbers 1 through 15 respectively, zero for normal operation |
| Hub::join, reassign, leave, rebind, lost | join, lifecycle, rebind. Check ordering first. Cancel contacts before syncing held targets. |
| raw, raw_into, holding | raw, holding and clear_events. K publishes ordered event batches and owns their storage until cleared. |
| player_of, down, axis, has_contact, prompt | player_of, down, axis, has_contact and prompt |
| let_go, let_go_contact | let_go, let_go_contact. Silent cancellation. |

The caller lends contiguous word storage to each opaque K owner. K allocates
and releases rows within it. Keep the words private between calls. Discard
unpublished work on a trap. The host supplies raw input and consumes logical
events. No simulation state is part of this crate. Rust under `oracle/` is
test scaffolding only.

## Calls and storage

Start a table with `gi_init` or `gi_parse` using an exclusive u32 slice
of at least GI_HEADER words. `gi_parse` constructs a new table and clears
it on error. Keep a live hub separate. Bind a single row with tag 0 for
action, 1 for axis or 2 for composite. Each failed insertion rolls back.
`gi_count` and `gi_row` give canonical indexed iteration. The ten words
of a row hold player, tag, four name IDs, dead zone bits, scale bits,
target offset in section 1 and target length. The wants mask has bits
1 gamepad, 2 signed wheel, 4 any wheel and 8 pointer capture.

On a fresh validated table call `gi_index` once to make a hub. Restrict
subsequent binding edits to `gi_rebind` with a second freshly built
table. This consumes the second loan as workspace. Reconstruct it on
retry. The hub retains an independent copy on success. Use 256 for no
player and u32::MAX for an absent row. Supply zero for normal fault
selectors. `gi_lifecycle` modes 0, 1 and 2 reassign, leave and lose.

`gi_raw` tags 0 through 7 follow the RawEvent row above. Supply the UTF-8
key and down bit, button ordinal and down bit, axis ordinal and float bits,
or displacement words as applicable. A pointer uses 13 words in order
of view, phase, position pair, size pair, ray flag, three origin coordinates
and three direction coordinates. Preserve signed coordinates as u32 bits.
A second raw call appends. Read the event count at GI_EVENTS and words in
section 9, then use `gi_clear_events` to release the batch. Event headers
are tick low and high, player, and kind (1 press, 2 release, 3 axis,
4 pointer). Pointer payloads use the same 13 words. Other kinds carry two
float words, a byte length, then a target name with one byte per word.

Mutations returning status use 0 for success, 1 for capacity, 2 for
invalid input and 400–412 for typed refusals. Section 10 holds the last
refusal's ordered arguments, each with a kind and length in words.
`gi_display` writes the sentence or the five-byte code. The argument
kinds 0, 1 and 2 represent unsigned, float bits and owned text.
Text writers return u32::MAX on short output. Publish only successful
prefixes. `gi_space` gives remaining words. On capacity failure re-lend
the same contents in larger storage. On a trap discard the invocation.
The host owns backing memory, the call boundary, and conversions to Rust
strings, vectors and panic payloads. K manages every internal section
including release, compaction, heap repair, the clock and event ordering.

## Reproduce

In this lane with the installed game toolchain, Laser, Lean, Clang,
Python 3 and Node, run from Bash

```bash
source /home/ccheever/k-port/lanes/game-input/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/input"
bash check.sh
bash check.sh bench
(cd "$LANE_ROOT/laser" && npm_config_cache="$LANE_ROOT/scratch/npm" npm_config_update_notifier=false npm --offline run check)
```

The default command regenerates vectors, checks their SHA-256 against
[the pin](oracle/vectors.json), runs the three-arm tests, independently
substitutes each mutant, verifies both targets, builds the native
library and runs the original tests with the adapter and the dependent.
It executes the Wasm replay in Node with a 4 MiB stack. A completed run
writes [evidence.json](evidence.json). It uses only offline locked Cargo
builds and writes transient products to lane scratch. For the original
test recordings, [manifest.json](oracle/manifest.json) maps owner names
to trace IDs and call counts. The compact [snapshot](oracle/vectors.lsrk.gz)
contains the exact test data used by the replay. To inspect a failure,
look up the trace ID in the manifest and inspect the corresponding
`$LANE_ROOT/scratch/traces.*` file. The first 60 bytes of each call
are 15 little-endian words described in `oracle/replay.lsrk`.

The one benchmark measures a joined pad receiving 250,000 LeftX samples
with a dead zone and scale, using a reused event buffer. Alternate order
for five pairs, compare output counts and digests and report raw elapsed
nanoseconds, process peak RSS and median paired change. Timings include
the generated K boundary. See [research.md](research.md) for limitations.

## Scaffolding excluded from coverage

The recording and probing Rust totals 816 lines across record.rs,
extra.rs and quantize.rs. The K vector interpreter is 122 lines.
The benchmark driver uses 79 Rust and 15 Python lines. The adapter has
644 Rust lines and a 51-line Python surface generator. It copies only
type declarations and device constructors from the reference, generates
enum bridges and installs the Laser-generated ABI under scratch. The
original tests and dependent are unchanged. The adapter lends word
storage and mirrors the table for Rust's borrowed bindings() result.
Host fault injection, panic translation and Data derives stay at that
boundary. The build order in [modules](modules) includes an unchanged
copy of the shared base text and number sources pinned by
[vendor/base/snapshot](vendor/base/snapshot).

The remaining drivers are 118 lines of Bash (including check.sh),
149 Python lines for packing, mutations and evidence, and 14 lines of
JavaScript for Wasm. Generated bindings and replay literals are data
or build products. The ledger uses the brief's line counts, including
each empty final field after splitting a file at newlines.
