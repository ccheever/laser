# Sounding

The library and page generator build separately. The audio library lends
buffers to K, which writes the fixture bank and returns an event list each
tick. The host dispatches the ordered K events and commits the component changes.

| Rust surface | K counterpart | Remaining owner |
|---|---|---|
| Args, Default | sound_setup, sound_gate and argument schema | Rust stores bodies, rest, panic_at and paused, and supplies defaults |
| Ears, Hum.pitch, Orbit, list | sounding_origin, sounding_tick, sounding_voice | World stores components and handles |
| FLASH, PERIOD, IDENTITY | sounding_tick, sounding_period, sounding_identity | Rust binds the named cue and identity type |
| sounds, banked | sounding_bank, sounding_source, sounding_sample, sounding_banked | K writes bytes. Audio decodes them into its own storage |
| Sounding, Game.registration, setup | sound_setup | Drift sets up the base world. Rust registers and spawns typed objects |
| Game.tick, present, view | sound_gate, sound_frame, sounding_voice | K computes orbit, play flags, gains and Hum actions. Rust invokes Drift, routes cues and presents looks |
| WebGame.producers, identity | sounding_identity | Host creates sprites and meshes |
| web and sound exports, kept and rollback examples | sounding_exports, sounding_resume, vendored gws_resume, gwn_hold, gwn_rewind and gwn_confirm | Rust macros declare session, sound and store symbols |
| schema example | sounding_schema, sounding_labels, vendored gw_export | Fixed fixture metadata, K formats and publishes the page. Caller prints it |
| sounds example | sounding_names | K writes ordered JSON. Caller prints it |
| Data derives | No K registry | Rust owns the trait implementations |

## Reproduction

Source the lane environment and export RUST_TREE pointing to the pinned
Exact3 checkout. Run ./check.sh to rebuild and write evidence.json.
./check.sh test replays the library suite without Rust. ./check.sh bench
prints seven paired samples. The build uses the environment's pinned
compiler and offline locked Cargo. Intermediates stay in the target tree.

Run python3 oracle/adapter/replay.py after the adapter build to execute
the same eight test binaries serially. The unchanged callback watchdog
can expire on a loaded machine. The device test stays ignored.
Run python3 oracle/page.py test to replay the standalone page suite.

## Adapter audit

The harness contains 209 Rust lines and 412 Python and JavaScript lines.
The adapter contains 6 Rust lines and 334 Python lines, including staged
Rust snippets. Counts exclude generated bindings and staged copies.

The check recompiles every entry with the original Rust answer using
rustc metadata builds. It compares each staged body and its K calls
against oracle/adapter/inventory.json. It separately checks a discarded
result edit against the same source gate and runs one linked bypass.
Evidence lists the methods and the number rejected. The gate detects
changes to the reviewed bodies. A matching digest alone cannot show a
method was exercised on every path.

For a timing mismatch, python3 oracle/adapter/replay.py runs the eight
existing binaries one at a time. It records executable hashes, compares
the exact failed names against the original Cargo watchdog or any
other failing binary and writes serial.json in the output directory.
It leaves the initial test results and exit status intact.
