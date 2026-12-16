# Sounding

The library and page generator build separately. The audio library lends
buffers to K, which writes the fixture bank and returns a script mask each
tick. The host applies the mask in order and commits the component changes.

| Rust surface | K counterpart | Remaining owner |
|---|---|---|
| Args, Default | sounding_setup, sounding_panic and argument schema | Rust stores bodies, rest, panic_at and paused, and supplies defaults |
| Ears, Hum.pitch, Orbit, list | sounding_origin, sounding_tick, sounding_voice | World stores components and handles |
| FLASH, PERIOD, IDENTITY | sounding_tick, sounding_period, sounding_identity | Rust binds the named cue and identity type |
| sounds, banked | sounding_bank, sounding_source, sounding_sample, sounding_banked | K writes bytes. Audio decodes them into its own storage |
| Sounding, Game.registration, setup | sounding_setup, sounding_origin | Drift sets up the base world. Rust registers and spawns typed objects |
| Game.tick, present, view | sounding_panic, sounding_tick, sounding_voice | K computes orbit, play flags, gains and Hum actions. Rust invokes Drift, routes cues and presents looks |
| WebGame.producers, identity | sounding_identity | Host creates sprites and meshes |
| web and sound exports, kept and rollback examples | sounding_exports, sounding_resume, vendored gws_resume | Rust macros declare session, sound and store symbols |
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

Scaffolding counts are physical lines. The oracle and benchmark use 132
Rust lines and 300 Python and JavaScript lines. The adapter uses 187
Python lines including the staged Rust replacements, and 6 Rust lines
in the bypass probe. The original tests, staged copies, generated bindings
and vendored code are excluded. None of the scaffolding counts as K.
