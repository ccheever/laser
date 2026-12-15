# exact-game-input in Laser K

Experimental interface for Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The current Linux rerun uses Laser `2f0700f0c59dbe568fb89bcc0548a577065dcede`
and `rustc 1.100.1 (20ddd0171 2026-11-25)`.
The file ledger in [coverage.csv](coverage.csv) records implementation status.
Join the sources to share private types (LLP 0040.001.000). Names below
omit the `gi_` prefix. Control and device tags use declaration order.
Player and index values use u32, with an extra sentinel for None. Tick and
connection identities use all 64 bits.

| Rust surface, including lib.rs reexports | K counterpart and owner |
|---|---|
| ConnectionId, DeviceKind (Keyboard, Gamepad, Pointer), Device { kind, name }, new, keyboard, gamepad, pointer | device validates kind and copies the UTF-8 name. Pass the id, kind and name to join. The hub retains its own device copy. |
| GamepadButton, PointerButton, GamepadAxis, AxisSource, Wheel, RelativeAxis, each variant, ALL, as_str, parse | GI_NAMES, name, parse_control, member and ordinal by class. K owns immutable spellings and ordinals. |
| Data for GamepadButton, PointerButton, GamepadAxis, AxisSource and Wheel | read_tag and write_tag validate and transfer the four-byte little-endian ordinal. The caller advances its game-data cursor on success and unknown tags, preserving position on short input. |
| Control (Key, GamepadButton, PointerButton, Wheel), ALL, kind, as_str, parse, POINTER_MOTION | GI_ALL, control_info, kind, name, control, GI_MOTION. Unlisted raw keys keep their bytes in hub storage. |
| CompositeKeys, Composite::wasd | Four control numbers in up/down/left/right order, wasd |
| RawEvent (Key, GamepadButton, GamepadAxis, PointerButton, Pointer, Motion, Wheel, WheelTravel) | raw accepts a tag and payload, including the complete pointer and optional ray. The caller owns the arguments until return. |
| Prompt { kind, control } | prompt returns the chosen row for kind and label lookup |
| AXIS_STEP, quantize | GI_AXIS_STEP, quantize. Pure binary32 computation. |
| AxisConfig { dead_zone, scale }, default, new | default, default_bits, config, configure and config_error. Preserve failure bits. |
| Bindings::new, default, parse, parse_seeded, BindingsFault (AcceptUnknown, AcceptAmbiguous) | init, parse with explicit test fault. K builds a sorted table with owned target names. |
| Bindings::to_text, Display, each | text and each for indexed row iteration over the canonical order. Caller lends an output buffer. |
| bind_action, bind_axis, bind_composite, axis_config | bind with tag and controls, axis_config. Validate before publishing each edit. |
| wants_gamepad, wants_wheel_travel, wants_wheel, wants_pointer | wants mask by player |
| unbind_player, validate | unbind, validate. K reclaims removed rows. |
| BindingError (UnknownControl, Ambiguous, InvalidAxis, InvalidTarget, Parse), HubError (Bindings, DuplicateConnection, UnknownConnection, OutOfOrder), Error, Display, into_fragment, into_fragment_seeded, RefusalFault (Sentence, Arguments) | status with typed arguments, fragment, delivery_args and display. K owns codes E0400–E0407 and E0410–E0412, suggestions and ordered arguments. Delivery and stale raw/lost refusals are values. |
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
invalid input, 3 for pulse tick overflow and 400–412 for typed refusals.
For status 3 the clock advances to the final tick. K records the pointer
preference and binding visit, preserving queued events and the previous
diagnostic. A subsequent lower tick is stale. Query
`gi_overflow_message` for this status. Unbound and suppressed pulses
need no second tick. For delivery call `gi_delivery_args` with seed false.
The exact_input_seed_refusal test passes true and receives no arguments.

When AcceptAmbiguous admits action and axis rows with a shared target,
the first row determines its kind. An action tests x alone on each
change of the pair. Wheel pulses treat both signs of zero x as idle.
Every press adds a held entry. Release removes all
its action entries. A batch may therefore outgrow the binding count.
K sizes the holding and rebind loans using the actual list.

Section 10 holds the last refusal's ordered arguments, each with a kind
and length in words.
`gi_display` writes the sentence or the five-byte code. The argument
kinds 0, 1 and 2 represent unsigned, float bits and owned text.
Text writers return u32::MAX on short output. Publish only successful
prefixes. `gi_space` gives remaining words. On capacity failure re-lend
the same contents in larger storage. On a trap discard the invocation.
The host owns backing memory, the call boundary, and conversions to Rust
strings, vectors and panic payloads. K manages every internal section
including release, compaction, heap repair, the clock and event ordering.

## Reproduce

Run from the crate directory or pass the path to `check.sh` from any
working directory. Set `LASER` and `LASER_LEAN_CHECK` to the pinned tools,
`CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to writable build directories and
`RUST_TREE` to the Exact3 root containing game/. Use absolute paths.
Bash, the game toolchain with its offline Cargo registry, Clang, LLVM
tools, Python 3, gzip and Node are required for the full run. Supply
`EXACT3_PIN` and `K_PIN` (or `LASER_PIN`) for the revisions under test.
The gate records those variables and the output of `rustc --version`.
Cargo JSON artifact paths supply the Rust library arguments.

```bash
bash check.sh
bash check.sh bench
unset RUST_TREE
bash check.sh build
```

The build subcommand needs only the Laser and native toolchain, the
build directories and this directory's checked-in K files. The full
gate and benchmark need the game workspace. Only the gate builds the
Rust adapter.
See [the audit response](AUDIT-RESPONSE.md) for the added checks.

The default command regenerates vectors, compares the manifest and
decompressed snapshot byte for byte, checks the vector SHA-256 against
[the pin](oracle/vectors.json), runs the three-arm tests, independently
substitutes each mutant, verifies both targets, builds the native
library and runs the original tests with the adapter and the dependent.
It executes the Wasm replay in Node with a 4 MiB stack. A completed run
writes [evidence.json](evidence.json). It uses only offline locked Cargo
builds and writes transient products under `$CARGO_TARGET_DIR/input-check` and
`$LASER_CACHE_DIR`. For the original
test recordings, [manifest.json](oracle/manifest.json) maps owner names
to trace IDs and call counts. The compact [snapshot](oracle/vectors.lsrk.gz)
contains the exact test data used by the replay. To inspect a failure,
look up the trace ID in the manifest and inspect the corresponding
`$CARGO_TARGET_DIR/input-check/traces.*` file. The first 60 bytes of each call
are 15 little-endian words described in `oracle/replay.lsrk`.

The gate regenerates the shared Unicode tables with the game toolchain
and compares them to the committed text snapshot. It compiles stock and
adapter side by side for [generated comparisons](oracle/generated.rs).
A fixed seed exercises one million inputs per grammar, name parser,
enum decoder and binding edit. The driver compares refusals, canonical
text, debug representations, ordinal values, wire bytes and reader
positions. It reports the first differing input. A separate pass checks
every Unicode scalar as a possible separator. The raw byte entry points
also see malformed UTF-8.

[skip.py](oracle/skip.py) instruments a private copy of the generated
Rust ABI. It runs the original tests and additional probes with the
ordinary and conditional delivery builds. After a passing control run,
each input export in turn returns an empty value and skips K. The gate
requires a failed test with the matching skip marker for every export.
Compile errors and timeouts fail the gate.

For numeric results a NaN matches another NaN regardless of sign and
payload. All other values must match bit for bit, including signed zeros.
Quantization and clamped axes produce finite values even on nonfinite
inputs. Refusal argument words and diagnostic text are exact wire data.
The K test test_gi_scalar_comparison checks the comparison rules.

The one benchmark measures a joined pad receiving 250,000 LeftX samples
with a dead zone and scale, using a reused event buffer. Alternate order
for five pairs, compare output counts and digests and report raw elapsed
nanoseconds and process peak RSS. Compute paired changes as K time
divided by Rust time minus one. Timings include
the generated K boundary. See [research.md](research.md) for limitations.

## Scaffolding excluded from coverage

The recording and probing Rust totals 1,251 lines across record.rs,
extra.rs, validation.rs and quantize.rs. The surface and delivery drivers
add 209 Rust lines. The K vector interpreter is 133 lines.
The Unicode table generator and differential driver use 353 Rust lines.
The separate mutation screen uses 37 Rust lines.
The benchmark driver uses 79 Rust and 29 Python lines. The adapter has
750 Rust lines and a 53-line Python surface generator. It copies only
type declarations from the reference, generates
enum bridges and installs the Laser-generated ABI under scratch. The
original tests and dependent are unchanged. The adapter lends word
storage and mirrors the table for Rust's borrowed bindings() result.
Host configuration selects the seed, K applies it and Rust translates
panic payloads. The enum bridge supplies static schema metadata and
game-data Reader and Writer access. K handles wire encoding, decoding
and tag refusals. The test adapter
calls K even for Composite::wasd, so its Rust wrapper is callable at
runtime only. Rust constants AXIS_STEP, POINTER_MOTION and Control::ALL
come from K declarations. The build order in [modules](modules) includes an unchanged
copy of the shared base text and number sources pinned by
[vendor/base/snapshot](vendor/base/snapshot).

The remaining drivers are 169 lines of Bash (including check.sh),
296 Python lines for artifact paths, packing, mutations, skips and evidence, and 14 lines of
JavaScript for Wasm. Generated bindings and replay literals are data
or build products. The ledger uses the brief's line counts, including
each empty final field after splitting a file at newlines.
